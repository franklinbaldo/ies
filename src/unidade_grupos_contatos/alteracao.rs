//! Altera nome, descrição e contatos de um grupo publicado na unidade.
#[cfg(test)]
use super::consulta::ler_detalhes;
use super::consulta::{Contato, Detalhes, campo, ler_contatos, limpo};
#[cfg(test)]
use super::criacao::contato;
use super::exclusao::{abrir, id_lexical, reler_publicada};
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

#[cfg(test)]
mod acervo;
mod recibo;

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
#[command(group(
    clap::ArgGroup::new("alteracoes")
        .required(true)
        .multiple(true)
        .args(["nome", "descricao", "contatos", "adicionar", "remover"])
))]
pub(super) struct Alteracao {
    /// ID publicado na unidade, preservando zeros à esquerda
    #[arg(value_parser = id_lexical)]
    id: String,
    /// Novo nome do grupo
    #[arg(long, value_parser = super::criacao::nome)]
    nome: Option<String>,
    /// Nova descrição
    #[arg(long, value_parser = super::criacao::descricao)]
    descricao: Option<String>,
    /// Substitui a lista de contatos do grupo (repita para vários)
    #[arg(
        long = "contato",
        value_name = "CONTATO",
        conflicts_with_all = ["adicionar", "remover"]
    )]
    contatos: Vec<String>,
    /// Adiciona um contato existente ao grupo (repita para vários)
    #[arg(long, value_name = "CONTATO")]
    adicionar: Vec<String>,
    /// Remove um contato do grupo pelo nome exato ou ID (repita para vários)
    #[arg(long, value_name = "CONTATO")]
    remover: Vec<String>,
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

#[allow(dead_code)]
fn preparar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    anterior: &Detalhes,
    descricao: &str,
    contato: &Contato,
) -> anyhow::Result<SubmissaoDerivada> {
    preparar_varios(
        instalacao,
        tela,
        unidade,
        anterior,
        &anterior.nome,
        descricao,
        std::slice::from_ref(contato),
    )
}

