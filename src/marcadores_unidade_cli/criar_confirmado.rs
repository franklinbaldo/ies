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
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::{envio_post, get_https, sessao::ReferenciasDaSessao};
use anyhow::{Context, ensure};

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
    confirmacao::exigir_bancada(&instalacao.url_base(), pedido.nome, pedido.descricao)?;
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
    // O derivador omite controles de usuário sem par fornecido.
    // Não enviar selStaIcone (transformado pelo ddslick no Todos).
    // Também recusar qualquer oculto extra; este é o perfil sintético fechado.
    let campos = submissao.nomes_dos_campos();
    let obrigatorios = [
        "txtNome",
        "txaDescricao",
        "hdnStaIcone",
        "sbmCadastrarMarcador",
    ];
    let opcionais = ["hdnInfraTipoPagina", "hdnIdMarcador"];
    ensure!(
        obrigatorios
            .iter()
            .all(|n| campos.iter().any(|c| c.as_str() == *n))
            && campos
                .iter()
                .all(|c| obrigatorios.contains(&c.as_str()) || opcionais.contains(&c.as_str())),
        "PerfilSinteticoDoFormularioDivergente"
    );
    Ok((codigo, submissao))
}

fn id_do_retorno(local: &str, url_post: &str, instalacao: &Instalacao) -> anyhow::Result<String> {
    confirmacao::exigir_bancada(&instalacao.url_base(), "x", "")?;
    let sem_frag = confirmacao::aceitar_fragmento(local, None)?;
    if url_publicada(sem_frag, url_post, instalacao, AcaoDoSei::MarcadorAlterar).is_err() {
        let _ = url_publicada(sem_frag, url_post, instalacao, AcaoDoSei::MarcadorListar)?;
        let query = sem_frag
            .strip_prefix("controlador.php?")
            .context("IdentidadeDoRetornoNaoConfirmada")?;
        let consulta = crate::consulta_do_controlador::ConsultaDoControlador::ler(query)
            .map_err(|_| anyhow::anyhow!("IdentidadeDoRetornoNaoConfirmada"))?;
        ensure!(
            consulta.unico("acao_origem") == Ok("marcador_cadastrar"),
            "IdentidadeDoRetornoNaoConfirmada"
        );
    }
    let id = id_decimal_do_controlador(sem_frag, "id_marcador")
        .map_err(|_| anyhow::anyhow!("IdentidadeDoRetornoNaoConfirmada"))?;
    confirmacao::aceitar_fragmento(local, Some(&id))?;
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
    let base = format!("{}/", instalacao.url_base());
    let href = url.strip_prefix(&base).context("OrigemNaoSintetica")?;
    ensure!(
        url_publicada(href, sessao.url_do_controle(), instalacao, acao)? == url,
        "LinkInvalido"
    );
    *requisicoes = requisicoes.saturating_add(1);
    let resposta = get_https(url, sessao.cookie().valor()?)?;
    let mime = resposta.mime.clone();
    Ok((crate::transporte::decodificar_resposta(resposta)?, mime))
}

/// Fluxo de cinco ou seis requisições, sem relogin, retry ou Location.
/// Só emite recibo após GET independente de catálogo e detalhe por ID.
/// Em qualquer falha após tentativa de POST, a operação fica incerta;
/// o usuário deve conferir antes de repetir.
pub(super) fn confirmar(
    sessao: &ReferenciasDaSessao,
    pedido: &Pedido<'_>,
) -> anyhow::Result<Recibo> {
    confirmacao::exigir_bancada(sessao.origem(), pedido.nome, pedido.descricao)?;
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
    let anterior = catalogo.html;
    unidade_exata(&anterior, &unidade)?;
    let (mut antes, filtro_inicial) = super::lista_acao::ler_catalogo_atual(&anterior)?;
    let mut filtro_trocado = false;
    if filtro_inicial == Some(crate::marcadores_unidade::Estado::Inativo) {
        let (_, _, lista_ativa) = super::lista_acao::trocar_vista(
            sessao,
            instalacao,
            &unidade,
            &url_lista,
            &anterior,
            &catalogo.mime,
            crate::marcadores_unidade::Estado::Ativo,
        )?;
        requisicoes = requisicoes.saturating_add(1);
        antes = lista_ativa;
        filtro_trocado = true;
    }
    confirmacao::exigir_anterior(&antes, pedido.nome)?;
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
        let (mut posterior, mut mime_post) = ler_tela(
            sessao,
            instalacao,
            &url_lista,
            AcaoDoSei::MarcadorListar,
            &mut requisicoes,
        )?;
        unidade_exata(&posterior, &unidade)?;
        let (mut depois, filtro_post) = super::lista_acao::ler_catalogo_atual(&posterior)?;
        if filtro_post == Some(crate::marcadores_unidade::Estado::Inativo) {
            let (html_a, mime_a, lista_a) = super::lista_acao::trocar_vista(
                sessao,
                instalacao,
                &unidade,
                &url_lista,
                &posterior,
                &mime_post,
                crate::marcadores_unidade::Estado::Ativo,
            )?;
            requisicoes = requisicoes.saturating_add(1);
            posterior = html_a;
            mime_post = mime_a;
            depois = lista_a;
        }
        let novo = confirmacao::candidato(&antes, &depois, pedido.nome)?;
        ensure!(novo.id == id, "IdentidadeDoRetornoDivergente");
        if filtro_trocado {
            let _ = super::lista_acao::restaurar_se_trocado(
                sessao,
                instalacao,
                &unidade,
                &url_lista,
                (&posterior, &mime_post),
                crate::marcadores_unidade::Estado::Inativo,
            );
        }
        let url_detalhe = confirmacao::link_edicao(&posterior, &url_lista, instalacao, &id)?;
        let (detalhe, _) = ler_tela(
            sessao,
            instalacao,
            &url_detalhe,
            AcaoDoSei::MarcadorAlterar,
            &mut requisicoes,
        )?;
        confirmacao::conferir_detalhe(&detalhe, &unidade, pedido.nome, &codigo, pedido.descricao)?;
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
    const ORIGEM: &str = "https://sei.test/sei";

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
