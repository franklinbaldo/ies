//! Candidato privado #880/R443, base 55b0d8f4; não compilado.
//! Destino: `src/marcadores_unidade_cli/criar_confirmado.rs`.
//! Requer mod confirmacao (R442), `AcaoDoSei::MarcadorAlterar` e
//! `EfeitoAvaliado::AlteraCadastroDeMarcadoresDaUnidade` (sem campo).
//! Somente bancada; não é reprodução do wire original.
use super::{confirmacao, cor_do_formulario, link_novo, url_publicada};
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::id_decimal_do_controlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, OperacaoDeFormulario, RespostaDoEnvio,
    ResultadoDoEnvio, SubmissaoDerivada, TelaServida, derivar_submissao, enviar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::marcadores_unidade::Estado;
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::{envio_post, get_https, sessao::ReferenciasDaSessao};
use anyhow::{Context, ensure};

const ORIGEM: &str = "https://sei.test/sei";
const CRIAR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::MarcadorCadastrar,
    formulario: "frmMarcadorCadastro",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmCadastrarMarcador"),
    campos_ocultos_exigidos: &["hdnStaIcone"],
    campos_ocultos_reescritos: &["hdnStaIcone"],
    campos_usuario: &["txtNome", "txaDescricao"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::AlteraCadastroDeMarcadoresDaUnidade,
};

pub(super) struct Pedido<'a> {
    pub(super) unidade: Option<&'a str>,
    pub(super) nome: &'a str,
    pub(super) cor: &'a str,
    pub(super) descricao: &'a str,
}

#[derive(serde::Serialize)]
pub(super) struct Recibo {
    unidade: String,
    id: String,
    nome: String,
    codigo_cor: String,
    descricao: String,
    rotulo: String,
    criado: bool,
    requisicoes: u8,
}

fn unidade_exata(html: &HtmlServido, esperada: &str) -> anyhow::Result<()> {
    ensure!(
        crate::controle_contexto::unidade_html(&arvore(html))?.as_deref() == Some(esperada),
        "UnidadeNaoConfirmada"
    );
    Ok(())
}

fn preparar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    pedido: &Pedido<'_>,
) -> anyhow::Result<(String, SubmissaoDerivada)> {
    confirmacao::exigir_texto(pedido.nome, pedido.descricao)?;
    let sintetico = instalacao.url_base() == ORIGEM;
    if !sintetico {
        let dom = arvore(tela.html);
        let form = crate::formulario_web::localizar_formulario(&dom, CRIAR.formulario)?;
        let mut ids = form
            .elementos("input")
            .filter(|n| n.atributo("name") == Some("hdnIdMarcador"));
        if let Some(id) = ids.next() {
            ensure!(
                ids.next().is_none()
                    && id.atributo("type") == Some("hidden")
                    && id.atributo("value") == Some(""),
                "IdentidadeCadastroDivergente"
            );
        }
    }
    let codigo = cor_do_formulario(tela.html, tela.url, instalacao, pedido.cor)?;
    let submissao = derivar_submissao(
        &CRIAR,
        instalacao,
        tela,
        Some(unidade),
        &[
            ("txtNome", pedido.nome),
            ("txaDescricao", pedido.descricao),
            ("hdnStaIcone", &codigo),
        ],
    )?;
    if sintetico {
        // O derivador omite controles de usuário sem par fornecido.
        // Não enviar selStaIcone (transformado pelo ddslick no Todos).
        // Também recusar qualquer oculto extra; este é o perfil sintético fechado.
        let campos = submissao.nomes_dos_campos();
        let esperados = [
            "txtNome",
            "txaDescricao",
            "hdnStaIcone",
            "sbmCadastrarMarcador",
        ];
        ensure!(
            campos.len() == esperados.len()
                && esperados
                    .iter()
                    .all(|n| campos.iter().any(|c| c.as_str() == *n)),
            "PerfilSinteticoDoFormularioDivergente"
        );
    }
    Ok((codigo, submissao))
}

// Location da bancada ou do SEI real após marcador_cadastrar.
fn id_do_retorno(local: &str, url_post: &str, instalacao: &Instalacao) -> anyhow::Result<String> {
    let sintetico = instalacao.url_base() == ORIGEM;
    let sem_fragmento = if sintetico {
        local
    } else {
        local.split('#').next().unwrap_or(local)
    };
    let acao = if sintetico {
        AcaoDoSei::MarcadorAlterar
    } else {
        AcaoDoSei::MarcadorListar
    };
    let _ = url_publicada(sem_fragmento, url_post, instalacao, acao)?;
    let id = id_decimal_do_controlador(sem_fragmento, "id_marcador")
        .map_err(|_| anyhow::anyhow!("IdentidadeDoRetornoNaoConfirmada"))?;
    ensure!(
        !id.is_empty() && id.len() <= 20 && id.bytes().all(|b| b.is_ascii_digit()),
        "IdentidadeDoRetornoNaoConfirmada"
    );
    Ok(id.to_owned())
}