fn preparar_varios(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    anterior: &Detalhes,
    nome_novo: &str,
    descricao: &str,
    contatos: &[Contato],
) -> anyhow::Result<SubmissaoDerivada> {
    ensure!(
        !contatos.is_empty(),
        "O grupo de contatos precisa manter ao menos um contato"
    );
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
            && super::criacao::contatos_iguais(&anterior.contatos, &ler_contatos(form)?)
            && form.atributo("onsubmit") == Some("return OnSubmitForm();"),
        "FormularioNaoConfirmaOsDadosAnterioresDoGrupo"
    );
    let pares: Vec<(&str, &str)> = contatos
        .iter()
        .map(|c| (c.id.as_str(), c.nome.as_str()))
        .collect();
    let membros = valor_da_lupa(pares);
    let valor_nome = if limpo(nome_novo) == anterior.nome {
        publicado
    } else {
        nome_novo
    };
    let s = derivar_submissao(
        &OPERACAO,
        instalacao,
        tela,
        Some(unidade),
        &[
            ("txtNome", valor_nome),
            ("txaDescricao", descricao),
            ("txtContato", ""),
            ("hdnContatos", &membros),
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

#[allow(dead_code)]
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

fn alterar<'a, V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade: Option<&str>,
    alteracao: &'a Alteracao,
    indice: &IndiceLocal,
    colheita: &Colheita<'_>,
    envio: &mut EnvioContado<V>,
) -> anyhow::Result<recibo::Resultado<'a>> {
    if alteracao.confirmar {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::GrupoContatoAlterar,
            sessao.origem(),
        )?;
    }
    recibo::validar_pedidos_nao_vazios(&alteracao.contatos)?;
    recibo::validar_pedidos_nao_vazios(&alteracao.adicionar)?;
    recibo::validar_pedidos_nao_vazios(&alteracao.remover)?;

    let antes = abrir(sessao, unidade, colheita, envio)?;
    let contexto = web::Contexto::do_controle(&antes.instalacao, &antes.url)
        .context("CatalogoDeContatosSemContexto")?;
    let grupo = recibo::encontrar_grupo(&antes, &alteracao.id)?;
    let (tela_alvo, _) = antes
        .pagina_do(&grupo.id)
        .context("GrupoDeContatosAusenteNaUnidade")?;
    let url = oferta(
        &antes.instalacao,
        &tela_alvo.url,
        &tela_alvo.html,
        &grupo.id,
        &contexto,
    )?;
    let cookie = sessao.cookie().valor()?;
    let anterior = recibo::detalhes(&antes, grupo, &contexto, cookie, envio)?;
    let (nome_destino, descricao_destino) = recibo::destino_texto(alteracao, &anterior);
    let mut base = if alteracao.contatos.is_empty() {
        recibo::aplicar_remocoes(&anterior.contatos, &alteracao.remover)?
    } else {
        Vec::new()
    };
    if alteracao.contatos.is_empty() && alteracao.adicionar.is_empty() {
        recibo::conferir_mudanca_minima(&anterior, &nome_destino, &descricao_destino, &base)?;
    }

    let resposta = envio.get(&url, cookie)?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&resposta.mime)
        .context("CharsetDaAlteracaoDeContatosNaoConfirmado")?;
    let html = decodificar_resposta(resposta)?;
    let tela = TelaServida {
        url: &url,
        html: &html,
        codificacao,
    };
    let contatos = if !alteracao.contatos.is_empty() {
        super::criacao::resolver_contatos(
            &antes.instalacao,
            &tela,
            &alteracao.contatos,
            cookie,
            envio,
        )?
    } else if !alteracao.adicionar.is_empty() {
        let novos = super::criacao::resolver_contatos(
            &antes.instalacao,
            &tela,
            &alteracao.adicionar,
            cookie,
            envio,
        )?;
        for novo in novos {
            ensure!(
                !base.iter().any(|m| m.id == novo.id),
                "Contato já presente no grupo: {:?} (ID {})",
                novo.nome,
                novo.id
            );
            base.push(novo);
        }
        base
    } else {
        base
    };
    recibo::conferir_mudanca_minima(&anterior, &nome_destino, &descricao_destino, &contatos)?;

    let submissao = preparar_varios(
        &antes.instalacao,
        &tela,
        &antes.unidade,
        &anterior,
        &nome_destino,
        &descricao_destino,
        &contatos,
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
            recibo::conferir_catalogo_editado(
                &antes.grupos,
                &relida.grupos,
                &alteracao.id,
                &nome_destino,
            )?;
            ensure!(
                web::Contexto::do_controle(&relida.instalacao, &relida.url).as_ref()
                    == Some(&contexto),
                "CatalogoRelidoEmOutroContexto"
            );
            let grupo = recibo::encontrar_grupo(&relida, &alteracao.id)?;
            let relido = recibo::detalhes(&relida, grupo, &contexto, cookie, envio)?;
            let estado = recibo::AlteracaoRelida {
                nome_confere: relido.nome == limpo(&nome_destino),
                descricao_confere: relido.descricao == limpo(&descricao_destino),
                contatos_conferem: super::criacao::contatos_iguais(&contatos, &relido.contatos),
            };
            Ok((relida, estado))
        })();
        if let Err(causa_do_envio) = aceite {
            return Err(recibo::AlteracaoSemAceite {
                causa_do_envio,
                releitura: releitura.map(|(_, estado)| estado),
            }
            .into());
        }
        let (relida, estado) = releitura.context(recibo::ALTERACAO_INCERTA)?;
        ensure!(
            estado.nome_confere && estado.descricao_confere && estado.contatos_conferem,
            "{}. Releitura: {estado}",
            recibo::ALTERACAO_INCERTA
        );
        let grupo =
            recibo::encontrar_grupo(&relida, &alteracao.id).context(recibo::ALTERACAO_INCERTA)?;
        super::ofertas::guardar(indice, sessao, &relida.unidade, std::slice::from_ref(grupo));
    }
    let contato_anterior = (anterior.contatos.len() == 1).then(|| anterior.contatos[0].clone());
    let contato = (contatos.len() == 1).then(|| contatos[0].clone());
    Ok(recibo::Resultado {
        unidade: antes.unidade,
        id_grupo: &alteracao.id,
        nome_anterior: anterior.nome,
        nome: nome_destino,
        descricao_anterior: anterior.descricao,
        descricao: descricao_destino,
        contato_anterior,
        contato,
        contatos_anteriores: anterior.contatos,
        contatos,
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
    recibo::imprimir(cli, &recibo)
}
