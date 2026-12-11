//! Atualiza a descrição no cadastro do documento interno.
use super::{PropriedadesLidas, cadastro_do_documento, ler_formulario, ler_link};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    consulta_do_controlador, derivar_submissao, enviar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo_concluir::escrita::{Contador, obter_tela};
use crate::processo_concluir_cli::com_sessao;
use crate::processo_obter::{PedidoDoAnexo, PedidoDoDocumento};
use crate::tela_html::{Elemento, arvore};
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use crate::{Cli, Documento, DocumentoAcao, Domain};
use anyhow::{Context, ensure};
#[cfg(test)]
use serde_json::json;

mod abertura;
pub(crate) use abertura::guardar_oferta;

const ACAO: AcaoDoSei = AcaoDoSei::DocumentoAlterar;
const FLAG: &str = "hdnFlagDocumentoCadastro";
const INCERTO: &str = "AlteracaoDaDescricaoNaoConfirmada";
const CAMPOS: &[&str] = &[
    "txtDataElaboracao",
    "rdoTextoInicial",
    "txtProtocoloDocumentoTextoBase",
    "txtTextoPadrao",
    "txtDescricao",
    "txtNumero",
    "txtNomeArvore",
    "txtDinValor",
    "rdoFormato",
    "chkSinArquivamento",
    "txtRemetente",
    "txtInteressado",
    "txtDestinatario",
    "txtAssunto",
    "txaObservacoes",
    "rdoNivelAcesso",
    "selUnidadesReabertura",
    "selSerie",
    "selTipoConferencia",
    "selInteressados",
    "selDestinatarios",
    "selAssuntos",
    "selGrauSigilo",
    "selHipoteseLegal",
];
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ACAO,
    formulario: "frmDocumentoCadastro",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &[FLAG, "hdnIdDocumento", "hdnIdProcedimento"],
    campos_ocultos_reescritos: &[FLAG],
    campos_usuario: CAMPOS,
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::DocumentoEditado,
    },
};

fn opcoes(select: Elemento<'_>) -> Vec<String> {
    let disponiveis: Vec<_> = select
        .elementos("option")
        .filter(|o| !o.presente("disabled"))
        .collect();
    let mut marcadas: Vec<_> = disponiveis
        .iter()
        .copied()
        .filter(|o| o.presente("selected"))
        .collect();
    if !select.presente("multiple") {
        marcadas = marcadas
            .last()
            .or_else(|| disponiveis.first())
            .copied()
            .into_iter()
            .collect();
    }
    marcadas
        .into_iter()
        .map(|opcao| {
            opcao
                .atributo("value")
                .map_or_else(|| opcao.texto(), str::to_owned)
        })
        .collect()
}

fn conferir_lupas(form: Elemento<'_>) -> anyhow::Result<()> {
    for (select, oculto) in [
        ("selInteressados", "hdnInteressados"),
        ("selDestinatarios", "hdnDestinatarios"),
        ("selAssuntos", "hdnAssuntos"),
    ] {
        if let Some(lista) = form.com_id(select).next() {
            let mut pares = Vec::new();
            for opcao in lista.elementos("option") {
                let id = opcao
                    .atributo("value")
                    .filter(|v| !v.is_empty())
                    .context("ItemDeCadastroSemIdentidade")?;
                pares.push((id, opcao.texto()));
            }
            if !pares.is_empty() {
                let publicado = form
                    .elementos("input")
                    .find(|no| no.atributo("name") == Some(oculto))
                    .and_then(|no| no.atributo("value"));
                let esperado = crate::formulario_web::valor_da_lupa(
                    pares.iter().map(|(id, rotulo)| (*id, rotulo.as_str())),
                );
                ensure!(
                    publicado == Some(esperado.as_str()),
                    "ListaDeCadastroNaoConfirmada"
                );
            }
        }
    }
    Ok(())
}

