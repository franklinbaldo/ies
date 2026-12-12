//! Edição do catálogo de grupos com prévia, um único POST e releitura.
use super::{Catalogo, Grupo, abrir_catalogo, conferir_unidade, reler_catalogo};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, FalhaNaTentativa,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    derivar_submissao, tentar_submissao_via,
};
use crate::tela_html::arvore;
use crate::transporte::sessao::{CookieDaSessao, ReferenciasDaSessao};
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use anyhow::{Context, ensure};
use clap::{Args, Subcommand};
use serde::Serialize;

pub(super) const LISTAR: AcaoDoSei = AcaoDoSei::GrupoAcompanhamentoListar;
const CADASTRAR: AcaoDoSei = AcaoDoSei::GrupoAcompanhamentoCadastrar;
const ALTERAR: AcaoDoSei = AcaoDoSei::GrupoAcompanhamentoAlterar;
const ID: &str = "id_grupo_acompanhamento";
pub(super) const UNIDADE: &str = "infra_unidade_atual";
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

const ALTERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ALTERAR,
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmAlterarGrupoAcompanhamento"),
    ..OPERACAO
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
    /// Apresenta a prévia ou exclui um grupo após confirmação
    Excluir {
        /// ID publicado ou nome completo do grupo
        grupo: String,
        #[arg(long)]
        confirmar: bool,
    },
    /// Apresenta a prévia ou renomeia um grupo após confirmação
    Alterar {
        /// ID publicado ou nome completo do grupo
        grupo: String,
        #[arg(long)]
        nome: String,
        #[arg(long)]
        confirmar: bool,
    },
}

struct Pedido<'a> {
    grupo: Option<&'a str>,
    nome: &'a str,
    confirmar: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Desfecho {
    Previa,
    JaComMesmoNome,
    Confirmado,
}

#[derive(Serialize)]
struct Resultado<'a> {
    unidade: String,
    nome: &'a str,
    confirmado: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    nome_anterior: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    #[serde(skip)]
    desfecho: Desfecho,
}

pub(super) fn consulta(url: &str) -> anyhow::Result<ConsultaDoControlador<'_>> {
    let (_, query) = url.split_once('?').context("URL sem parâmetros")?;
    Ok(ConsultaDoControlador::ler(query)?)
}

fn decimal(valor: &str) -> bool {
    !valor.is_empty() && valor.bytes().all(|b| b.is_ascii_digit())
}

pub(super) fn escopo(url: &str) -> anyhow::Result<(&str, &str)> {
    let consulta = consulta(url)?;
    let sistema = consulta.unico("infra_sistema")?;
    let unidade = consulta.unico(UNIDADE)?;
    ensure!(
        consulta.sem_chaves_repetidas() && decimal(sistema) && decimal(unidade),
        "Escopo de unidade do grupo inesperado"
    );
    Ok((sistema, unidade))
}

pub(super) fn completo(catalogo: &Catalogo) -> anyhow::Result<()> {
    ensure!(
        catalogo.lista.itens.len() == catalogo.lista.total_declarado
            && !crate::paginacao_controle::controles_de_paginacao(&catalogo.html),
        "A operação exige um catálogo completo em uma página"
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

pub(super) fn escolher<'a>(catalogo: &'a Catalogo, alvo: &str) -> anyhow::Result<&'a Grupo> {
    let alvo = alvo.trim();
    if let Some(grupo) = catalogo.lista.itens.iter().find(|g| g.id == alvo) {
        return Ok(grupo);
    }
    let alvo = alvo
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    let mut grupos = catalogo
        .lista
        .itens
        .iter()
        .filter(|g| g.nome.to_lowercase() == alvo);
    let grupo = grupos
        .next()
        .context("Grupo de acompanhamento não encontrado")?;
    ensure!(
        grupos.next().is_none(),
        "Nome de grupo de acompanhamento ambíguo; use o ID"
    );
    Ok(grupo)
}

fn url_alterar(catalogo: &Catalogo, grupo: &Grupo) -> anyhow::Result<String> {
    let [href] = grupo.alteracoes.as_slice() else {
        anyhow::bail!("A linha precisa oferecer um único link de alteração");
    };
    let alvo = consulta(href)?;
    ensure!(
        escopo(href)? == escopo(&catalogo.url)?
            && alvo.unico("acao_origem")? == LISTAR.como_na_url()
            && alvo.unico("acao_retorno")? == LISTAR.como_na_url(),
        "Alteração publicada fora do catálogo da unidade"
    );
    Ok(conferir_endereco_relativo_por(
        &catalogo.instalacao,
        href,
        ALTERAR,
        ID,
        &grupo.id,
    )?)
}

