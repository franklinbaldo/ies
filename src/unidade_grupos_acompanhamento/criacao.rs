//! Criação de grupo com prévia, um único POST e releitura do catálogo.
use super::{Catalogo, abrir_catalogo, catalogo_da_lista, conferir_unidade};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, OperacaoDeFormulario, RespostaDoEnvio,
    ResultadoDoEnvio, SubmissaoDerivada, TelaServida, derivar_submissao, enviar_submissao_via,
};
use crate::tela_html::arvore;
use crate::transporte::sessao::{CookieDaSessao, ReferenciasDaSessao};
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use anyhow::{Context, ensure};
use clap::{Args, Subcommand};
use serde::Serialize;

const LISTAR: AcaoDoSei = AcaoDoSei::GrupoAcompanhamentoListar;
const CADASTRAR: AcaoDoSei = AcaoDoSei::GrupoAcompanhamentoCadastrar;
const ID: &str = "id_grupo_acompanhamento";
const UNIDADE: &str = "infra_unidade_atual";
const SALVAR: &str = "sbmCadastrarGrupoAcompanhamento";
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: CADASTRAR,
    formulario: "frmGrupoAcompanhamentoCadastro",
    envio: EnvioDoFormulario::BotaoDeEnvio(SALVAR),
    campos_ocultos_exigidos: &["hdnInfraTipoPagina", "hdnIdGrupoAcompanhamento"],
    campos_ocultos_reescritos: &[],
    campos_usuario: &["txtNome"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::AlteraCadastroDeGruposDeAcompanhamentoDaUnidade,
};

#[derive(Debug, Args)]
pub(crate) struct GrupoAcompanhamento {
    #[command(subcommand)]
    acao: Acao,
}

#[derive(Debug, Subcommand)]
enum Acao {
    /// Apresenta a prévia ou cria o grupo após confirmação
    Criar {
        #[arg(long)]
        nome: String,
        #[arg(long)]
        confirmar: bool,
    },
}

#[derive(Serialize)]
struct Resultado<'a> {
    unidade: String,
    nome: &'a str,
    confirmado: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<String>,
}

fn consulta(url: &str) -> anyhow::Result<ConsultaDoControlador<'_>> {
    let (_, query) = url.split_once('?').context("URL sem parâmetros")?;
    Ok(ConsultaDoControlador::ler(query)?)
}

fn decimal(valor: &str) -> bool {
    !valor.is_empty() && valor.bytes().all(|b| b.is_ascii_digit())
}

fn escopo(url: &str) -> anyhow::Result<(&str, &str)> {
    let consulta = consulta(url)?;
    let sistema = consulta.unico("infra_sistema")?;
    let unidade = consulta.unico(UNIDADE)?;
    ensure!(
        consulta.sem_chaves_repetidas() && decimal(sistema) && decimal(unidade),
        "Escopo de unidade do grupo inesperado"
    );
    Ok((sistema, unidade))
}

fn completo(catalogo: &Catalogo) -> anyhow::Result<()> {
    ensure!(
        catalogo.lista.itens.len() == catalogo.lista.total_declarado
            && !crate::paginacao_controle::controles_de_paginacao(&catalogo.html),
        "A criação exige um catálogo completo em uma página"
    );
    Ok(())
}

fn url_novo(catalogo: &Catalogo) -> anyhow::Result<String> {
    let url = crate::unidade_lupa::destino_do_botao(
        &catalogo.html,
        &catalogo.url,
        &catalogo.instalacao.url_base(),
        "btnNovo",
        CADASTRAR,
    )?;
    let alvo = consulta(&url)?;
    ensure!(
        escopo(&url)? == escopo(&catalogo.url)?
            && alvo.unico("acao_origem")? == LISTAR.como_na_url()
            && alvo.unico("acao_retorno")? == LISTAR.como_na_url(),
        "O cadastro publicado não pertence ao catálogo da unidade"
    );
    Ok(url)
}

fn preparar(
    catalogo: &Catalogo,
    tela: &TelaServida<'_>,
    nome: &str,
) -> anyhow::Result<SubmissaoDerivada> {
    conferir_unidade(tela.html, &catalogo.lista.unidade)?;
    let dom = arvore(tela.html);
    let form = crate::formulario_web::localizar_formulario(&dom, OPERACAO.formulario)?;
    ensure!(
        form.atributo("onsubmit") == Some("return OnSubmitForm();"),
        "Formulário de cadastro inesperado"
    );
    let action = form
        .atributo("action")
        .context("Destinação do cadastro ausente")?;
    let contexto = escopo(&catalogo.url)?;
    conferir_endereco_relativo_por(&catalogo.instalacao, action, CADASTRAR, UNIDADE, contexto.1)?;
    ensure!(
        escopo(action)? == contexto
            && consulta(action)?.unico("acao_origem")? == CADASTRAR.como_na_url(),
        "Ação do cadastro fora do contexto publicado"
    );
    let mut identidade = form.com_id("hdnIdGrupoAcompanhamento");
    ensure!(
        identidade.next().is_some_and(|no| no.nome() == "input"
            && no.atributo("name") == Some("hdnIdGrupoAcompanhamento")
            && no.atributo("type") == Some("hidden")
            && no.atributo("value") == Some(""))
            && identidade.next().is_none(),
        "O formulário não confirma um cadastro novo"
    );
    let mut campo = form.com_id("txtNome");
    let limite = campo
        .next()
        .filter(|no| no.nome() == "input" && no.atributo("type") == Some("text"))
        .and_then(|no| no.atributo("maxlength"))
        .and_then(|v| v.parse::<usize>().ok())
        .context("Limite do nome do grupo ausente")?;
    ensure!(
        campo.next().is_none() && !nome.is_empty() && nome.encode_utf16().count() <= limite,
        "Nome vazio, ambíguo ou acima do limite publicado"
    );
    Ok(derivar_submissao(
        &OPERACAO,
        &catalogo.instalacao,
        tela,
        Some(&catalogo.lista.unidade),
        &[("txtNome", nome)],
    )?)
}

