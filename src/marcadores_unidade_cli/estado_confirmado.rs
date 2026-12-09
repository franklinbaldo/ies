//! #880: hipótese sintética de transição de estado, sem exclusão.
use super::{confirmacao, url_publicada};
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::id_decimal_do_controlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, OperacaoDeFormulario, RespostaDoEnvio,
    ResultadoDoEnvio, TelaServida, derivar_submissao, enviar_submissao_via,
};
use crate::marcadores_unidade::{self, Estado, Lista, Marcador};
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::{self, envio_post, sessao::ReferenciasDaSessao};
use anyhow::{Context, ensure};

fn alvo<'a>(lista: &'a Lista, id: &str) -> anyhow::Result<&'a Marcador> {
    ensure!(
        lista.itens.len() == lista.total_declarado,
        "CatalogoIncompleto"
    );
    lista
        .itens
        .iter()
        .find(|m| m.id == id)
        .context("MarcadorAusente")
}

fn conferir(antes: &Lista, depois: &Lista, id: &str, estado: Estado) -> anyhow::Result<()> {
    let a = alvo(antes, id)?;
    let d = alvo(depois, id)?;
    ensure!(
        d.estado == estado
            && d.nome == a.nome
            && d.cor == a.cor
            && antes.itens.len() == depois.itens.len()
            && antes
                .itens
                .iter()
                .filter(|m| m.id != id)
                .all(|m| depois.itens.contains(m)),
        "CatalogoPosteriorDivergente"
    );
    Ok(())
}

fn unidade_exata(html: &HtmlServido, unidade: &str) -> anyhow::Result<()> {
    ensure!(
        crate::controle_contexto::unidade_html(&arvore(html))?.as_deref() == Some(unidade),
        "UnidadeNaoConfirmada"
    );
    Ok(())
}

#[derive(serde::Serialize)]
struct Resultado {
    unidade: String,
    id: String,
    estado_anterior: Estado,
    estado_pedido: Estado,
    previa: bool,
    alterado: bool,
    requisicoes: u8,
}

fn operar(
    sessao: &ReferenciasDaSessao,
    indice: &crate::indice_local::IndiceLocal,
    unidade: Option<&str>,
    id: &str,
    ativo: bool,
    confirmar: bool,
) -> anyhow::Result<Resultado> {
    ensure!(
        sessao.origem() == "https://sei.test/sei",
        "OrigemNaoSintetica"
    );
    ensure!(
        id.parse::<i64>()
            .is_ok_and(|n| n > 0 && n.to_string() == id),
        "IdInvalido"
    );
    let catalogo = super::catalogo::obter(sessao, indice, unidade)?;
    let atual = catalogo.unidade;
    let instalacao = &catalogo.instalacao;
    let url_lista = catalogo.url;
    unidade_exata(&catalogo.html, &atual)?;
    let ler = |url: &str| -> anyhow::Result<_> {
        let r = transporte::get_https(url, sessao.cookie().valor()?)?;
        let mime = r.mime.clone();
        let html = transporte::decodificar_resposta(r)?;
        unidade_exata(&html, &atual)?;
        Ok((html, mime))
    };
    let html = catalogo.html;
    let antes = marcadores_unidade::ler(&html)?;
    let anterior = alvo(&antes, id)?;
    let pedido = if ativo {
        Estado::Ativo
    } else {
        Estado::Inativo
    };
    let mudou = anterior.estado != pedido;
    if mudou && confirmar {
        let acao = if ativo {
            AcaoDoSei::MarcadorReativar
        } else {
            AcaoDoSei::MarcadorDesativar
        };
        let url = confirmacao::link_edicao(&html, &url_lista, instalacao, id)?;
        let (html, mime) = ler(&url)?;
        let dom = arvore(&html);
        let mut forms = dom.com_id("frmMarcadorEstado");
        let form = forms.next().context("FormularioEstadoAusente")?;
        ensure!(forms.next().is_none(), "FormularioEstadoAmbiguo");
        let action = form.atributo("action").context("ActionAusente")?;
        url_publicada(action, &url, instalacao, acao)?;
        ensure!(
            id_decimal_do_controlador(action, "id_marcador").ok() == Some(id),
            "IdentidadeDivergente"
        );
        let mut campos = form
            .elementos("input")
            .filter(|e| e.atributo("name") == Some("hdnInfraItemId"));
        ensure!(
            campos.next().and_then(|e| e.atributo("value")) == Some(id) && campos.next().is_none(),
            "IdentidadeDivergente"
        );
        let operacao = OperacaoDeFormulario {
            acao,
            formulario: "frmMarcadorEstado",
            envio: EnvioDoFormulario::BotaoDeEnvio("sbmEstado"),
            campos_ocultos_exigidos: &["hdnInfraItemId"],
            campos_ocultos_reescritos: &[],
            campos_usuario: &[],
            resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
            unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
            efeito: EfeitoAvaliado::AlteraCadastroDeMarcadoresDaUnidade,
        };
        let tela = TelaServida {
            url: &url,
            html: &html,
            codificacao: crate::pagina_do_controle::codificacao_da_tela(&mime)
                .context("CharsetNaoSuportado")?,
        };
        let submissao = derivar_submissao(&operacao, instalacao, &tela, Some(&atual), &[])?;
        let verificar = || -> anyhow::Result<()> {
            let r = enviar_submissao_via(submissao, sessao.cookie(), envio_post::enviar_post)?;
            let RespostaDoEnvio::Redirecionamento(r) = r else {
                anyhow::bail!("RetornoInesperado");
            };
            url_publicada(
                r.localizacao().context("RetornoAusente")?,
                r.url_do_envio(),
                instalacao,
                AcaoDoSei::MarcadorListar,
            )?;
            let (posterior, _) = ler(&url_lista)?;
            conferir(&antes, &marcadores_unidade::ler(&posterior)?, id, pedido)
        };
        verificar().context("EstadoNaoConfirmado: confira antes de repetir")?;
    }
    Ok(Resultado {
        unidade: atual,
        id: id.to_owned(),
        estado_anterior: anterior.estado,
        estado_pedido: pedido,
        previa: !confirmar,
        alterado: mudou && confirmar,
        requisicoes: catalogo
            .requisicoes
            .saturating_add(if mudou && confirmar { 3 } else { 0 }),
    })
}

pub(crate) fn executar(
    unidade: Option<&str>,
    json: bool,
    id: &str,
    ativo: bool,
    confirmar: bool,
) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let r = operar(&sessao, &indice, unidade, id, ativo, confirmar)?;
    if json {
        println!("{}", serde_json::to_string(&r)?);
    } else if r.alterado {
        println!(
            "Marcador {}: estado {:?} confirmado.",
            r.id, r.estado_pedido
        );
    } else {
        println!(
            "Marcador {}: {:?} -> {:?}; nenhuma escrita realizada.",
            r.id, r.estado_anterior, r.estado_pedido
        );
    }
    Ok(())
}
