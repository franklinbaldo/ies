//! Criação singular de grupo de blocos, com prévia e releitura independente.
use super::{Grupo, PaginaDaLista, abrir_lista_via, ler_pagina};
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso, FalhaNaTentativa,
    OperacaoDeFormulario, Redirecionamento302, RespostaDoEnvio, ResultadoDoEnvio,
    SubmissaoDerivada, TelaServida, consulta_do_controlador, derivar_submissao,
    localizar_formulario, tentar_submissao_via,
};
use crate::tela_html::{Elemento, arvore};
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use anyhow::{Context, ensure};
use clap::{Args, Subcommand};
use serde::Serialize;

mod alterar;
mod excluir;

const LISTA: AcaoDoSei = AcaoDoSei::GrupoBlocoListar;
const CADASTRO: AcaoDoSei = AcaoDoSei::GrupoBlocoCadastrar;
const FORM: &str = "frmGrupoBlocoCadastro";
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: CADASTRO,
    formulario: FORM,
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmCadastrarGrupoBloco"),
    campos_ocultos_exigidos: &["hdnInfraTipoPagina", "hdnIdGrupoBloco"],
    campos_ocultos_reescritos: &[],
    campos_usuario: &["txtNome"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::GrupoBlocoCriadoNaUnidade,
    },
};

#[derive(Debug, Args)]
pub(crate) struct GrupoBloco {
    #[command(subcommand)]
    acao: GrupoBlocoAcao,
}

#[derive(Debug, Subcommand)]
enum GrupoBlocoAcao {
    /// Lê a prévia de um cadastro de grupo na unidade ativa
    Criar {
        /// Nome do grupo, até 100 caracteres no formulário
        #[arg(long, value_parser = nome_do_grupo)]
        nome: String,
        /// Confirma exclusivamente na bancada e relê a lista
        #[arg(long)]
        confirmar: bool,
    },
    /// Lê a prévia ou altera o nome de um grupo de blocos na bancada
    Alterar {
        /// Identidade publicada no catálogo da unidade
        #[arg(value_parser = id_do_grupo)]
        id: String,
        /// Novo nome, até 100 caracteres no formulário
        #[arg(long, value_parser = nome_do_grupo)]
        nome: String,
        /// Confirma exclusivamente na bancada e relê o mesmo grupo
        #[arg(long)]
        confirmar: bool,
    },
    /// Lê a prévia ou exclui um grupo individual na bancada
    Excluir {
        /// Identidade publicada no catálogo da unidade
        #[arg(value_parser = id_do_grupo)]
        id: String,
        /// Confirma exclusivamente na bancada e relê o catálogo
        #[arg(long)]
        confirmar: bool,
    },
}

fn nome_do_grupo(nome: &str) -> Result<String, &'static str> {
    if !iesei::grupos_bloco::nome_valido(nome) {
        return Err("Informe um nome com até 100 unidades UTF-16, sem caracteres de controle.");
    }
    Ok(nome.to_owned())
}

struct Contexto<'a> {
    sistema: &'a str,
    unidade: &'a str,
}

fn consulta(url: &str) -> anyhow::Result<ConsultaDoControlador<'_>> {
    let (_, pares) = url.split_once('?').context("ConsultaDeGrupoBlocoAusente")?;
    Ok(ConsultaDoControlador::ler(pares)?)
}

fn decimal(valor: &str) -> bool {
    !valor.is_empty() && valor.bytes().all(|b| b.is_ascii_digit())
}

fn id_do_grupo(valor: &str) -> Result<String, &'static str> {
    if !decimal(valor) {
        return Err("Informe a identidade decimal do grupo de blocos.");
    }
    Ok(valor.to_owned())
}

fn contexto<'a>(q: &ConsultaDoControlador<'a>) -> anyhow::Result<Contexto<'a>> {
    let sistema = q.unico("infra_sistema")?;
    let unidade = q.unico("infra_unidade_atual")?;
    let hash = q.unico("infra_hash")?;
    ensure!(
        q.sem_chaves_repetidas()
            && decimal(sistema)
            && decimal(unidade)
            && hash.len() == 64
            && hash.bytes().all(|b| b.is_ascii_hexdigit()),
        "ContextoDeGrupoBlocoInvalido"
    );
    Ok(Contexto { sistema, unidade })
}

impl Contexto<'_> {
    fn conferir(&self, destino: &ConsultaDoControlador<'_>) -> anyhow::Result<()> {
        let outro = contexto(destino)?;
        ensure!(
            outro.sistema == self.sistema && outro.unidade == self.unidade,
            "ContextoDeGrupoBlocoDivergente"
        );
        Ok(())
    }
}

