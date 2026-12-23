//! Prévia e cadastro de um texto padrão pela oferta da unidade ativa.
use super::*;
use crate::catalogo_criacao::{Linha, candidato, observacao};
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, FalhaNaTentativa,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    derivar_submissao, tentar_submissao_via,
};
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use std::path::PathBuf;

const ALTERAR: AcaoDoSei = AcaoDoSei::TextoPadraoInternoAlterar;
const CADASTRAR: AcaoDoSei = AcaoDoSei::TextoPadraoInternoCadastrar;
const ID_TEXTO: &str = "id_texto_padrao_interno";
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: CADASTRAR,
    formulario: "frmTextoPadraoInternoCadastro",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmCadastrarTextoPadraoInterno"),
    campos_ocultos_exigidos: &["hdnInfraTipoPagina", "hdnIdTextoPadraoInterno"],
    campos_ocultos_reescritos: &[],
    campos_usuario: &["txtNome", "txtDescricao", "txaConteudo"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::AlteraCadastroDeTextosPadraoDaUnidade,
};

const ALTERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ALTERAR,
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmAlterarTextoPadraoInterno"),
    ..OPERACAO
};

#[derive(Debug, clap::Args)]
pub(crate) struct CriarArgs {
    #[arg(long)]
    nome: String,
    #[arg(long, default_value = "")]
    descricao: String,
    /// Arquivo UTF-8 com o fragmento HTML do texto padrão
    #[arg(long, value_name = "ARQUIVO")]
    conteudo_arquivo: PathBuf,
    /// Efetiva o cadastro. Em caso de falha, confira o catálogo antes de repetir
    #[arg(long)]
    confirmar: bool,
}

pub(super) struct Pedido<'a> {
    pub(super) alvo: Option<&'a str>,
    pub(super) nome: &'a str,
    pub(super) descricao: &'a str,
    pub(super) conteudo_html: &'a str,
    pub(super) confirmar: bool,
}

#[derive(Serialize)]
pub(super) struct Resultado<'a> {
    pub(super) unidade: String,
    pub(super) nome: &'a str,
    pub(super) descricao: &'a str,
    pub(super) conteudo_bytes: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) alvo: Option<&'a str>,
}

fn url_do_novo(catalogo: &Catalogo) -> anyhow::Result<String> {
    let url = crate::unidade_lupa::destino_do_botao(
        &catalogo.html,
        &catalogo.url,
        &catalogo.instalacao.url_base(),
        "btnNovo",
        CADASTRAR,
    )?;
    let (_, query) = url
        .split_once('?')
        .context("Oferta de cadastro sem parâmetros")?;
    ensure!(
        ConsultaDoControlador::ler(query)?.unico(CHAVE_UNIDADE)? == catalogo.unidade_id,
        "Oferta de cadastro de outra unidade"
    );
    Ok(url)
}

fn url_da_alteracao(catalogo: &Catalogo, item: &TextoPadrao) -> anyhow::Result<String> {
    let [href] = item.alteracoes.as_slice() else {
        anyhow::bail!("A linha precisa oferecer um único link de alteração");
    };
    let url =
        conferir_endereco_relativo_por(&catalogo.instalacao, href, ALTERAR, ID_TEXTO, &item.id)?;
    let (_, query) = href
        .split_once('?')
        .context("Link de alteração sem parâmetros")?;
    let query = ConsultaDoControlador::ler(query)?;
    ensure!(
        query.unico(CHAVE_UNIDADE)? == catalogo.unidade_id
            && query.unico("acao_origem")? == ACAO.como_na_url()
            && query.unico("acao_retorno")? == ACAO.como_na_url(),
        "Link de alteração fora do catálogo da unidade ativa"
    );
    Ok(url)
}

fn preparar(
    catalogo: &Catalogo,
    tela: &TelaServida<'_>,
    pedido: &Pedido<'_>,
    item: Option<&TextoPadrao>,
) -> anyhow::Result<SubmissaoDerivada> {
    let operacao = if item.is_some() {
        &ALTERACAO
    } else {
        &OPERACAO
    };
    let dom = arvore(tela.html);
    let form = localizar_formulario(&dom, operacao.formulario)?;
    ensure!(
        form.atributo("onsubmit") == Some("return OnSubmitForm();"),
        "Envio do cadastro fora da forma observada"
    );
    conferir_endereco_relativo_por(
        &catalogo.instalacao,
        form.atributo("action")
            .context("Ação de cadastro ausente")?,
        operacao.acao,
        CHAVE_UNIDADE,
        &catalogo.unidade_id,
    )?;
    if let Some(item) = item {
        detalhe::ler_campos(form, item)?;
    } else {
        let mut identidade = form.com_id("hdnIdTextoPadraoInterno");
        ensure!(
            identidade.next().is_some_and(
                |i| i.atributo("type") == Some("hidden") && i.atributo("value") == Some("")
            ) && identidade.next().is_none(),
            "O formulário não confirma um cadastro novo"
        );
    }
    for (campo, valor) in [("txtNome", pedido.nome), ("txtDescricao", pedido.descricao)] {
        let mut candidatos = form.com_id(campo);
        let limite = candidatos
            .next()
            .and_then(|n| n.atributo("maxlength"))
            .and_then(|n| n.parse::<usize>().ok())
            .context("Limite de campo ausente no cadastro")?;
        ensure!(
            candidatos.next().is_none() && valor.encode_utf16().count() <= limite,
            "Campo acima do limite publicado ou ambíguo"
        );
    }
    let corpo_navegador = pedido.conteudo_html.replace('\n', "\r\n");
    Ok(derivar_submissao(
        operacao,
        &catalogo.instalacao,
        tela,
        Some(&catalogo.lista.unidade),
        &[
            ("txtNome", pedido.nome),
            ("txtDescricao", pedido.descricao),
            ("txaConteudo", &corpo_navegador),
        ],
    )?)
}

