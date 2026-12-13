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
    InternoSemDestinos,
    DescricaoVazia,
    DestinoConflitante,
    AlteracaoAusente,
}

pub(in crate::bloco_cli) struct PedidoAlteracao<'a> {
    pub(in crate::bloco_cli) tipo: TipoBloco,
    pub(in crate::bloco_cli) para: Option<&'a str>,
    pub(in crate::bloco_cli) retirar_para: Option<&'a str>,
    pub(in crate::bloco_cli) descricao: Option<&'a str>,
}

#[derive(serde::Serialize)]
struct Previa {
    bloco: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    tipo: Option<TipoBloco>,
    unidade: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    destino: Option<UnidadeAtual>,
    #[serde(skip_serializing_if = "Option::is_none")]
    retirar: Option<UnidadeAtual>,
    #[serde(skip_serializing_if = "Option::is_none")]
    descricao_atual: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    descricao: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    atuais: Option<Vec<UnidadeAtual>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ja_associada: Option<bool>,
    mudaria: bool,
    alterado: bool,
}

fn chave(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn normalizar_nl(s: &str) -> String {
    s.replace("\r\n", "\n").replace('\r', "\n")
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

fn projetar(
    numero: &str,
    unidade: String,
    atuais: Vec<UnidadeAtual>,
    destino: UnidadeAtual,
) -> Previa {
    let existente = atuais.iter().find(|atual| atual.id == destino.id);
    let ja_associada = existente.is_some();
    let destino = existente.cloned().unwrap_or(destino);
    Previa {
        bloco: numero.to_owned(),
        tipo: None,
        unidade,
        destino: Some(destino),
        retirar: None,
        descricao_atual: None,
        descricao: None,
        atuais: Some(atuais),
        ja_associada: Some(ja_associada),
        mudaria: !ja_associada,
        alterado: false,
    }
}

fn executar_via<V: EnvioDoControle>(
    mut abertura: Abertura<'_, '_, V>,
    unidade_esperada: Option<&str>,
    numero: &str,
    pedido: PedidoAlteracao<'_>,
    confirmar: bool,
) -> Result<Previa, ErroDestino> {
    if pedido.para.is_none() && pedido.retirar_para.is_none() && pedido.descricao.is_none() {
        return Err(ErroDestino::AlteracaoAusente);
    }
    if pedido.tipo == TipoBloco::Interno && (pedido.para.is_some() || pedido.retirar_para.is_some())
    {
        return Err(ErroDestino::InternoSemDestinos);
    }
    if pedido.descricao.is_some_and(|d| d.trim().is_empty()) {
        return Err(ErroDestino::DescricaoVazia);
    }
    let sessao = abertura.sessao;
    let (unidade, aberta) = abertura.lista(pedido.tipo, unidade_esperada)?;
    let super::abertura::ListaAberta {
        tela: tela_lista,
        lista,
        ..
    } = aberta;
    let cookie = sessao.cookie().valor()?;
    let url = lista
        .url_de_alteracao_tipada(&tela_lista.instalacao, &tela_lista.url, numero, pedido.tipo)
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
    let tela = TelaServida {
        url: &url,
        html: &html,
        codificacao,
    };
    let destino = if let Some(para) = pedido.para {
        let declarada = ajax::url_publicada(&html).ok_or(ErroDestino::AutocompleteNaoDeclarado)?;
        let consulta = derivar_consulta_ajax(
            &CONSULTA,
            &tela_lista.instalacao,
            &tela,
            &declarada,
            &[("palavras_pesquisa", para)],
        )?;
        let itens = ler_resposta_da_consulta(abertura.envio.post(consulta, cookie)?)?;
        Some(escolher(para, &itens)?)
    } else {
        None
    };
    let retirar = if let Some(retirar_para) = pedido.retirar_para {
        let pares: Vec<(String, String)> = atuais
            .iter()
            .map(|a| (a.id.clone(), a.nome.clone()))
            .collect();
        let alvo = escolher(retirar_para, &pares)?;
        if destino.as_ref().is_some_and(|d| d.id == alvo.id) {
            return Err(ErroDestino::DestinoConflitante);
        }
        Some(alvo)
    } else {
        None
    };
    let legado_para_only = pedido.tipo == TipoBloco::Assinatura
        && pedido.para.is_some()
        && pedido.retirar_para.is_none()
        && pedido.descricao.is_none();
    let mut previa = if legado_para_only {
        projetar(numero, unidade, atuais, destino.expect("para presente"))
    } else {
        let descricao_atual = if pedido.descricao.is_some() {
            Some(cadastro::ler_confirmacao(&html, numero)?.descricao)
        } else {
            None
        };
        let existente = destino
            .as_ref()
            .and_then(|d| atuais.iter().find(|atual| atual.id == d.id));
        let ja_associada = destino.as_ref().map(|_| existente.is_some());
        let destino = existente.cloned().or(destino);
        let mudaria_para = destino.is_some() && ja_associada == Some(false);
        let mudaria_retirar = retirar.is_some();
        let mudaria_descricao = pedido
            .descricao
            .zip(descricao_atual.as_ref())
            .is_some_and(|(nova, atual)| normalizar_nl(nova) != normalizar_nl(atual));
        Previa {
            bloco: numero.to_owned(),
            tipo: Some(pedido.tipo),
            unidade,
            destino,
            retirar,
            descricao_atual,
            descricao: pedido.descricao.map(str::to_owned),
            atuais: (pedido.tipo != TipoBloco::Interno).then_some(atuais),
            ja_associada,
            mudaria: mudaria_para || mudaria_retirar || mudaria_descricao,
            alterado: false,
        }
    };
    if confirmar && previa.mudaria {
        let mut esperado = cadastro::ler_confirmacao(&html, numero)?;
        if let Some(d) = &previa.destino
            && !esperado.destinos.iter().any(|a| a.id == d.id)
        {
            esperado.destinos.push(d.clone());
        }
        if let Some(r) = &previa.retirar {
            esperado.destinos.retain(|a| a.id != r.id);
        }
        if let Some(nova) = pedido.descricao {
            esperado.descricao = nova.to_owned();
        }
        let submissao = submissao::derivar(
            &tela_lista.instalacao,
            &tela,
            &previa.unidade,
            pedido.tipo,
            numero,
            &esperado,
        )?;
        let antes = confirmacao::ler_detalhe_tipado(
            &tela_lista.instalacao,
            &tela_lista.url,
            &lista,
            numero,
            pedido.tipo,
            cookie,
            abertura.envio,
        )?;
        confirmacao::enviar_e_conferir(
            abertura,
            &previa.unidade,
            pedido.tipo,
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
    numero: &str,
    pedido: PedidoAlteracao<'_>,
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
        numero,
        pedido,
        confirmar,
    )?;
    if cli.json {
        println!("{}", serde_json::to_string_pretty(&previa)?);
    } else if confirmar {
        if let Some(destino) = &previa.destino
            && previa.retirar.is_none()
            && previa.descricao.is_none()
        {
            println!(
                "IES: bloco {} na unidade de origem {:?}: {} (ID {}); {}.",
                previa.bloco,
                previa.unidade,
                destino.nome,
                destino.id,
                if previa.alterado {
                    "destino acrescentado e conferido"
                } else {
                    "já associada; nada gravado"
                },
            );
        } else {
            println!(
                "IES: bloco {} ({}) na unidade de origem {:?}: {}.",
                previa.bloco,
                previa.tipo.unwrap_or(TipoBloco::Assinatura).rotulo(),
                previa.unidade,
                if previa.alterado {
                    "alterado e conferido"
                } else {
                    "já estava no estado pedido; nada gravado"
                },
            );
        }
    } else if let Some(destino) = &previa.destino
        && previa.retirar.is_none()
        && previa.descricao.is_none()
    {
        println!(
            "IES: prévia bloco {} na unidade de origem {:?}: {} (ID {}); {}; nenhuma alteração enviada.",
            previa.bloco,
            previa.unidade,
            destino.nome,
            destino.id,
            if previa.ja_associada == Some(true) {
                "já associada"
            } else {
                "acrescentaria"
            },
        );
    } else {
        println!(
            "IES: prévia bloco {} ({}) na unidade de origem {:?}: {}; nenhuma alteração enviada.",
            previa.bloco,
            previa.tipo.unwrap_or(TipoBloco::Assinatura).rotulo(),
            previa.unidade,
            if previa.mudaria {
                "aplicaria alterações"
            } else {
                "já está no estado pedido"
            },
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escolha_exata_nao_aceita_unico_parcial_nem_ambiguo() {
        let itens = vec![("007".into(), "ABC - Área".into())];
        for termo in ["ABC", "área", "ABC - Área"] {
            assert_eq!(escolher(termo, &itens).unwrap().id, "007");
        }
        assert!(matches!(
            escolher("AB", &itens),
            Err(ErroDestino::DestinoNaoOferecido)
        ));
        let mut dois = itens;
        dois.push(("7".into(), "ABC - Outra".into()));
        assert!(matches!(
            escolher("ABC", &dois),
            Err(ErroDestino::DestinoAmbiguo)
        ));
    }

    #[test]
    fn previa_preserva_rotulo_e_id_lexical() {
        let atuais = vec![UnidadeAtual {
            id: "007".into(),
            nome: "Anterior".into(),
        }];
        for (id, ja, nome) in [("007", true, "Anterior"), ("7", false, "Novo")] {
            let previa = projetar(
                "10",
                "ORIGEM".into(),
                atuais.clone(),
                UnidadeAtual {
                    id: id.into(),
                    nome: "Novo".into(),
                },
            );
            let destino = previa.destino.expect("destino");
            assert_eq!(destino.id, id);
            assert_eq!(destino.nome, nome);
            assert_eq!(previa.ja_associada, Some(ja));
            assert_eq!(previa.mudaria, !ja);
            assert!(!previa.alterado);
            assert_eq!(previa.atuais, Some(atuais.clone()));
        }
    }
}
