//! Cadastro de comentário na relação documental e confirmação por releitura.
use super::{RELACAO, conferir_url, consultar, ler, ler_cadastro_vazio, link, url_do_cadastro};
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    consulta_do_controlador, derivar_submissao, enviar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo_comentar::conferir_efeito;
use crate::processo_comentar_web::endereco_do_cadastro;
use crate::processo_comentarios::ComentariosLidos;
use crate::processo_concluir::escrita::{Contador, obter_tela};
use crate::processo_concluir_cli::com_sessao;
use crate::processo_obter::{
    EnvioDoProcesso, PedidoDoAnexo, PedidoDoDocumento, abrir_documento_na_arvore,
};
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use crate::{Cli, Documento, DocumentoAcao, Domain};
use anyhow::{Context, ensure};
use serde_json::json;

const CADASTRAR: AcaoDoSei = AcaoDoSei::ComentarioCadastrar;
const INCERTO: &str = "ComentarioDocumentalNaoConfirmado";
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: CADASTRAR,
    formulario: "frmComentarioCadastro",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmCadastrarComentario"),
    campos_ocultos_exigidos: &[],
    campos_ocultos_reescritos: &[],
    campos_usuario: &["txaDescricao"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::ComentarioNoDocumento,
    },
};

fn derivar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    (processo, relacao): (&str, &str),
    texto: &str,
) -> anyhow::Result<SubmissaoDerivada> {
    ler_cadastro_vazio(instalacao, tela.html, processo, relacao)?;
    Ok(derivar_submissao(
        &OPERACAO,
        instalacao,
        tela,
        None,
        &[("txaDescricao", texto)],
    )?)
}

fn id_do_aceite<'a>(
    instalacao: &Instalacao,
    localizacao: Option<&'a str>,
    url_post: &str,
    (processo, relacao): (&str, &str),
) -> anyhow::Result<&'a str> {
    let (localizacao, ancora) = localizacao
        .and_then(|local| local.split_once('#'))
        .context(INCERTO)?;
    let consulta = consulta_do_controlador(localizacao, url_post).context(INCERTO)?;
    crate::arvore_processo::conferir_endereco_relativo(
        instalacao,
        &format!("controlador.php?{consulta}"),
        AcaoDoSei::ComentarioListar,
        processo,
    )
    .context(INCERTO)?;
    let consulta = ConsultaDoControlador::ler(consulta).context(INCERTO)?;
    let mut relacoes = consulta.valores(RELACAO);
    let relacao_confere = relacoes.next() == Some(relacao)
        && relacoes.next().is_none_or(|valor| valor == relacao)
        && relacoes.next().is_none();
    let id = consulta.unico("id_comentario").context(INCERTO)?;
    ensure!(
        consulta.sem_chaves_repetidas_exceto(Some(RELACAO))
            && relacao_confere
            && consulta.acao_de_origem() == Ok(CADASTRAR.como_na_url())
            && consulta.unico("resultado") == Ok("1")
            && !id.is_empty()
            && id.bytes().all(|b| b.is_ascii_digit())
            && ancora.strip_prefix("ID-") == Some(id),
        INCERTO
    );
    Ok(id)
}

fn conferir_comentarios(
    antes: &ComentariosLidos,
    depois: &ComentariosLidos,
    id: &str,
    texto: &str,
) -> anyhow::Result<()> {
    ensure!(
        antes.total_declarado.checked_add(1) == Some(depois.total_declarado)
            && depois
                .itens
                .iter()
                .filter(|item| item.id != id)
                .eq(&antes.itens),
        INCERTO
    );
    conferir_efeito(depois, id, texto).context(INCERTO)
}

pub(crate) fn tentar_comentar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Documento(Documento {
        acao:
            Some(DocumentoAcao::Comentar {
                numero,
                texto,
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
        let aberto = abrir_documento_na_arvore(sessao, &pedido, indice, &mut rede)?;
        let processo = aberto.processo.id.as_str();
        let (url, relacao) = link(&instalacao, &aberto.html, &aberto.id_documento, processo)?;
        let alvo = (processo, relacao.as_str());
        let resposta = rede.get_sem_seguir(&url, &aberto.cookie)?;
        let (cadastro, antes) = if resposta.resposta.status_code == 302 {
            (
                url_do_cadastro(
                    &instalacao,
                    resposta.localizacao.as_deref(),
                    &url,
                    processo,
                    &relacao,
                )?,
                None,
            )
        } else {
            let html = crate::transporte::decodificar_resposta(resposta.resposta)?;
            let antes = ler(&instalacao, &html, processo, &relacao)?;
            let href = endereco_do_cadastro(&html)?;
            (
                conferir_url(&instalacao, &href, CADASTRAR, processo, &relacao)?,
                Some(antes),
            )
        };
        let (html, mime) = obter_tela(&mut rede, &aberto.cookie, &cadastro)?;
        let antes = match antes {
            Some(lista) => lista,
            None => ler_cadastro_vazio(&instalacao, &html, processo, &relacao)?,
        };
        let tela = TelaServida {
            url: &cadastro,
            html: &html,
            codificacao: codificacao_da_tela(&mime).context("CharsetDoComentarioNaoSuportado")?,
        };
        let post = derivar(&instalacao, &tela, alvo, texto)?;
        let mut id = None;
        if *confirmar {
            let resposta =
                enviar_submissao_via(post, sessao.cookie, |post, cookie| rede.post(post, cookie))
                    .context(INCERTO)?;
            let RespostaDoEnvio::Redirecionamento(retorno) = resposta else {
                anyhow::bail!(INCERTO);
            };
            let aceito = id_do_aceite(
                &instalacao,
                retorno.localizacao(),
                retorno.url_do_envio(),
                alvo,
            )?;
            let depois =
                consultar(&mut rede, &instalacao, alvo, &url, &aberto.cookie).context(INCERTO)?;
            conferir_comentarios(&antes, &depois.lista, aceito, texto)?;
            id = Some(aceito.to_owned());
        }
        if cli.json {
            let mut valor = json!({
                "numero": aberto.numero, "id_documento": aberto.id_documento,
                "id_procedimento": processo, "id_comentario": id, "texto": texto,
                "confirmado": *confirmar, "requisicoes": rede.feitas(),
            });
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else if let Some(id) = id {
            println!("Comentário {id} confirmado no documento {}.", aberto.numero);
        } else {
            println!(
                "Prévia de comentário no documento {}: {texto:?}.",
                aberto.numero
            );
        }
        Ok(())
    }))
}

#[cfg(test)]
mod acervo;