fn id_do_redirecionamento(catalogo: &Catalogo, location: &str) -> anyhow::Result<String> {
    let (href, ancora) = location
        .split_once('#')
        .context("Redirecionamento sem identificação")?;
    let contexto = escopo(&catalogo.url)?;
    conferir_endereco_relativo_por(&catalogo.instalacao, href, LISTAR, UNIDADE, contexto.1)?;
    let parametros = consulta(href)?;
    let id = parametros.unico(ID)?;
    ensure!(
        escopo(href)? == contexto
            && parametros.unico("acao_origem")? == CADASTRAR.como_na_url()
            && decimal(id)
            && ancora.strip_prefix("ID-") == Some(id)
            && catalogo.lista.itens.iter().all(|grupo| grupo.id != id),
        "Redirecionamento sem ID novo confirmado para a unidade"
    );
    Ok(id.to_owned())
}

fn cadastrar_via<'a, V: EnvioDoControle>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade: Option<&str>,
    nome: &'a str,
    confirmar: bool,
    envio: &mut V,
) -> anyhow::Result<Resultado<'a>> {
    let catalogo = abrir_catalogo(url_controle, origem, cookie, unidade, |url, c| {
        envio.get(url, c)
    })?;
    completo(&catalogo)?;
    let nome_comparavel = nome.to_lowercase();
    ensure!(
        catalogo
            .lista
            .itens
            .iter()
            .all(|grupo| grupo.nome.to_lowercase() != nome_comparavel),
        "A unidade já tem um grupo com esse nome"
    );
    let url = url_novo(&catalogo)?;
    let cookie_valor = cookie.valor()?;
    let resposta = envio.get(&url, cookie_valor)?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&resposta.mime)
        .context("Codificação do formulário de cadastro desconhecida")?;
    let html = crate::transporte::decodificar_resposta(resposta)?;
    let submissao = preparar(
        &catalogo,
        &TelaServida {
            url: &url,
            html: &html,
            codificacao,
        },
        nome,
    )?;
    let mut resultado = Resultado {
        unidade: catalogo.lista.unidade.clone(),
        nome,
        confirmado: false,
        id: None,
    };
    if !confirmar {
        return Ok(resultado);
    }

    let concluir = || -> anyhow::Result<String> {
        let redirecionamento = enviar_submissao_via(submissao, cookie, |s, c| envio.post(s, c))?;
        let RespostaDoEnvio::Redirecionamento(redirecionamento) = redirecionamento else {
            anyhow::bail!("O cadastro não retornou o redirecionamento esperado");
        };
        let id = id_do_redirecionamento(
            &catalogo,
            redirecionamento.localizacao().context("Location ausente")?,
        )?;
        let antes = escopo(&catalogo.url)?;
        let relido = catalogo_da_lista(
            catalogo.instalacao,
            catalogo.url_lista,
            catalogo.lista.unidade,
            cookie_valor,
            |url, c| envio.get(url, c),
        )?;
        completo(&relido)?;
        ensure!(
            escopo(&relido.url)? == antes
                && relido
                    .lista
                    .itens
                    .iter()
                    .any(|grupo| grupo.id == id && grupo.nome == nome),
            "Grupo novo ausente do catálogo relido"
        );
        Ok(id)
    };
    resultado.id =
        Some(concluir().context(
            "Cadastro sem confirmação por releitura. Confira o catálogo antes de repetir",
        )?);
    resultado.confirmado = true;
    Ok(resultado)
}

pub(crate) fn criar(cli: &crate::Cli, args: &GrupoAcompanhamento) -> anyhow::Result<()> {
    let Acao::Criar { nome, confirmar } = &args.acao;
    let nome = nome.split_whitespace().collect::<Vec<_>>().join(" ");
    ensure!(
        !nome.is_empty() && !nome.contains(char::is_control),
        "Informe um nome de grupo válido"
    );
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    if *confirmar {
        crate::origem_de_treinamento::exigir_origem(sessao.origem())?;
    }
    let saida = cadastrar_via(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        cli.unidade.as_deref(),
        &nome,
        *confirmar,
        &mut EnvioHttps,
    )?;
    if cli.json {
        println!("{}", serde_json::to_string(&saida)?);
    } else if let Some(id) = saida.id {
        println!("Grupo {id} criado em {}: {}", saida.unidade, saida.nome);
    } else {
        println!("Prévia do cadastro em {}: {}", saida.unidade, saida.nome);
    }
    Ok(())
}

#[cfg(test)]
#[path = "criacao_acervo.rs"]
mod acervo;