fn ler_tela(
    sessao: &ReferenciasDaSessao,
    instalacao: &Instalacao,
    url: &str,
    acao: AcaoDoSei,
    requisicoes: &mut u8,
) -> anyhow::Result<(HtmlServido, String)> {
    let base = instalacao.url_base();
    let href = url
        .strip_prefix(&base)
        .and_then(|resto| resto.strip_prefix('/'))
        .context("LinkInvalido")?;
    ensure!(
        url_publicada(href, sessao.url_do_controle(), instalacao, acao)? == url,
        "LinkInvalido"
    );
    *requisicoes = requisicoes.saturating_add(1);
    let resposta = get_https(url, sessao.cookie().valor()?)?;
    let mime = resposta.mime.clone();
    Ok((crate::transporte::decodificar_resposta(resposta)?, mime))
}

/// Fluxo de confirmação sem relogin, retry ou Location.
/// Só emite recibo após GET independente de catálogo e detalhe por ID.
/// Em qualquer falha após tentativa de POST, a operação fica incerta;
/// o usuário deve conferir antes de repetir.
pub(super) fn confirmar(
    sessao: &ReferenciasDaSessao,
    pedido: &Pedido<'_>,
) -> anyhow::Result<Recibo> {
    crate::origem_de_treinamento::exigir(
        crate::origem_de_treinamento::Escrita::MarcadorCriar,
        sessao.origem(),
    )?;
    confirmacao::exigir_texto(pedido.nome, pedido.descricao)?;
    // O leitor de catálogo apara nome; não confirmar valores que ele não
    // consegue distinguir literalmente. A prévia original fica intacta.
    ensure!(pedido.nome.trim() == pedido.nome, "NomeNaoRepresentavel");
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let catalogo = super::catalogo::obter(sessao, &indice, pedido.unidade)?;
    let unidade = catalogo.unidade;
    let url_lista = catalogo.url;
    let instalacao = &catalogo.instalacao;
    let mut requisicoes = catalogo.requisicoes;
    let vista_inicial = super::filtro_sn::valor(&catalogo.html)?;
    let (anterior, mime_lista) = if vista_inicial == Some(Estado::Inativo) {
        let (html, mime, reqs) = super::filtro_sn::mudar(
            sessao,
            instalacao,
            &unidade,
            &url_lista,
            &catalogo.html,
            &catalogo.mime,
            Estado::Ativo,
        )?;
        requisicoes = requisicoes.saturating_add(reqs);
        (html, mime)
    } else {
        (catalogo.html, catalogo.mime)
    };
    unidade_exata(&anterior, &unidade)?;
    let antes_cat = super::paginacao::ler_todas_lista(
        instalacao,
        sessao.cookie(),
        &unidade,
        &url_lista,
        anterior.clone(),
        &mime_lista,
    )?;
    requisicoes = requisicoes.saturating_add(antes_cat.requisicoes);
    let antes = &antes_cat.lista;
    confirmacao::exigir_anterior(antes, pedido.nome)?;
    let url_novo = link_novo(&anterior, &url_lista, instalacao)?;
    let (formulario, mime) = ler_tela(
        sessao,
        instalacao,
        &url_novo,
        AcaoDoSei::MarcadorCadastrar,
        &mut requisicoes,
    )?;
    unidade_exata(&formulario, &unidade)?;
    let codificacao =
        crate::pagina_do_controle::codificacao_da_tela(&mime).context("CharsetNaoSuportado")?;
    let tela = TelaServida {
        url: &url_novo,
        html: &formulario,
        codificacao,
    };
    let (codigo, submissao) = preparar(instalacao, &tela, &unidade, pedido)?;
    requisicoes = requisicoes.saturating_add(1);
    let resposta = enviar_submissao_via(submissao, sessao.cookie(), envio_post::enviar_post)
        .context("CriacaoNaoConfirmada: confira antes de repetir")?;
    // A leitura do retorno só estabelece identidade candidata. Mesmo um
    // 302 correto sem efeito não produz recibo. Nunca seguir o Location.
    let verificar = || -> anyhow::Result<Recibo> {
        let RespostaDoEnvio::Redirecionamento(retorno) = resposta else {
            anyhow::bail!("RetornoSinteticoSemIdentidade");
        };
        let local = retorno
            .localizacao()
            .context("RetornoSinteticoSemIdentidade")?;
        let id = id_do_retorno(local, retorno.url_do_envio(), instalacao)?;
        let (posterior, mime_post) = ler_tela(
            sessao,
            instalacao,
            &url_lista,
            AcaoDoSei::MarcadorListar,
            &mut requisicoes,
        )?;
        unidade_exata(&posterior, &unidade)?;
        let depois_cat = super::paginacao::ler_todas_lista(
            instalacao,
            sessao.cookie(),
            &unidade,
            &url_lista,
            posterior.clone(),
            &mime_post,
        )?;
        requisicoes = requisicoes.saturating_add(depois_cat.requisicoes);
        let novo = confirmacao::candidato(antes, &depois_cat.lista, pedido.nome)?;
        ensure!(novo.id == id, "IdentidadeDoRetornoDivergente");
        let (_, pag_novo) = super::paginacao::localizar(&depois_cat, &id)?;
        let url_detalhe = confirmacao::link_edicao(&pag_novo.html, &pag_novo.url, instalacao, &id)?;
        let (detalhe, _) = ler_tela(
            sessao,
            instalacao,
            &url_detalhe,
            AcaoDoSei::MarcadorAlterar,
            &mut requisicoes,
        )?;
        confirmacao::conferir_detalhe(&detalhe, &unidade, pedido.nome, &codigo, pedido.descricao)?;
        if vista_inicial == Some(Estado::Inativo) {
            let (_, _, reqs) = super::filtro_sn::mudar(
                sessao,
                instalacao,
                &unidade,
                &url_lista,
                &posterior,
                &mime_post,
                Estado::Inativo,
            )?;
            requisicoes = requisicoes.saturating_add(reqs);
        }
        Ok(Recibo {
            unidade,
            rotulo: format!("{id}#{}", pedido.nome),
            id,
            nome: pedido.nome.to_owned(),
            codigo_cor: codigo,
            descricao: pedido.descricao.to_owned(),
            criado: true,
            requisicoes,
        })
    };
    verificar().context("CriacaoNaoConfirmada: confira antes de repetir")
}