fn preparar(
    catalogo: &Catalogo,
    tela: &TelaServida<'_>,
    nome: &str,
    grupo: Option<&Grupo>,
) -> anyhow::Result<SubmissaoDerivada> {
    let operacao = if grupo.is_some() {
        &ALTERACAO
    } else {
        &OPERACAO
    };
    let id_esperado = grupo.map_or("", |g| g.id.as_str());
    conferir_unidade(tela.html, &catalogo.lista.unidade)?;
    let dom = arvore(tela.html);
    let form = crate::formulario_web::localizar_formulario(&dom, operacao.formulario)?;
    ensure!(
        form.atributo("onsubmit") == Some("return OnSubmitForm();"),
        "Formulário de cadastro inesperado"
    );
    let action = form
        .atributo("action")
        .context("Destinação do cadastro ausente")?;
    let contexto = escopo(&catalogo.url)?;
    conferir_endereco_relativo_por(
        &catalogo.instalacao,
        action,
        operacao.acao,
        UNIDADE,
        contexto.1,
    )?;
    ensure!(
        escopo(action)? == contexto
            && consulta(action)?.unico("acao_origem")? == operacao.acao.como_na_url(),
        "Ação do cadastro fora do contexto publicado"
    );
    let mut identidade = form.com_id("hdnIdGrupoAcompanhamento");
    ensure!(
        identidade.next().is_some_and(|no| no.nome() == "input"
            && no.atributo("name") == Some("hdnIdGrupoAcompanhamento")
            && no.atributo("type") == Some("hidden")
            && no.atributo("value") == Some(id_esperado))
            && identidade.next().is_none(),
        "A identidade publicada no formulário não corresponde ao grupo escolhido"
    );
    let mut campo = form.com_id("txtNome");
    let publicado = campo
        .next()
        .filter(|no| no.nome() == "input" && no.atributo("type") == Some("text"))
        .context("Nome do grupo ausente no formulário")?;
    if let Some(grupo) = grupo {
        let anterior = publicado
            .atributo("value")
            .context("Nome anterior não publicado")?;
        ensure!(
            anterior.split_whitespace().collect::<Vec<_>>().join(" ") == grupo.nome,
            "Nome anterior diverge do catálogo relido"
        );
    }
    let limite = publicado
        .atributo("maxlength")
        .and_then(|v| v.parse::<usize>().ok())
        .context("Limite do nome do grupo ausente")?;
    ensure!(
        campo.next().is_none() && !nome.is_empty() && nome.encode_utf16().count() <= limite,
        "Nome vazio, ambíguo ou acima do limite publicado"
    );
    Ok(derivar_submissao(
        operacao,
        &catalogo.instalacao,
        tela,
        Some(&catalogo.lista.unidade),
        &[("txtNome", nome)],
    )?)
}

fn id_do_redirecionamento(
    catalogo: &Catalogo,
    location: &str,
    grupo: Option<&Grupo>,
) -> anyhow::Result<String> {
    let (href, ancora) = location
        .split_once('#')
        .context("Redirecionamento sem identificação")?;
    let contexto = escopo(&catalogo.url)?;
    conferir_endereco_relativo_por(&catalogo.instalacao, href, LISTAR, UNIDADE, contexto.1)?;
    let parametros = consulta(href)?;
    let id = parametros.unico(ID)?;
    let esperado = if let Some(grupo) = grupo {
        id == grupo.id
    } else {
        catalogo.lista.itens.iter().all(|grupo| grupo.id != id)
    };
    let acao = if grupo.is_some() { ALTERAR } else { CADASTRAR };
    ensure!(
        escopo(href)? == contexto
            && parametros.unico("acao_origem")? == acao.como_na_url()
            && decimal(id)
            && ancora.strip_prefix("ID-") == Some(id)
            && esperado,
        "Redirecionamento de grupo com identidade divergente"
    );
    Ok(id.to_owned())
}

