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
    mut abertura: Abertura<'_, '_, V>,
    unidade_esperada: Option<&str>,
    numero: &str,
    para: &str,
    confirmar: bool,
) -> Result<Previa, ErroDestino> {
    let sessao = abertura.sessao;
    let (unidade, aberta) = abertura.lista(TipoBloco::Assinatura, unidade_esperada)?;
    let super::abertura::ListaAberta {
        tela: tela_lista,
        lista,
        ..
    } = aberta;
    let cookie = sessao.cookie().valor()?;
    let url = lista
        .url_de_alteracao(&tela_lista.instalacao, &tela_lista.url, numero)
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
    let declarada = ajax::url_publicada(&html).ok_or(ErroDestino::AutocompleteNaoDeclarado)?;
    let tela = TelaServida {
        url: &url,
        html: &html,
        codificacao,
    };
    let consulta = derivar_consulta_ajax(
        &CONSULTA,
        &tela_lista.instalacao,
        &tela,
        &declarada,
        &[("palavras_pesquisa", para)],
    )?;
    let itens = ler_resposta_da_consulta(abertura.envio.post(consulta, cookie)?)?;
    let mut previa = projetar(numero, unidade, atuais, escolher(para, &itens)?);
    if confirmar && previa.mudaria {
        let mut esperado = cadastro::ler_confirmacao(&html, numero)?;
        let submissao = submissao::derivar(
            &tela_lista.instalacao,
            &tela,
            &previa.unidade,
            numero,
            &esperado,
            &previa.destino,
        )?;
        let antes = confirmacao::ler_detalhe(
            &tela_lista.instalacao,
            &tela_lista.url,
            &lista,
            numero,
            cookie,
            abertura.envio,
        )?;
        esperado.destinos.push(previa.destino.clone());
        confirmacao::enviar_e_conferir(
            abertura,
            &previa.unidade,
            numero,
            submissao,
            &esperado,
            &antes,
        )?;
        previa.alterado = true;
    }
    Ok(previa)
}

pub(super) fn executar(cli: &Cli, numero: &str, para: &str, confirmar: bool) -> anyhow::Result<()> {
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
        para,
        confirmar,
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