fn url_novo(lista: &PaginaDaLista) -> anyhow::Result<String> {
    let url = crate::unidade_lupa::destino_do_botao(
        &lista.html,
        &lista.url,
        &lista.instalacao.url_base(),
        "btnNovo",
        CADASTRO,
    )?;
    let alvo = consulta(&url)?;
    ensure!(
        alvo.acao_de_origem() == Ok(LISTA.como_na_url())
            && alvo.unico("acao_retorno") == Ok(LISTA.como_na_url()),
        "LinkDeCadastroDeGrupoInvalido"
    );
    contexto(&consulta(&lista.url)?)?.conferir(&alvo)?;
    Ok(url)
}

fn controle<'d>(
    form: Elemento<'d>,
    nome: &str,
    tipo: &str,
    valor: Option<&str>,
) -> anyhow::Result<Elemento<'d>> {
    let mut campos = form
        .descendentes()
        .filter(|e| e.atributo("name") == Some(nome));
    let campo = campos.next().context("CampoDeGrupoBlocoAusente")?;
    ensure!(
        campos.next().is_none()
            && campo.nome() == "input"
            && campo.atributo("type") == Some(tipo)
            && campo
                .atributo("value")
                .is_some_and(|publicado| valor.is_none_or(|valor| publicado == valor))
            && !campo.presente("disabled")
            && !campo.presente("readonly"),
        "CampoDeGrupoBlocoInvalido"
    );
    Ok(campo)
}

fn linha_do_grupo<'d>(form: Elemento<'d>, id: &str) -> anyhow::Result<Elemento<'d>> {
    let mut linhas = form.elementos("tr").filter(|linha| {
        linha
            .elementos("input")
            .any(|e| e.atributo("type") == Some("checkbox") && e.atributo("value") == Some(id))
    });
    let linha = linhas.next().context("GrupoDeBlocosAusenteNaLista")?;
    ensure!(linhas.next().is_none(), "GrupoDeBlocosAmbiguoNaLista");
    Ok(linha)
}

fn derivar(
    lista: &PaginaDaLista,
    tela: &TelaServida<'_>,
    nome: &str,
) -> anyhow::Result<SubmissaoDerivada> {
    let dom = arvore(tela.html);
    let form = localizar_formulario(&dom, FORM)?;
    controle(form, "hdnInfraTipoPagina", "hidden", Some("1"))?;
    controle(form, "hdnIdGrupoBloco", "hidden", Some(""))?;
    let campo = controle(form, "txtNome", "text", Some(""))?;
    ensure!(
        campo.atributo("maxlength") == Some("100"),
        "LimiteDoNomeNaoConfirmado"
    );
    let envio = derivar_submissao(
        &OPERACAO,
        &lista.instalacao,
        tela,
        Some(&lista.unidade),
        &[("txtNome", nome)],
    )?;
    let q = consulta(envio.url())?;
    let origem = consulta(tela.url)?;
    contexto(&origem)?.conferir(&q)?;
    ensure!(
        q.acao_de_origem() == Ok(CADASTRO.como_na_url())
            && q.valores("id_grupo_bloco").next().is_none()
            && envio.nomes_dos_campos()
                == [
                    "hdnInfraTipoPagina",
                    "sbmCadastrarGrupoBloco",
                    "txtNome",
                    "hdnIdGrupoBloco"
                ],
        "CadastroDeGrupoBlocoInvalido"
    );
    Ok(envio)
}

fn id_do_aceite(retorno: &Redirecionamento302) -> anyhow::Result<&str> {
    let (q, ancora) = destino_do_aceite(retorno)?;
    let id = q.unico("id_grupo_bloco")?;
    ensure!(
        q.acao_de_origem() == Ok(CADASTRO.como_na_url())
            && decimal(id)
            && ancora.strip_prefix("ID-") == Some(id),
        "AceiteDeGrupoBlocoInvalido"
    );
    Ok(id)
}

fn destino_do_aceite(
    retorno: &Redirecionamento302,
) -> anyhow::Result<(ConsultaDoControlador<'_>, &str)> {
    let (url, ancora) = retorno
        .localizacao()
        .and_then(|loc| loc.split_once('#'))
        .context("RetornoDeCadastroDeGrupoAusente")?;
    let consulta_retorno = consulta_do_controlador(url, retorno.url_do_envio())
        .context("RetornoDeCadastroDeGrupoAusente")?;
    let q = ConsultaDoControlador::ler(consulta_retorno)?;
    contexto(&consulta(retorno.url_do_envio())?)?.conferir(&q)?;
    ensure!(
        q.acao() == Ok(LISTA.como_na_url()),
        "AceiteDeGrupoBlocoInvalido"
    );
    Ok((q, ancora))
}