fn campos(form: Elemento<'_>, descricao: &str) -> anyhow::Result<Vec<(String, String)>> {
    conferir_lupas(form)?;
    let mut campos = vec![(FLAG.to_owned(), "2".to_owned())];
    for no in form.descendentes().filter(|no| !no.presente("disabled")) {
        let Some(nome) = no.atributo("name") else {
            continue;
        };
        let tipo = no.atributo("type").unwrap_or("text");
        let valores = match (no.nome(), tipo) {
            ("input", "hidden" | "button" | "submit" | "reset" | "image") => continue,
            ("input", "checkbox" | "radio") if no.presente("checked") => {
                vec![no.atributo("value").unwrap_or("on").to_owned()]
            }
            ("input", "checkbox" | "radio" | "file") => continue,
            ("input", _) if nome == "txtDescricao" => {
                let limite: usize = no
                    .atributo("maxlength")
                    .context("LimiteDaDescricaoAusente")?
                    .parse()?;
                ensure!(
                    !descricao.as_bytes().contains(&0)
                        && descricao.encode_utf16().count() <= limite,
                    "DescricaoDeDocumentoInvalida"
                );
                vec![descricao.to_owned()]
            }
            ("input", _) => vec![no.atributo("value").unwrap_or_default().to_owned()],
            ("select", _) => opcoes(no),
            ("textarea", _) => vec![no.texto()],
            _ => continue,
        };
        campos.extend(valores.into_iter().map(|valor| (nome.to_owned(), valor)));
    }
    ensure!(
        campos.iter().any(|(nome, _)| nome == "txtDescricao"),
        "DescricaoSemEdicao"
    );
    Ok(campos)
}

fn derivar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    (processo, documento): (&str, &str),
    unidade: Option<&str>,
    descricao: &str,
) -> anyhow::Result<SubmissaoDerivada> {
    ensure!(
        crate::documento_criar::cadastro_oferece_salvar(tela.html),
        "EnvioDeAlteracaoDesconhecido"
    );
    let dom = arvore(tela.html);
    let form = cadastro_do_documento(&dom, documento, processo)?;
    let campos = campos(form, descricao)?;
    let pares: Vec<_> = campos
        .iter()
        .map(|(nome, valor)| (nome.as_str(), valor.as_str()))
        .collect();
    let envio = derivar_submissao(&OPERACAO, instalacao, tela, unidade, &pares)?;
    let endereco = envio
        .url()
        .strip_prefix(&format!("{}/", instalacao.url_base()))
        .context("EnvioDeAlteracaoInvalido")?;
    conferir_endereco_relativo_por(instalacao, endereco, ACAO, "id_procedimento", processo)?;
    Ok(envio)
}

fn retorno_confere(
    instalacao: &Instalacao,
    (processo, documento): (&str, &str),
    url: &str,
    localizacao: Option<&str>,
) -> anyhow::Result<()> {
    let consulta = localizacao
        .and_then(|loc| consulta_do_controlador(loc, url))
        .context(INCERTO)?;
    let href = format!("controlador.php?{consulta}");
    let acao = AcaoDoSei::ArvoreVisualizar;
    conferir_endereco_relativo_por(instalacao, &href, acao, "id_procedimento", processo)
        .context(INCERTO)?;
    conferir_endereco_relativo_por(instalacao, &href, acao, "id_documento", documento)
        .context(INCERTO)?;
    let consulta = ConsultaDoControlador::ler(consulta).context(INCERTO)?;
    ensure!(
        consulta.sem_chaves_repetidas()
            && consulta.acao_de_origem() == Ok(ACAO.como_na_url())
            && consulta.unico("atualizar_arvore") == Ok("1"),
        INCERTO
    );
    Ok(())
}

fn conferir_releitura(
    mut antes: PropriedadesLidas,
    depois: PropriedadesLidas,
    descricao: &str,
) -> anyhow::Result<()> {
    descricao.clone_into(&mut antes.descricao);
    ensure!(antes == depois, INCERTO);
    Ok(())
}

