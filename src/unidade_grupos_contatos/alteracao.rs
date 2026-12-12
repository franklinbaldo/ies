//! Altera a descrição e substitui o único membro de um grupo publicado na unidade.
use super::consulta::{Contato, Detalhes, campo, ler_contatos, ler_detalhes, limpo};
use super::criacao::contato;
use super::exclusao::{Pagina, abrir, id_lexical, reler_publicada};
use super::oculto;
use super::{ACAO, FORM, Grupo, linha_por_id, web};
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::{ConsultaDoControlador, menciona_acao};
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso, FalhaNaTentativa,
    OperacaoDeFormulario, Redirecionamento302, RespostaDoEnvio, ResultadoDoEnvio,
    SubmissaoDerivada, TelaServida, consulta_do_controlador, derivar_submissao,
    localizar_formulario, tentar_submissao_via, valor_da_lupa,
};
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::{decodificar_resposta, sessao::ReferenciasDaSessao};
use crate::visao_do_controle::{EnvioContado, EnvioDoControle, EnvioHttps};
use anyhow::{Context, ensure};
use clap::Args;
use serde::Serialize;

#[cfg(test)]
mod acervo;

const ALTERAR: AcaoDoSei = AcaoDoSei::GrupoContatoAlterar;
const FORM_CADASTRO: &str = "frmGrupoContatoCadastro";
const SALVAR: &str = "sbmAlterarGrupoContato";
const ID: &str = "id_grupo_contato";
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ALTERAR,
    formulario: FORM_CADASTRO,
    envio: EnvioDoFormulario::BotaoDeEnvio(SALVAR),
    campos_ocultos_exigidos: &[
        "hdnInfraTipoPagina",
        "hdnIdContato",
        "hdnIdGrupoContato",
        "hdnContatos",
    ],
    campos_ocultos_reescritos: &["hdnContatos"],
    campos_usuario: &["txtNome", "txaDescricao", "txtContato"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::GrupoContatoAlteradoNaUnidade,
    },
};

#[derive(Debug, Args)]
pub(super) struct Alteracao {
    /// ID publicado na unidade, preservando zeros à esquerda
    #[arg(value_parser = id_lexical)]
    id: String,
    /// Nova descrição
    #[arg(long, value_parser = super::criacao::descricao)]
    descricao: String,
    /// Nome completo do contato que vai substituir o atual
    #[arg(long)]
    contato: String,
    /// Confirma exclusivamente na bancada e relê o grupo
    #[arg(long)]
    confirmar: bool,
}

fn consulta(url: &str) -> anyhow::Result<ConsultaDoControlador<'_>> {
    let (_, query) = url.split_once('?').context("ConsultaDaAlteracaoAusente")?;
    Ok(ConsultaDoControlador::ler(query)?)
}

fn oferta(
    instalacao: &Instalacao,
    url_lista: &str,
    html: &HtmlServido,
    id: &str,
    contexto: &web::Contexto<'_>,
) -> anyhow::Result<String> {
    let dom = arvore(html);
    let form = localizar_formulario(&dom, FORM)?;
    let linha = linha_por_id(form, id).context("GrupoSemLinhaUnicaParaEdicao")?;
    let links = linha
        .elementos("a")
        .filter_map(|e| e.atributo("href"))
        .filter(|url| menciona_acao(url, ALTERAR))
        .map(str::to_owned)
        .collect();
    let destino = crate::unidade_lupa::destino_de_candidatos(
        links,
        url_lista,
        &instalacao.url_base(),
        ALTERAR,
    )?;
    let q = consulta(&destino)?;
    ensure!(
        contexto.confere_parametros(&q)
            && q.acao_de_origem() == Ok(ACAO.como_na_url())
            && q.unico("acao_retorno") == Ok(ACAO.como_na_url())
            && q.unico(ID) == Ok(id),
        "OfertaDaEdicaoApontaParaOutroGrupo"
    );
    Ok(destino)
}