fn id_redirecionado(
    catalogo: &Catalogo,
    location: &str,
    alvo: Option<&str>,
) -> anyhow::Result<String> {
    let (location, ancora) = location
        .split_once('#')
        .context("Redirecionamento sem âncora de identificação")?;
    conferir_endereco_relativo_por(
        &catalogo.instalacao,
        location,
        ACAO,
        CHAVE_UNIDADE,
        &catalogo.unidade_id,
    )?;
    let (_, query) = location
        .split_once('?')
        .context("Redirecionamento sem parâmetros")?;
    let query = ConsultaDoControlador::ler(query)?;
    let operacao = if alvo.is_some() { ALTERAR } else { CADASTRAR };
    ensure!(
        query.unico("acao_origem")? == operacao.como_na_url(),
        "Redirecionamento fora da operação"
    );
    let id = ancora
        .strip_prefix("ID-")
        .filter(|id| decimal(id))
        .context("Âncora sem ID válido")?;
    if let Some(alvo) = alvo {
        ensure!(
            id == alvo && query.valores(ID_TEXTO).next().is_none(),
            "Redirecionamento de alteração com identidade divergente"
        );
    } else {
        ensure!(
            query.unico(ID_TEXTO)? == id && catalogo.lista.itens.iter().all(|item| item.id != id),
            "ID ausente ou já presente antes do cadastro"
        );
    }
    Ok(id.to_owned())
}

fn conferir_releitura<V: EnvioDoControle>(
    mut catalogo: Catalogo,
    id: Option<&str>,
    cookie_sessao: &CookieDaSessao,
    cookie: &str,
    pedido: &Pedido<'_>,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> anyhow::Result<Option<String>> {
    let (html, mime) = transporte::envio_post::decodificar_tela_get(
        &catalogo.instalacao,
        &catalogo.url,
        envio.get(&catalogo.url, cookie)?,
    )?;
    let depois = super::completar_da_tela(
        TelaDoControle {
            instalacao: catalogo.instalacao.clone(),
            url: catalogo.url.clone(),
            html,
            mime,
        },
        catalogo.unidade_id.clone(),
        catalogo.lista.unidade.clone(),
        cookie_sessao,
        colheita,
        envio,
    )?;
    let id = if let Some(id) = id {
        id
    } else {
        let Some(id) = candidato(
            catalogo
                .lista
                .itens
                .iter()
                .map(|i| Linha::nova(&i.id, &i.nome, &i.descricao)),
            depois
                .lista
                .itens
                .iter()
                .map(|i| Linha::nova(&i.id, &i.nome, &i.descricao)),
            pedido.nome,
            pedido.descricao,
        )?
        else {
            return Ok(None);
        };
        id
    };
    let id = id.to_owned();
    catalogo.lista = depois.lista;
    let item = catalogo
        .lista
        .itens
        .iter()
        .find(|item| item.id == id)
        .context("ID ausente do catálogo relido")?;
    ensure!(
        item.nome == pedido.nome && item.descricao == pedido.descricao,
        "Nome ou descrição relidos divergem do cadastro"
    );
    let url = detalhe::link_do_texto(&catalogo, item)?;
    let html = transporte::decodificar_resposta(envio.get(&url, cookie)?)?;
    ensure!(
        detalhe::conteudo(&html, &catalogo, item)?
            .replace("\r\n", "\n")
            .replace('\r', "\n")
            .trim()
            == pedido.conteudo_html.trim(),
        "Conteúdo relido diverge do cadastro"
    );
    colheita.guardar_menu_contextual(AcaoDoSei::TextoPadraoInternoConsultar, &url, &id);
    Ok(Some(id))
}