pub(crate) fn tentar_alterar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Documento(Documento {
        acao:
            Some(DocumentoAcao::Alterar {
                numero,
                descricao,
                confirmar,
            }),
        processo,
        ..
    }) = &cli.command
    else {
        return None;
    };
    Some(com_sessao(cli, |sessao, indice| {
        if *confirmar {
            crate::origem_de_treinamento::exigir_origem(sessao.origem)?;
        }
        let instalacao = Instalacao::interpretar(sessao.origem).context("InstalacaoInvalida")?;
        let pedido = PedidoDoDocumento {
            numero,
            processo: processo.as_ref(),
            unidade: cli.unidade.as_deref(),
            anexo: PedidoDoAnexo::default(),
        };
        let mut envio = EnvioHttps;
        let mut rede = Contador::novo(&mut envio);
        let aberto = abertura::abrir(sessao, &pedido, indice, &instalacao, &mut rede)?;
        let alvo = (aberto.processo.as_str(), aberto.documento.as_str());
        let antes = &aberto.propriedades;
        let descricao_anterior = antes.descricao.clone();
        let estado = if &descricao_anterior == descricao {
            EstadoAlteracaoDocumento::SemAlteracao
        } else {
            let tela = TelaServida {
                url: &aberto.url,
                html: &aberto.html,
                codificacao: codificacao_da_tela(&aberto.mime)
                    .context("CharsetDeCadastroInesperado")?,
            };
            let post = derivar(
                &instalacao,
                &tela,
                alvo,
                aberto.unidade.as_deref(),
                descricao,
            )?;
            if *confirmar {
                let resposta = enviar_submissao_via(post, sessao.cookie, |post, cookie| {
                    rede.post(post, cookie)
                })
                .context(INCERTO)?;
                let RespostaDoEnvio::Redirecionamento(retorno) = resposta else {
                    anyhow::bail!(INCERTO);
                };
                retorno_confere(
                    &instalacao,
                    alvo,
                    retorno.url_do_envio(),
                    retorno.localizacao(),
                )?;
                let (nova, _) =
                    obter_tela(&mut rede, &aberto.cookie, &aberto.url).context(INCERTO)?;
                let depois = ler_formulario(&nova, alvo.1, alvo.0).context(INCERTO)?;
                ensure!(
                    aberto.releitura_confere_unidade(&instalacao, &nova),
                    INCERTO
                );
                conferir_releitura(aberto.propriedades, depois, descricao)?;
                EstadoAlteracaoDocumento::Confirmado
            } else {
                EstadoAlteracaoDocumento::Previa
            }
        };
        if cli.json {
            let mut valor = serde_json::to_value(ReciboAlteracaoDocumento {
                numero: numero.as_str(),
                id_documento: alvo.1,
                id_procedimento: alvo.0,
                descricao_anterior: &descricao_anterior,
                descricao,
                estado,
                requisicoes: rede.feitas(),
            })?;
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else {
            println!(
                "Descrição do documento {} ({}): {descricao}",
                numero.as_str(),
                estado.codigo()
            );
        }
        Ok(())
    }))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum EstadoAlteracaoDocumento {
    SemAlteracao,
    Previa,
    Confirmado,
}

impl EstadoAlteracaoDocumento {
    const fn codigo(self) -> &'static str {
        match self {
            Self::SemAlteracao => "sem_alteracao",
            Self::Previa => "previa",
            Self::Confirmado => "confirmado",
        }
    }
}

#[derive(serde::Serialize)]
struct ReciboAlteracaoDocumento<'a> {
    numero: &'a str,
    id_documento: &'a str,
    id_procedimento: &'a str,
    descricao_anterior: &'a str,
    descricao: &'a str,
    estado: EstadoAlteracaoDocumento,
    requisicoes: u8,
}

#[cfg(test)]
mod acervo;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recibo_alteracao_documento_preserva_json_legado() {
        for (estado, texto) in [
            (EstadoAlteracaoDocumento::SemAlteracao, "sem_alteracao"),
            (EstadoAlteracaoDocumento::Previa, "previa"),
            (EstadoAlteracaoDocumento::Confirmado, "confirmado"),
        ] {
            let novo = serde_json::to_value(ReciboAlteracaoDocumento {
                numero: "0001234",
                id_documento: "10",
                id_procedimento: "20",
                descricao_anterior: "Antes",
                descricao: "Depois",
                estado,
                requisicoes: 2,
            })
            .unwrap();
            let legado = json!({
                "numero": "0001234",
                "id_documento": "10",
                "id_procedimento": "20",
                "descricao_anterior": "Antes",
                "descricao": "Depois",
                "estado": texto,
                "requisicoes": 2,
            });
            assert_eq!(novo, legado);
            assert_eq!(
                serde_json::to_string(&novo).unwrap(),
                serde_json::to_string(&legado).unwrap()
            );
        }
    }
}
