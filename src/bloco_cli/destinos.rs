//! Destino de bloco (#876): prévia e confirmação exclusiva da bancada sintética.
mod ajax;
pub(in crate::bloco_cli) mod cadastro;
pub(in crate::bloco_cli) mod confirmacao;
mod submissao;

use super::{EnvioDoControle, EnvioHttps, FalhaLeitura, ReferenciasDaSessao, abertura::Abertura};
use crate::bloco::TipoBloco;
use crate::colheita_do_controle::Colheita;
use crate::formulario_web::{
    ConsultaAjax, EfeitoAvaliado, ErroSubmissaoFormulario, TelaServida, derivar_consulta_ajax,
};
use crate::indice_local::IndiceLocal;
use crate::processo_enviar::{FalhaDaConsulta, ler_resposta_da_consulta};
use crate::transporte::FalhaTransporte;
use crate::{Cli, configuracao, transporte};
use cadastro::UnidadeAtual;

const CONSULTA: ConsultaAjax = ConsultaAjax {
    acao_ajax: crate::acao_do_sei::AcaoAjaxDoSei::UnidadeAutoCompletarOutras,
    campos: &["palavras_pesquisa"],
    efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
        evidencia: "PEN3/UnB: POST consultivo; corpo derivado do Todos, não capturado",
    },
};

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
enum ErroDestino {
    Leitura(#[from] FalhaLeitura),
    Transporte(#[from] FalhaTransporte),
    Cadastro(#[from] cadastro::ErroCadastro),
    Submissao(#[from] ErroSubmissaoFormulario),
    Consulta(#[from] FalhaDaConsulta),
    Releitura(#[from] confirmacao::ErroReleitura),
    CharsetNaoSuportado,
    AutocompleteNaoDeclarado,
    DestinoNaoOferecido,
    DestinoAmbiguo,
    EstadoNaoGerado,
    DestinoNaoSuportadoParaInterno,
    DescricaoInvalida,
    TipoIndisponivelNaBancada,
}

fn eh_assinatura(tipo: &TipoBloco) -> bool {
    *tipo == TipoBloco::Assinatura
}

#[derive(serde::Serialize)]
struct Previa {
    bloco: String,
    #[serde(skip_serializing_if = "eh_assinatura")]
    tipo: TipoBloco,
    unidade: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    destino: Option<UnidadeAtual>,
    #[serde(skip_serializing_if = "Option::is_none")]
    atuais: Option<Vec<UnidadeAtual>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ja_associada: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    descricao_anterior: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    descricao: Option<String>,
    mudaria: bool,
    alterado: bool,
}

fn chave(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn escolher(para: &str, itens: &[(String, String)]) -> Result<UnidadeAtual, ErroDestino> {
    let termo = chave(para);
    let mut exatos = itens.iter().filter(|(_, descricao)| {
        chave(descricao) == termo
            || descricao
                .split_once(" - ")
                .is_some_and(|(sigla, nome)| chave(sigla) == termo || chave(nome) == termo)
    });
    let (id, nome) = exatos.next().ok_or(ErroDestino::DestinoNaoOferecido)?;
    if exatos.next().is_some() {
        return Err(ErroDestino::DestinoAmbiguo);
    }
    Ok(UnidadeAtual {
        id: id.clone(),
        nome: nome.clone(),
    })
}

fn projetar_destino(
    numero: &str,
    tipo: TipoBloco,
    unidade: String,
    atuais: Vec<UnidadeAtual>,
    destino: UnidadeAtual,
) -> Previa {
    let existente = atuais.iter().find(|atual| atual.id == destino.id);
    let ja_associada = existente.is_some();
    let destino = existente.cloned().unwrap_or(destino);
    Previa {
        bloco: numero.to_owned(),
        tipo,
        unidade,
        destino: Some(destino),
        atuais: Some(atuais),
        ja_associada: Some(ja_associada),
        descricao_anterior: None,
        descricao: None,
        mudaria: !ja_associada,
        alterado: false,
    }
}

fn normalizar_descricao(texto: &str) -> Result<String, ErroDestino> {
    let normalizada = texto.replace("\r\n", "\n").replace('\r', "\n");
    if normalizada.trim().is_empty()
        || normalizada.contains('\0')
        || normalizada.encode_utf16().count() > 4000
    {
        return Err(ErroDestino::DescricaoInvalida);
    }
    Ok(normalizada)
}

fn executar_via<V: EnvioDoControle>(
    mut abertura: Abertura<'_, '_, V>,
    unidade_esperada: Option<&str>,
    tipo: TipoBloco,
    numero: &str,
    para: Option<&str>,
    descricao: Option<&str>,
    confirmar: bool,
) -> Result<Previa, ErroDestino> {
    if tipo == TipoBloco::Interno && para.is_some() {
        return Err(ErroDestino::DestinoNaoSuportadoParaInterno);
    }
    let descricao_pedida = descricao.map(normalizar_descricao).transpose()?;
    let sessao = abertura.sessao;
    if sessao.origem() == "https://sei.test/sei" && tipo != TipoBloco::Assinatura {
        return Err(ErroDestino::TipoIndisponivelNaBancada);
    }
    let (unidade, aberta) = abertura.lista(tipo, unidade_esperada)?;
    let super::abertura::ListaAberta {
        tela: tela_lista,
        lista,
        ..
    } = aberta;
    let cookie = sessao.cookie().valor()?;
    let url = lista
        .url_de_alteracao_tipado(&tela_lista.instalacao, &tela_lista.url, numero, tipo)
        .map_err(FalhaLeitura::from)?;
    // Política da bancada, não uma regra inferida para instalações SEI.
    if sessao.origem() == "https://sei.test/sei"
        && !lista.lista.itens.iter().any(|linha| {
            linha.numero == numero && linha.estado == crate::bloco_estado::EstadoDoBloco::Gerado
        })
    {
        return Err(ErroDestino::EstadoNaoGerado);
    }
    let resposta = abertura.envio.get(&url, cookie)?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&resposta.mime)
        .ok_or(ErroDestino::CharsetNaoSuportado)?;
    let html = transporte::decodificar_resposta(resposta)?;
    let atuais = cadastro::ler(&html, numero)?;
    let cadastro_atual = if descricao_pedida.is_some() || confirmar {
        Some(cadastro::ler_confirmacao(&html, numero)?)
    } else {
        None
    };
    let tela = TelaServida {
        url: &url,
        html: &html,
        codificacao,
    };
    let mut previa = if let Some(para) = para {
        let declarada = ajax::url_publicada(&html).ok_or(ErroDestino::AutocompleteNaoDeclarado)?;
        let consulta = derivar_consulta_ajax(
            &CONSULTA,
            &tela_lista.instalacao,
            &tela,
            &declarada,
            &[("palavras_pesquisa", para)],
        )?;
        let itens = ler_resposta_da_consulta(abertura.envio.post(consulta, cookie)?)?;
        projetar_destino(numero, tipo, unidade, atuais, escolher(para, &itens)?)
    } else {
        Previa {
            bloco: numero.to_owned(),
            tipo,
            unidade,
            destino: None,
            atuais: None,
            ja_associada: None,
            descricao_anterior: None,
            descricao: None,
            mudaria: false,
            alterado: false,
        }
    };
    let mudou_destino = previa.ja_associada == Some(false);
    let mut mudou_descricao = false;
    if let Some(nova) = descricao_pedida.as_ref() {
        let anterior = cadastro_atual
            .as_ref()
            .map(|c| c.descricao.clone())
            .ok_or(cadastro::ErroCadastro::Forma)?;
        mudou_descricao = anterior != *nova;
        previa.descricao_anterior = Some(anterior);
        previa.descricao = Some(nova.clone());
    }
    previa.mudaria = mudou_destino || mudou_descricao;
    if confirmar && previa.mudaria {
        let mut esperado = cadastro_atual.ok_or(cadastro::ErroCadastro::Forma)?;
        let novo_destino = if mudou_destino {
            previa.destino.as_ref()
        } else {
            None
        };
        let nova_desc = if mudou_descricao {
            previa.descricao.as_deref()
        } else {
            None
        };
        let submissao = submissao::derivar(
            &tela_lista.instalacao,
            &tela,
            &previa.unidade,
            tipo,
            numero,
            &esperado,
            novo_destino,
            nova_desc,
        )?;
        let antes = confirmacao::ler_detalhe_tipado(
            &tela_lista.instalacao,
            &tela_lista.url,
            &lista,
            numero,
            tipo,
            cookie,
            abertura.envio,
        )?;
        if let Some(novo) = novo_destino {
            esperado.destinos.push(novo.clone());
        }
        if let Some(nova) = nova_desc {
            esperado.descricao = nova.to_owned();
        }
        confirmacao::enviar_e_conferir(
            abertura,
            &previa.unidade,
            tipo,
            numero,
            submissao,
            &esperado,
            &antes,
        )?;
        previa.alterado = true;
    }
    Ok(previa)
}

pub(super) fn executar(
    cli: &Cli,
    tipo: TipoBloco,
    numero: &str,
    para: Option<&str>,
    descricao: Option<&str>,
    confirmar: bool,
) -> anyhow::Result<()> {
    let arquivos = configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    if confirmar {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::BlocoAlterarDestino,
            sessao.origem(),
        )?;
    }
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let previa = executar_via(
        Abertura::nova(&sessao, &colheita, &mut EnvioHttps),
        cli.unidade.as_deref(),
        tipo,
        numero,
        para,
        descricao,
        confirmar,
    )?;
    if cli.json {
        println!("{}", serde_json::to_string_pretty(&previa)?);
    } else if let Some(destino) = &previa.destino {
        if confirmar {
            println!(
                "IES: bloco {} na unidade de origem {:?}: {} (ID {}); {}.",
                previa.bloco,
                previa.unidade,
                destino.nome,
                destino.id,
                if previa.alterado {
                    "alteração conferida"
                } else {
                    "sem alteração necessária; nada gravado"
                },
            );
        } else {
            println!(
                "IES: prévia bloco {} na unidade de origem {:?}: {} (ID {}); {}; nenhuma alteração enviada.",
                previa.bloco,
                previa.unidade,
                destino.nome,
                destino.id,
                if previa.ja_associada == Some(true) && !previa.mudaria {
                    "já associada"
                } else if previa.ja_associada == Some(true) {
                    "já associada; atualizaria descrição"
                } else {
                    "acrescentaria"
                },
            );
        }
    } else if confirmar {
        println!(
            "IES: bloco {} ({}) na unidade de origem {:?}: {}.",
            previa.bloco,
            previa.tipo.rotulo(),
            previa.unidade,
            if previa.alterado {
                "descrição alterada e conferida"
            } else {
                "descrição já coincidente; nada gravado"
            },
        );
    } else {
        println!(
            "IES: prévia bloco {} ({}) na unidade de origem {:?}: {}; nenhuma alteração enviada.",
            previa.bloco,
            previa.tipo.rotulo(),
            previa.unidade,
            if previa.mudaria {
                "alteraria descrição"
            } else {
                "descrição já coincidente"
            },
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests;