fn preparar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    anterior: &Detalhes,
    descricao: &str,
    contato: &Contato,
) -> anyhow::Result<SubmissaoDerivada> {
    let dom = arvore(tela.html);
    let form = localizar_formulario(&dom, FORM_CADASTRO)?;
    let nome = campo(form, "input", "txtNome")?;
    let publicado = nome.atributo("value").context("NomeAnteriorAusente")?;
    let desc = campo(form, "textarea", "txaDescricao")?;
    ensure!(
        oculto(form, "hdnInfraTipoPagina") == Some("1")
            && oculto(form, "hdnIdContato") == Some("")
            && oculto(form, "hdnIdGrupoContato") == Some(anterior.id.as_str())
            && oculto(form, "hdnContatos") == Some("")
            && nome.atributo("maxlength") == Some("50")
            && limpo(publicado) == anterior.nome
            && desc.atributo("onkeypress") == Some("return infraLimitarTexto(this,event,250);")
            && limpo(&desc.texto()) == anterior.descricao
            && ler_contatos(form)? == anterior.contatos
            && form.atributo("onsubmit") == Some("return OnSubmitForm();"),
        "FormularioNaoConfirmaOsDadosAnterioresDoGrupo"
    );
    let membro = valor_da_lupa([(contato.id.as_str(), contato.nome.as_str())]);
    let s = derivar_submissao(
        &OPERACAO,
        instalacao,
        tela,
        Some(unidade),
        &[
            ("txtNome", publicado),
            ("txaDescricao", descricao),
            ("txtContato", ""),
            ("hdnContatos", &membro),
        ],
    )?;
    let q = consulta(s.url())?;
    let contexto =
        web::Contexto::do_controle(instalacao, tela.url).context("EdicaoDeGrupoSemContexto")?;
    ensure!(
        contexto.confere_parametros(&q)
            && q.acao_de_origem() == Ok(ALTERAR.como_na_url())
            && q.valores(ID).next().is_none()
            && s.nomes_dos_campos()
                == [
                    "hdnInfraTipoPagina",
                    SALVAR,
                    "txtNome",
                    "txaDescricao",
                    "txtContato",
                    "hdnIdContato",
                    "hdnIdGrupoContato",
                    "hdnContatos"
                ],
        "SubmissaoDeEdicaoDoGrupoDivergente"
    );
    Ok(s)
}

fn conferir_aceite(
    retorno: &Redirecionamento302,
    contexto: &web::Contexto<'_>,
    id: &str,
) -> anyhow::Result<()> {
    let (destino, ancora) = retorno
        .localizacao()
        .and_then(|loc| loc.split_once('#'))
        .context("RetornoDaEdicaoSemAncora")?;
    let query = consulta_do_controlador(destino, retorno.url_do_envio())
        .context("RetornoDaEdicaoForaDoControlador")?;
    let q = ConsultaDoControlador::ler(query)?;
    ensure!(
        contexto.confere_parametros(&q)
            && q.acao() == Ok(ACAO.como_na_url())
            && q.acao_de_origem() == Ok(ALTERAR.como_na_url())
            && q.valores(ID).next().is_none()
            && ancora.strip_prefix("ID-") == Some(id),
        "RetornoDaEdicaoDoGrupoDivergente"
    );
    Ok(())
}

fn conferir_catalogo(antes: &[Grupo], depois: &[Grupo]) -> anyhow::Result<()> {
    ensure!(
        antes.len() == depois.len()
            && antes
                .iter()
                .all(|a| depois.iter().any(|d| d.id == a.id && d.nome == a.nome)),
        "AlteracaoMudouOIdOuOsNomesDoCatalogo"
    );
    Ok(())
}