fn candidato<'a>(
    antes: &Catalogo,
    depois: &'a Catalogo,
    nome: &str,
) -> anyhow::Result<Option<&'a str>> {
    ensure!(
        antes.lista.itens.iter().all(|grupo| depois
            .lista
            .itens
            .iter()
            .any(|atual| grupo.id == atual.id && grupo.nome == atual.nome)),
        "O catálogo relido não preservou os grupos anteriores"
    );
    match depois
        .lista
        .itens
        .len()
        .checked_sub(antes.lista.itens.len())
    {
        Some(0) => Ok(None),
        Some(1) => {
            let mut novos = depois
                .lista
                .itens
                .iter()
                .filter(|atual| !antes.lista.itens.iter().any(|grupo| grupo.id == atual.id));
            match novos.next() {
                Some(grupo) if grupo.nome == nome && novos.next().is_none() => Ok(Some(&grupo.id)),
                _ => anyhow::bail!("O catálogo relido não contém um candidato inequívoco"),
            }
        }
        _ => anyhow::bail!("O catálogo relido não contém um candidato inequívoco"),
    }
}

fn editar_via<'a, V: EnvioDoControle>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade: Option<&str>,
    pedido: Pedido<'a>,
    colheita: &crate::colheita_do_controle::Colheita<'_>,
    envio: &mut V,
) -> anyhow::Result<Resultado<'a>> {
    let catalogo = abrir_catalogo(url_controle, origem, cookie, unidade, colheita, |url, c| {
        envio.get(url, c)
    })?;
    completo(&catalogo)?;
    let Pedido {
        grupo,
        nome,
        confirmar,
    } = pedido;
    let grupo = grupo.map(|alvo| escolher(&catalogo, alvo)).transpose()?;
    let mut resultado = Resultado {
        unidade: catalogo.lista.unidade.clone(),
        nome,
        confirmado: false,
        nome_anterior: grupo.map(|g| g.nome.clone()),
        id: None,
        desfecho: Desfecho::Previa,
    };
    if grupo.is_some_and(|g| g.nome == nome) {
        resultado.desfecho = Desfecho::JaComMesmoNome;
        return Ok(resultado);
    }
    let nome_comparavel = nome.to_lowercase();
    ensure!(
        catalogo
            .lista
            .itens
            .iter()
            .all(|g| grupo.is_some_and(|alvo| alvo.id == g.id)
                || g.nome.to_lowercase() != nome_comparavel),
        "A unidade já tem um grupo com esse nome"
    );
    let url = match grupo {
        Some(grupo) => url_alterar(&catalogo, grupo)?,
        None => url_novo(&catalogo)?,
    };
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
        grupo,
    )?;
    if !confirmar {
        return Ok(resultado);
    }

    let contexto = if grupo.is_some() {
        "Alteração sem confirmação por releitura. Confira o catálogo antes de repetir"
    } else {
        "Cadastro sem confirmação por releitura. Confira o catálogo antes de repetir"
    };
    let resposta = match tentar_submissao_via(submissao, cookie, |s, c| envio.post(s, c)) {
        Ok(resposta) => Ok(resposta),
        Err(FalhaNaTentativa::AntesDoTransporte(erro)) => return Err(erro).context(contexto),
        Err(FalhaNaTentativa::RecusaExplicitaDoSei(mensagem)) => Err(
            crate::formulario_web::ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(mensagem)
                .into(),
        ),
        Err(FalhaNaTentativa::AposChamarTransporte(erro)) => Err(erro.into()),
    };
    let aceite = resposta.and_then(|resposta| {
        let RespostaDoEnvio::Redirecionamento(redirecionamento) = resposta else {
            anyhow::bail!("O cadastro não retornou o redirecionamento esperado");
        };
        id_do_redirecionamento(
            &catalogo,
            redirecionamento.localizacao().context("Location ausente")?,
            grupo,
        )
    });
    let releitura = (|| -> anyhow::Result<Catalogo> {
        let antes = escopo(&catalogo.url)?;
        let relido = reler_catalogo(
            &catalogo,
            url_controle,
            origem,
            cookie,
            colheita,
            |url, c| envio.get(url, c),
        )?;
        completo(&relido)?;
        ensure!(
            escopo(&relido.url)? == antes,
            "O catálogo relido mudou de escopo"
        );
        Ok(relido)
    })();
    let conferir = |relido: Catalogo, id: &str| -> anyhow::Result<()> {
        ensure!(
            relido
                .lista
                .itens
                .iter()
                .any(|grupo| grupo.id == id && grupo.nome == nome),
            "Grupo novo ausente do catálogo relido"
        );
        Ok(())
    };
    let id = match aceite {
        Ok(id) => id,
        Err(causa) => {
            let observacao = if let Some(alvo) = grupo {
                crate::catalogo_releitura::verificacao(
                    &releitura.and_then(|relido| conferir(relido, &alvo.id)),
                )
            } else {
                match releitura
                    .and_then(|relido| Ok(candidato(&catalogo, &relido, nome)?.map(str::to_owned)))
                {
                    Ok(Some(id)) => format!("candidato {id}"),
                    Ok(None) => "catálogo sem novo grupo".to_owned(),
                    Err(erro) => format!("inconclusiva ({erro:#})"),
                }
            };
            return Err(causa.context(format!("{contexto}. Releitura: {observacao}")));
        }
    };
    releitura
        .and_then(|relido| conferir(relido, &id))
        .context(contexto)?;
    resultado.id = Some(id);
    resultado.confirmado = true;
    resultado.desfecho = Desfecho::Confirmado;
    Ok(resultado)
}