fn integral(pagina: &PaginaDaLista) -> anyhow::Result<Vec<Grupo>> {
    let publicada = crate::controle_contexto::unidade_html(&arvore(&pagina.html))?;
    ensure!(
        publicada.as_deref() == Some(pagina.unidade.as_str()),
        "UnidadeDoGrupoBlocoDivergente"
    );
    let (legenda, grupos) = ler_pagina(&pagina.html)?;
    ensure!(
        legenda.total == grupos.len()
            && legenda
                .faixa
                .is_none_or(|f| f.inicio == 1 && f.fim == grupos.len()),
        "ListaDeGruposDeBlocoParcial"
    );
    Ok(grupos)
}

fn conferir_criacao(antes: &[Grupo], depois: &[Grupo], id: &str, nome: &str) -> anyhow::Result<()> {
    let nome_visivel = normalizar_nome(nome);
    ensure!(
        !antes.iter().any(|g| g.id == id)
            && depois.len() == antes.len() + 1
            && depois.iter().any(|g| g.id == id && g.nome == nome_visivel)
            && antes.iter().all(|g| depois.contains(g)),
        "CriacaoDeGrupoBlocoNaoConfirmada"
    );
    Ok(())
}

fn normalizar_nome(nome: &str) -> String {
    nome.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn abrir(
    sessao: &ReferenciasDaSessao,
    unidade: Option<&str>,
    colheita: &super::Colheita<'_>,
    envio: &mut impl EnvioDoControle,
) -> anyhow::Result<PaginaDaLista> {
    abrir_lista_via(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        unidade,
        colheita,
        |url, cookie| envio.get(url, cookie),
    )
}

fn reler(
    sessao: &ReferenciasDaSessao,
    anterior: &PaginaDaLista,
    colheita: &super::Colheita<'_>,
    envio: &mut impl EnvioDoControle,
) -> anyhow::Result<PaginaDaLista> {
    if anterior.escopo_conferido {
        let url = &anterior.url;
        let cookie = sessao.cookie().valor()?;
        let nova = super::reuso::ler_tela(&anterior.instalacao, url, envio.get(url, cookie)?);
        match nova {
            Ok(tela) if super::reuso::ler_grupos_guardados(&tela, &anterior.unidade).is_some() => {
                return Ok(PaginaDaLista {
                    instalacao: tela.instalacao,
                    unidade: anterior.unidade.clone(),
                    url: tela.url,
                    html: tela.html,
                    codificacao: crate::pagina_do_controle::codificacao_da_tela(&tela.mime),
                    escopo_conferido: true,
                });
            }
            Err(erro)
                if !matches!(
                    erro.status_http().map(|recusa| recusa.status),
                    Some(404 | 410)
                ) =>
            {
                return Err(erro.into());
            }
            Ok(_) | Err(_) => colheita.esquecer_link_lido(LISTA, &anterior.unidade, url),
        }
    }
    abrir(sessao, Some(&anterior.unidade), colheita, envio)
}

fn reler_integral(
    sessao: &ReferenciasDaSessao,
    lista: &PaginaDaLista,
    colheita: &super::Colheita<'_>,
    envio: &mut impl EnvioDoControle,
) -> anyhow::Result<Vec<Grupo>> {
    let releitura = reler(sessao, lista, colheita, envio)?;
    contexto(&consulta(&lista.url)?)?.conferir(&consulta(&releitura.url)?)?;
    integral(&releitura)
}

fn conferir_escrita<V: EnvioDoControle>(
    submissao: SubmissaoDerivada,
    sessao: &ReferenciasDaSessao,
    aviso: &'static str,
    envio: &mut V,
    conferir_aceite: impl FnOnce(&Redirecionamento302) -> anyhow::Result<()>,
    conferir_releitura: impl FnOnce(&mut V) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    let aceite = match tentar_submissao_via(submissao, sessao.cookie(), |s, c| envio.post(s, c)) {
        Ok(RespostaDoEnvio::Redirecionamento(retorno)) => conferir_aceite(&retorno),
        Ok(_) => Err(anyhow::anyhow!(
            "A operação não retornou o redirecionamento esperado"
        )),
        Err(FalhaNaTentativa::AntesDoTransporte(erro)) => return Err(erro).context(aviso),
        Err(FalhaNaTentativa::RecusaExplicitaDoSei(mensagem)) => Err(
            crate::formulario_web::ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(mensagem)
                .into(),
        ),
        Err(FalhaNaTentativa::AposChamarTransporte(erro)) => Err(erro.into()),
    };
    let releitura = conferir_releitura(envio);
    if let Err(causa) = aceite {
        return Err(causa.context(format!(
            "{aviso}. Releitura: {}",
            crate::catalogo_releitura::verificacao(&releitura)
        )));
    }
    releitura.context(aviso)
}

fn candidato_criado<'a>(
    antes: &[Grupo],
    depois: &'a [Grupo],
    nome: &str,
) -> anyhow::Result<Option<&'a str>> {
    let mut novos = depois
        .iter()
        .filter(|g| !antes.iter().any(|a| a.id == g.id));
    match novos.next() {
        Some(novo) if novos.next().is_none() => {
            conferir_criacao(antes, depois, &novo.id, nome)?;
            Ok(Some(&novo.id))
        }
        None if antes.len() == depois.len() && antes.iter().all(|g| depois.contains(g)) => Ok(None),
        _ => anyhow::bail!("A lista relida não contém um único candidato compatível"),
    }
}