fn detalhes(
    pagina: &Pagina,
    grupo: &Grupo,
    contexto: &web::Contexto<'_>,
    cookie: &str,
    envio: &mut impl EnvioDoControle,
) -> anyhow::Result<Detalhes> {
    ensure!(
        web::Contexto::do_controle(&pagina.instalacao, &grupo.consulta).as_ref() == Some(contexto),
        "ConsultaDoGrupoEmOutraUnidade"
    );
    let html = decodificar_resposta(envio.get(&grupo.consulta, cookie)?)?;
    ler_detalhes(&html, &pagina.unidade, grupo)
}

fn encontrar_grupo<'a>(pagina: &'a Pagina, id: &str) -> anyhow::Result<&'a Grupo> {
    pagina
        .grupos
        .iter()
        .find(|g| g.id == id)
        .context("Grupo de contatos não encontrado")
}

const ALTERACAO_INCERTA: &str =
    "Alteração do grupo de contatos não confirmada. Consulte o grupo antes de repetir";

#[derive(Debug)]
struct AlteracaoRelida {
    descricao_confere: bool,
    contato_confere: bool,
}

impl std::fmt::Display for AlteracaoRelida {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let conferir = |confere| if confere { "confere" } else { "diverge" };
        write!(
            f,
            "descrição {}, contato {}",
            conferir(self.descricao_confere),
            conferir(self.contato_confere)
        )
    }
}

fn descrever_alteracao(releitura: &anyhow::Result<AlteracaoRelida>) -> String {
    crate::catalogo_releitura::descrever(releitura, ToString::to_string)
}

#[derive(Debug, thiserror::Error)]
#[error("{ALTERACAO_INCERTA}. Releitura: {}", descrever_alteracao(.releitura))]
struct AlteracaoSemAceite {
    #[source]
    causa_do_envio: anyhow::Error,
    releitura: anyhow::Result<AlteracaoRelida>,
}

#[derive(Serialize)]
struct Resultado<'a> {
    unidade: String,
    id_grupo: &'a str,
    nome: String,
    descricao_anterior: String,
    descricao: &'a str,
    contato_anterior: Contato,
    contato: Contato,
    confirmado: bool,
    requisicoes: usize,
}