pub(crate) fn criar(cli: &crate::Cli, args: &GrupoAcompanhamento) -> anyhow::Result<()> {
    let (grupo, nome, confirmar) = match &args.acao {
        Acao::Excluir { grupo, confirmar } => {
            return super::exclusao::executar(cli, grupo, *confirmar);
        }
        Acao::Criar { nome, confirmar } => (None, nome, confirmar),
        Acao::Alterar {
            grupo,
            nome,
            confirmar,
        } => (Some(grupo.as_str()), nome, confirmar),
    };
    let nome = nome.split_whitespace().collect::<Vec<_>>().join(" ");
    ensure!(
        !nome.is_empty() && !nome.contains(char::is_control),
        "Informe um nome de grupo válido"
    );
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    if *confirmar {
        let escrita = if grupo.is_some() {
            crate::origem_de_treinamento::Escrita::GrupoAcompanhamentoAlterar
        } else {
            crate::origem_de_treinamento::Escrita::GrupoAcompanhamentoCriar
        };
        crate::origem_de_treinamento::exigir(escrita, sessao.origem())?;
    }
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let colheita = crate::colheita_do_controle::Colheita::das_referencias(&indice, &sessao);
    let saida = editar_via(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        cli.unidade.as_deref(),
        Pedido {
            grupo,
            nome: &nome,
            confirmar: *confirmar,
        },
        &colheita,
        &mut EnvioHttps,
    )?;
    if cli.json {
        println!("{}", serde_json::to_string(&saida)?);
    } else {
        println!("{}", mensagem_humana(&saida, grupo.is_some()));
    }
    Ok(())
}

fn mensagem_humana(saida: &Resultado<'_>, eh_alteracao: bool) -> String {
    match saida.desfecho {
        Desfecho::Confirmado => {
            let acao = if eh_alteracao { "alterado" } else { "criado" };
            let id = saida.id.as_deref().unwrap_or_default();
            format!("Grupo {id} {acao} em {}: {}", saida.unidade, saida.nome)
        }
        Desfecho::JaComMesmoNome => {
            format!(
                "Grupo em {} já tem esse nome ({}). Nenhuma alteração enviada.",
                saida.unidade, saida.nome
            )
        }
        Desfecho::Previa => {
            let acao = if eh_alteracao {
                "da alteração"
            } else {
                "do cadastro"
            };
            format!("Prévia {acao} em {}: {}", saida.unidade, saida.nome)
        }
    }
}

#[cfg(test)]
#[path = "criacao_acervo.rs"]
mod acervo;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ja_com_mesmo_nome_nao_anuncia_previa_da_alteracao() {
        let saida = Resultado {
            unidade: "TESTE".to_owned(),
            nome: "Grupo A",
            confirmado: false,
            nome_anterior: Some("Grupo A".to_owned()),
            id: None,
            desfecho: Desfecho::JaComMesmoNome,
        };
        let texto = mensagem_humana(&saida, true);
        assert!(texto.contains("Nenhuma alteração enviada"));
        assert!(!texto.contains("Prévia da alteração"));
    }
}