pub(super) fn executar(
    unidade: Option<&str>,
    json_mode: bool,
    nome: &str,
    cor: &str,
    descricao: &str,
) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()
        .context("ConfirmacaoIndisponivel: referências ausentes ou inválidas")?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)
            .context("ConfirmacaoIndisponivel: referências inválidas")?;
    let recibo = confirmar(
        &sessao,
        &Pedido {
            unidade,
            nome,
            cor,
            descricao,
        },
    )?;
    if json_mode {
        println!("{}", serde_json::to_string(&recibo)?);
    } else {
        println!("Marcador criado e confirmado: {}.", recibo.rotulo);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formulario_web::CodificacaoDaTela;

    #[test]
    fn corpo_hipotetico_omite_select_e_preserva_codigo_zero() {
        let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
        let url = format!(
            "{ORIGEM}/controlador.php?acao=marcador_cadastrar&infra_hash={}",
            "a".repeat(64)
        );
        let html = HtmlServido::de_teste(&format!(
            "<a id='lnkInfraUnidade'>TESTE</a><form id='frmMarcadorCadastro' method='post' action='controlador.php?acao=marcador_cadastrar&amp;infra_hash={}'><button type='submit' name='sbmCadastrarMarcador' value='Salvar'>Salvar</button><select name='selStaIcone'><option value='0'>Cinza</option></select><input type='hidden' name='hdnStaIcone' value='1'><input name='txtNome'><textarea name='txaDescricao'></textarea></form>",
            "a".repeat(64)
        ));
        let tela = TelaServida {
            url: &url,
            html: &html,
            codificacao: CodificacaoDaTela::Utf8,
        };
        let pedido = Pedido {
            unidade: Some("TESTE"),
            nome: "A&B",
            cor: "Cinza",
            descricao: "x+y",
        };
        let (codigo, envio) = preparar(&instalacao, &tela, "TESTE", &pedido).unwrap();
        assert_eq!(codigo, "0");
        assert_eq!(
            envio.corpo(),
            b"sbmCadastrarMarcador=Salvar&hdnStaIcone=0&txtNome=A%26B&txaDescricao=x%2By"
        );
    }

    #[test]
    fn retorno_exige_acao_id_hash_e_origem_sinteticos() {
        let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
        let post = format!("{ORIGEM}/controlador.php?acao=marcador_cadastrar");
        let local = format!(
            "controlador.php?acao=marcador_alterar&id_marcador=502&infra_hash={}",
            "a".repeat(64)
        );
        assert_eq!(id_do_retorno(&local, &post, &instalacao).unwrap(), "502");
        for invalido in [
            local.replace("502", "x"),
            local.replace("marcador_alterar", "marcador_listar"),
            format!("{local}&id_marcador=503"),
            format!("https://outra.test/sei/{local}"),
        ] {
            assert!(id_do_retorno(&invalido, &post, &instalacao).is_err());
        }
    }
}