fn alterar<'a, V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade: Option<&str>,
    alteracao: &'a Alteracao,
    indice: &IndiceLocal,
    colheita: &Colheita<'_>,
    envio: &mut EnvioContado<V>,
) -> anyhow::Result<Resultado<'a>> {
    if alteracao.confirmar {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::GrupoContatoAlterar,
            sessao.origem(),
        )?;
    }
    ensure!(
        !alteracao.contato.trim().is_empty(),
        "Informe o nome completo do contato"
    );
    let antes = abrir(sessao, unidade, colheita, envio)?;
    let contexto = web::Contexto::do_controle(&antes.instalacao, &antes.url)
        .context("CatalogoDeContatosSemContexto")?;
    let grupo = encontrar_grupo(&antes, &alteracao.id)?;
    let url = oferta(
        &antes.instalacao,
        &antes.url,
        &antes.html,
        &grupo.id,
        &contexto,
    )?;
    let cookie = sessao.cookie().valor()?;
    let anterior = detalhes(&antes, grupo, &contexto, cookie, envio)?;
    let [membro_anterior] = anterior.contatos.as_slice() else {
        anyhow::bail!("A alteração exige um grupo com exatamente um contato");
    };
    ensure!(
        anterior.descricao != limpo(&alteracao.descricao),
        "Informe uma descrição diferente da atual"
    );
    let resposta = envio.get(&url, cookie)?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&resposta.mime)
        .context("CharsetDaAlteracaoDeContatosNaoConfirmado")?;
    let html = decodificar_resposta(resposta)?;
    let tela = TelaServida {
        url: &url,
        html: &html,
        codificacao,
    };
    let contato = contato::consultar(&antes.instalacao, &tela, &alteracao.contato, cookie, envio)?;
    ensure!(
        membro_anterior.id != contato.id,
        "Escolha um contato diferente do atual"
    );
    let submissao = preparar(
        &antes.instalacao,
        &tela,
        &antes.unidade,
        &anterior,
        &alteracao.descricao,
        &contato,
    )?;
    if alteracao.confirmar {
        let resposta = tentar_submissao_via(submissao, sessao.cookie(), |s, c| envio.post(s, c));
        let aceite = match resposta {
            Ok(RespostaDoEnvio::Redirecionamento(retorno)) => {
                conferir_aceite(&retorno, &contexto, &alteracao.id)
            }
            Ok(_) => Err(anyhow::anyhow!("RetornoDaEdicaoSemRedirecionamento")),
            Err(FalhaNaTentativa::AntesDoTransporte(erro)) => return Err(erro.into()),
            Err(FalhaNaTentativa::RecusaExplicitaDoSei(mensagem)) => Err(
                crate::formulario_web::ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(mensagem)
                    .into(),
            ),
            Err(FalhaNaTentativa::AposChamarTransporte(erro)) => Err(erro.into()),
        };
        let releitura = (|| -> anyhow::Result<_> {
            let relida = reler_publicada(sessao, &antes, colheita, envio)?;
            conferir_catalogo(&antes.grupos, &relida.grupos)?;
            ensure!(
                web::Contexto::do_controle(&relida.instalacao, &relida.url).as_ref()
                    == Some(&contexto),
                "CatalogoRelidoEmOutroContexto"
            );
            let grupo = encontrar_grupo(&relida, &alteracao.id)?;
            let relido = detalhes(&relida, grupo, &contexto, cookie, envio)?;
            let estado = AlteracaoRelida {
                descricao_confere: relido.descricao == limpo(&alteracao.descricao),
                contato_confere: matches!(relido.contatos.as_slice(), [membro]
                    if membro.id == contato.id && contato::nome_corresponde(&membro.nome, &contato.nome)),
            };
            Ok((relida, estado))
        })();
        if let Err(causa_do_envio) = aceite {
            return Err(AlteracaoSemAceite {
                causa_do_envio,
                releitura: releitura.map(|(_, estado)| estado),
            }
            .into());
        }
        let (relida, estado) = releitura.context(ALTERACAO_INCERTA)?;
        ensure!(
            estado.descricao_confere && estado.contato_confere,
            "{ALTERACAO_INCERTA}. Releitura: {estado}"
        );
        let grupo = encontrar_grupo(&relida, &alteracao.id).context(ALTERACAO_INCERTA)?;
        super::ofertas::guardar(indice, sessao, &relida.unidade, std::slice::from_ref(grupo));
    }
    let [contato_anterior]: [Contato; 1] = anterior
        .contatos
        .try_into()
        .ok()
        .context("A alteração exige um grupo com exatamente um contato")?;
    Ok(Resultado {
        unidade: antes.unidade,
        id_grupo: &alteracao.id,
        nome: anterior.nome,
        descricao_anterior: anterior.descricao,
        descricao: &alteracao.descricao,
        contato_anterior,
        contato,
        confirmado: alteracao.confirmar,
        requisicoes: envio.pedidos.total(),
    })
}

pub(super) fn executar(cli: &crate::Cli, alteracao: &Alteracao) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let recibo = alterar(
        &sessao,
        cli.unidade.as_deref(),
        alteracao,
        &indice,
        &colheita,
        &mut EnvioContado::novo(EnvioHttps),
    )?;
    if cli.json {
        println!("{}", serde_json::to_string(&recibo)?);
    } else {
        let etapa = if recibo.confirmado {
            "Alteração confirmada"
        } else {
            "Prévia de alteração"
        };
        println!(
            "{etapa} do grupo {} ({:?}) na unidade {:?}.\nDescrição: {:?} → {:?}\nContato: {:?} ({}) → {:?} ({})",
            recibo.id_grupo,
            recibo.nome,
            recibo.unidade,
            recibo.descricao_anterior,
            recibo.descricao,
            recibo.contato_anterior.nome,
            recibo.contato_anterior.id,
            recibo.contato.nome,
            recibo.contato.id
        );
    }
    Ok(())
}
