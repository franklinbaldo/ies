//! Destino de bloco (#876): prévia e confirmação exclusiva da bancada sintética.
mod ajax;
pub(in crate::bloco_cli) mod cadastro;
pub(in crate::bloco_cli) mod confirmacao;
mod submissao;

use super::{EnvioDoControle, EnvioHttps, FalhaLeitura, ReferenciasDaSessao};
use crate::bloco::{self, TipoBloco};
use crate::formulario_web::{
    ConsultaAjax, EfeitoAvaliado, ErroSubmissaoFormulario, TelaServida, derivar_consulta_ajax,
};
use crate::processo_enviar::{FalhaDaConsulta, ler_resposta_da_consulta};
use crate::transporte::FalhaTransporte;
use crate::{Cli, configuracao, controle_reconhecido, transporte};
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
    CharsetNaoSuportado,
    AutocompleteNaoDeclarado,
    DestinoNaoOferecido,
    DestinoAmbiguo,
    OrigemNaoSintetica,
    EstadoNaoGerado,
}

#[derive(serde::Serialize)]
struct Previa {
    bloco: String,
    unidade: String,
    destino: UnidadeAtual,
    atuais: Vec<UnidadeAtual>,
    ja_associada: bool,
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
        unidade,
        destino,
        atuais,
        ja_associada,
        mudaria: !ja_associada,
        alterado: false,
    }
}

fn executar_via<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade_esperada: Option<&str>,
    numero: &str,
    para: &str,
    confirmar: bool,
    envio: &mut V,
) -> Result<Previa, ErroDestino> {
    let controle = super::ler_tela_via(
        sessao.url_do_controle(),
        sessao.cookie(),
        sessao.origem(),
        |url, cookie| envio.get(url, cookie),
    )?;
    let unidade =
        controle_reconhecido::unidade_do_controle(&controle.html).map_err(FalhaLeitura::from)?;
    if unidade_esperada
        .is_some_and(|v| v.split_whitespace().collect::<Vec<_>>().join(" ") != unidade)
    {
        return Err(FalhaLeitura::UnidadeInesperada.into());
    }
    let url_lista = bloco::link_do_menu(
        &controle.instalacao,
        &controle.url,
        &controle.html,
        TipoBloco::Assinatura,
    )
    .map_err(FalhaLeitura::from)?;
    let cookie = sessao.cookie().valor()?;
    let html = transporte::decodificar_resposta(envio.get(&url_lista, cookie)?)?;
    let lista = bloco::ler_lista(&html, TipoBloco::Assinatura).map_err(FalhaLeitura::from)?;
    let url = lista
        .url_de_alteracao(&controle.instalacao, &url_lista, numero)
        .map_err(FalhaLeitura::from)?;
    // Política da bancada, não uma regra inferida para instalações SEI.
    if sessao.origem() == "https://sei.test/sei"
        && !lista.lista.itens.iter().any(|linha| {
            linha.numero == numero && linha.estado == crate::bloco_estado::EstadoDoBloco::Gerado
        })
    {
        return Err(ErroDestino::EstadoNaoGerado);
    }
    let resposta = envio.get(&url, cookie)?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&resposta.mime)
        .ok_or(ErroDestino::CharsetNaoSuportado)?;
    let html = transporte::decodificar_resposta(resposta)?;
    let atuais = cadastro::ler(&html, numero)?;
    let declarada = ajax::url_publicada(&html).ok_or(ErroDestino::AutocompleteNaoDeclarado)?;
    let tela = TelaServida {
        url: &url,
        html: &html,
        codificacao,
    };
    let consulta = derivar_consulta_ajax(
        &CONSULTA,
        &controle.instalacao,
        &tela,
        &declarada,
        &[("palavras_pesquisa", para)],
    )?;
    let itens = ler_resposta_da_consulta(envio.post(consulta, cookie)?)?;
    let mut previa = projetar(numero, unidade, atuais, escolher(para, &itens)?);
    if confirmar && previa.mudaria {
        let mut esperado = cadastro::ler_confirmacao(&html, numero)?;
        let submissao = submissao::derivar(
            &controle.instalacao,
            &tela,
            &previa.unidade,
            numero,
            &esperado,
            &previa.destino,
        )?;
        let antes = confirmacao::ler_detalhe(
            &controle.instalacao,
            &url_lista,
            &lista,
            numero,
            cookie,
            envio,
        )?;
        esperado.destinos.push(previa.destino.clone());
        confirmacao::enviar_e_conferir(
            sessao,
            &previa.unidade,
            numero,
            submissao,
            &esperado,
            &antes,
            envio,
        )?;
        previa.alterado = true;
    }
    Ok(previa)
}

pub(super) fn executar(cli: &Cli, numero: &str, para: &str, confirmar: bool) -> anyhow::Result<()> {
    let arquivos = configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    if confirmar && sessao.origem() != "https://sei.test/sei" {
        return Err(ErroDestino::OrigemNaoSintetica.into());
    }
    let previa = executar_via(
        &sessao,
        cli.unidade.as_deref(),
        numero,
        para,
        confirmar,
        &mut EnvioHttps,
    )?;
    if cli.json {
        println!("{}", serde_json::to_string_pretty(&previa)?);
    } else if confirmar {
        println!(
            "IES: bloco {} na unidade de origem {:?}: {} (ID {}); {}.",
            previa.bloco,
            previa.unidade,
            previa.destino.nome,
            previa.destino.id,
            if previa.alterado {
                "destino acrescentado e conferido"
            } else {
                "já associada; nada gravado"
            },
        );
    } else {
        println!(
            "IES: prévia bloco {} na unidade de origem {:?}: {} (ID {}); {}; nenhuma alteração enviada.",
            previa.bloco,
            previa.unidade,
            previa.destino.nome,
            previa.destino.id,
            if previa.ja_associada {
                "já associada"
            } else {
                "acrescentaria"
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
            assert_eq!(previa.destino.id, id);
            assert_eq!(previa.destino.nome, nome);
            assert_eq!(previa.ja_associada, ja);
            assert_eq!(previa.mudaria, !ja);
            assert!(!previa.alterado);
            assert_eq!(previa.atuais, atuais);
        }
    }
}