pub(super) fn cadastrar_via<'a, V: EnvioDoControle>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade: Option<&str>,
    pedido: &Pedido<'a>,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> anyhow::Result<Resultado<'a>> {
    let catalogo =
        super::catalogo_completo_via(url_controle, origem, cookie, unidade, colheita, envio)?;
    let cookie_valor = cookie.valor()?;
    let item = pedido
        .alvo
        .map(|id| {
            catalogo
                .lista
                .itens
                .iter()
                .find(|item| item.id == id)
                .context("ID ausente do catálogo da unidade ativa")
        })
        .transpose()?;
    let url = match item {
        Some(item) => url_da_alteracao(&catalogo, item)?,
        None => url_do_novo(&catalogo)?,
    };
    let resposta = envio.get(&url, cookie_valor)?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&resposta.mime)
        .context("Charset do formulário de cadastro inválido")?;
    let html = transporte::decodificar_resposta(resposta)?;
    let tela = TelaServida {
        url: &url,
        html: &html,
        codificacao,
    };
    let submissao = preparar(&catalogo, &tela, pedido, item)?;
    let mut resultado = Resultado {
        unidade: catalogo.lista.unidade.clone(),
        nome: pedido.nome,
        descricao: pedido.descricao,
        conteudo_bytes: pedido.conteudo_html.len(),
        id: None,
        alvo: pedido.alvo,
    };
    if !pedido.confirmar {
        return Ok(resultado);
    }
    let aviso = "Cadastro sem confirmação por releitura. Confira o catálogo antes de repetir";
    let resposta = match tentar_submissao_via(submissao, cookie, |s, c| envio.post(s, c)) {
        Ok(resposta) => Ok(resposta),
        Err(FalhaNaTentativa::AntesDoTransporte(erro)) => return Err(erro).context(aviso),
        Err(FalhaNaTentativa::RecusaExplicitaDoSei(mensagem)) => Err(
            crate::formulario_web::ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(mensagem)
                .into(),
        ),
        Err(FalhaNaTentativa::AposChamarTransporte(erro)) => Err(erro.into()),
    };
    let aceite = resposta.and_then(|resposta| {
        let RespostaDoEnvio::Redirecionamento(resposta) = resposta else {
            anyhow::bail!("O cadastro não retornou o redirecionamento esperado");
        };
        id_redirecionado(
            &catalogo,
            resposta
                .localizacao()
                .context("Resposta de cadastro sem Location")?,
            pedido.alvo,
        )
    });
    resultado.id = match aceite {
        Ok(id) => conferir_releitura(
            catalogo,
            Some(&id),
            cookie,
            cookie_valor,
            pedido,
            colheita,
            envio,
        )
        .context(aviso)?,
        Err(causa) => {
            let releitura = conferir_releitura(
                catalogo,
                pedido.alvo,
                cookie,
                cookie_valor,
                pedido,
                &Colheita::nenhuma(),
                envio,
            );
            let lido = observacao(releitura, pedido.alvo);
            return Err(causa.context(format!("{aviso}. Releitura: {lido}")));
        }
    };
    Ok(resultado)
}

pub(crate) fn executar(unidade: Option<&str>, json: bool, args: &CriarArgs) -> anyhow::Result<()> {
    executar_operacao(unidade, json, args, None)
}

fn executar_operacao(
    unidade: Option<&str>,
    json: bool,
    args: &CriarArgs,
    alvo: Option<&str>,
) -> anyhow::Result<()> {
    let nome = args.nome.trim();
    let descricao = args.descricao.trim();
    ensure!(
        !nome.is_empty()
            && !args.nome.chars().any(char::is_control)
            && !args.descricao.chars().any(char::is_control),
        "Nome obrigatório e descrição em uma linha"
    );
    let arquivo = std::fs::File::open(&args.conteudo_arquivo)?;
    let conteudo = String::from_utf8(transporte::ler_limitado(arquivo, crate::MAX_HTML_BYTES)?)?
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    ensure!(
        !conteudo.trim().is_empty() && !conteudo.contains('\0'),
        "Informe conteúdo HTML válido em UTF-8"
    );
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    if args.confirmar {
        let escrita = if alvo.is_some() {
            crate::origem_de_treinamento::Escrita::TextoPadraoAlterar
        } else {
            crate::origem_de_treinamento::Escrita::TextoPadraoCriar
        };
        crate::origem_de_treinamento::exigir(escrita, sessao.origem())?;
    }
    let pedido = Pedido {
        alvo,
        nome,
        descricao,
        conteudo_html: &conteudo,
        confirmar: args.confirmar,
    };
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let resultado = cadastrar_via(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        unidade,
        &pedido,
        &colheita,
        &mut EnvioHttps,
    )?;
    if json {
        println!("{}", serde_json::to_string(&resultado)?);
    } else if let Some(id) = resultado.id {
        let verbo = if alvo.is_some() { "alterado" } else { "criado" };
        println!(
            "Texto padrão {id} {verbo} na unidade {}.",
            resultado.unidade
        );
    } else if let Some(id) = alvo {
        println!(
            "Prévia de alteração do texto padrão {id} na unidade {}. Nome: {}. Conteúdo: {} bytes.",
            resultado.unidade, resultado.nome, resultado.conteudo_bytes
        );
    } else {
        println!(
            "Prévia de cadastro na unidade {}. Nome: {}. Conteúdo: {} bytes.",
            resultado.unidade, resultado.nome, resultado.conteudo_bytes
        );
    }
    Ok(())
}

#[cfg(test)]
mod acervo;