#[derive(Serialize)]
struct Resultado<'a> {
    unidade: String,
    nome: &'a str,
    id_grupo: Option<String>,
    confirmado: bool,
    requisicoes: usize,
}

fn criar_via<'a, V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade: Option<&str>,
    colheita: &super::Colheita<'_>,
    nome: &'a str,
    confirmar: bool,
    envio: &mut V,
) -> anyhow::Result<Resultado<'a>> {
    if confirmar {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::GrupoBlocoCriar,
            sessao.origem(),
        )?;
    }
    let lista = abrir(sessao, unidade, colheita, envio)?;
    let antes = integral(&lista)?;
    let url = url_novo(&lista)?;
    let resposta = envio.get(&url, sessao.cookie().valor()?)?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&resposta.mime)
        .context("CharsetDoCadastroDeGrupoNaoConfirmado")?;
    let html = crate::transporte::decodificar_resposta(resposta)?;
    let submissao = derivar(
        &lista,
        &TelaServida {
            url: &url,
            html: &html,
            codificacao,
        },
        nome,
    )?;
    let id_grupo = if confirmar {
        let aviso = "Criação de grupo não confirmada. Consulte a lista antes de repetir";
        let aceite = match tentar_submissao_via(submissao, sessao.cookie(), |s, c| envio.post(s, c))
        {
            Ok(RespostaDoEnvio::Redirecionamento(retorno)) => {
                id_do_aceite(&retorno).map(str::to_owned)
            }
            Ok(_) => Err(anyhow::anyhow!(
                "A criação não retornou o redirecionamento esperado"
            )),
            Err(FalhaNaTentativa::AntesDoTransporte(erro)) => return Err(erro).context(aviso),
            Err(FalhaNaTentativa::RecusaExplicitaDoSei(mensagem)) => Err(
                crate::formulario_web::ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(mensagem)
                    .into(),
            ),
            Err(FalhaNaTentativa::AposChamarTransporte(erro)) => Err(erro.into()),
        };
        let releitura = reler_integral(sessao, &lista, colheita, envio);
        let id = match aceite {
            Ok(id) => id,
            Err(causa) => {
                let observacao = releitura.and_then(|depois| {
                    Ok(candidato_criado(&antes, &depois, nome)?.map(str::to_owned))
                });
                let lido = crate::catalogo_criacao::observacao(observacao, None);
                return Err(causa.context(format!("{aviso}. Releitura: {lido}")));
            }
        };
        conferir_criacao(&antes, &releitura.context(aviso)?, &id, nome).context(aviso)?;
        Some(id)
    } else {
        None
    };
    Ok(Resultado {
        unidade: lista.unidade,
        nome,
        id_grupo,
        confirmado: confirmar,
        requisicoes: if confirmar { 8 } else { 4 },
    })
}

pub(crate) fn executar(cli: &crate::Cli, grupo: &GrupoBloco) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let colheita = super::Colheita::das_referencias(&indice, &sessao);
    let mut envio = crate::visao_do_controle::EnvioContado::novo(EnvioHttps);
    let (nome, confirmar) = match &grupo.acao {
        GrupoBlocoAcao::Criar { nome, confirmar } => (nome, confirmar),
        GrupoBlocoAcao::Alterar {
            id,
            nome,
            confirmar,
        } => {
            return alterar::executar(cli, &sessao, &colheita, id, nome, *confirmar, &mut envio);
        }
        GrupoBlocoAcao::Excluir { id, confirmar } => {
            return excluir::executar(cli, &sessao, &colheita, id, *confirmar, &mut envio);
        }
    };
    let resultado = criar_via(
        &sessao,
        cli.unidade.as_deref(),
        &colheita,
        nome,
        *confirmar,
        &mut envio,
    )?;
    let mut resultado = resultado;
    resultado.requisicoes = envio.pedidos.total();
    if cli.json {
        println!("{}", serde_json::to_string(&resultado)?);
    } else if let Some(id) = resultado.id_grupo {
        println!(
            "Grupo de blocos {id} ({nome}) criado na unidade {}.",
            resultado.unidade
        );
    } else {
        println!(
            "Prévia de criação do grupo de blocos {nome} na unidade {}.",
            resultado.unidade
        );
    }
    Ok(())
}

#[cfg(test)]
mod acervo;
