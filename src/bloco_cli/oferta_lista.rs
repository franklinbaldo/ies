//! Helpers compartilhados entre ações na lista de blocos (`frmBlocoLista`) no SEI real e na bancada sintética.
use super::FalhaLeitura;
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco::{self, ListaComLinks};
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    derivar_submissao_com_action,
};
use crate::instalacao::Instalacao;
use crate::tela_html::javascript::url_da_acao_individual_inline;
use crate::tela_html::{HtmlServido, arvore};

pub(super) const SINTETICO_ORIGEM: &str = "https://sei.test/sei";

pub(super) enum OfertaLista {
    Sintetico(String),
    Script(String),
}

impl OfertaLista {
    pub(super) fn action(&self) -> &str {
        match self {
            Self::Sintetico(a) | Self::Script(a) => a,
        }
    }

    pub(super) fn eh_sintetica(&self) -> bool {
        matches!(self, Self::Sintetico(_))
    }
}

pub(super) fn eh_sintetica(origem: &str) -> bool {
    origem == SINTETICO_ORIGEM
}

pub(super) fn exigir_escrita_ou_sintetica(
    escrita: crate::origem_de_treinamento::Escrita,
    origem: &str,
) -> anyhow::Result<()> {
    crate::origem_de_treinamento::exigir(escrita, origem).map_err(|erro| {
        if origem.contains("sei.test") {
            anyhow::anyhow!("OrigemNaoSintetica")
        } else {
            anyhow::Error::new(erro)
        }
    })
}

pub(super) fn location_lista_aceita(
    localizacao: Option<&str>,
    acao_sintetica: AcaoDoSei,
    acao_real: AcaoDoSei,
    numero: Option<&str>,
    sintetico: bool,
) -> bool {
    let Some(loc) = localizacao else {
        return false;
    };
    if sintetico {
        return loc
            == format!(
                "controlador.php?acao=bloco_assinatura_listar&acao_origem={}",
                acao_sintetica.como_na_url()
            );
    }
    let sem_fragmento = match numero {
        Some(n) => loc.strip_suffix(&format!("#ID-{n}")).unwrap_or(loc),
        None => loc,
    };
    let Some(query) = sem_fragmento.strip_prefix("controlador.php?") else {
        return false;
    };
    if sem_fragmento.contains('#') {
        return false;
    }
    ConsultaDoControlador::ler(query).is_ok_and(|q| {
        q.sem_chaves_repetidas()
            && q.acao() == Ok(AcaoDoSei::BlocoAssinaturaListar.como_na_url())
            && q.acao_de_origem() == Ok(acao_real.como_na_url())
    })
}

pub(super) fn extrair_oferta_na_linha(
    html: &HtmlServido,
    lido: &ListaComLinks,
    instalacao: &Instalacao,
    url_lista: &str,
    numero: &str,
    funcao_onclick: &str,
    acao_sintetica: AcaoDoSei,
    acao_real: AcaoDoSei,
) -> Result<OfertaLista, FalhaLeitura> {
    let href = lido.href_do_bloco(numero)?;
    bloco::resolver_link(
        instalacao,
        url_lista,
        href,
        AcaoDoSei::RelBlocoProtocoloListar,
        Some(numero),
    )?;
    let dom = arvore(html);
    let tabela = dom
        .com_id("tblBlocos")
        .next()
        .ok_or(FalhaLeitura::NaoConfirmado)?;
    let mut linhas = tabela.elementos("tr").filter(|linha| {
        linha
            .elementos("a")
            .any(|a| a.atributo("href") == Some(href))
    });
    let linha = linhas.next().ok_or(FalhaLeitura::NaoConfirmado)?;
    if linhas.next().is_some() {
        return Err(FalhaLeitura::NaoConfirmado);
    }
    let esperado = format!("{funcao_onclick}('{numero}');");
    let mut ofertas = linha.elementos("a").filter(|a| {
        a.atributo("onclick")
            .is_some_and(|v| v.contains(funcao_onclick))
    });
    let oferta = ofertas.next().ok_or(FalhaLeitura::NaoConfirmado)?;
    if oferta.atributo("onclick") != Some(esperado.as_str()) || ofertas.next().is_some() {
        return Err(FalhaLeitura::NaoConfirmado);
    }
    if let Some(action) = oferta.atributo("href") {
        bloco::resolver_link(instalacao, url_lista, action, acao_sintetica, None)?;
        return Ok(OfertaLista::Sintetico(action.to_owned()));
    }
    if eh_sintetica(&instalacao.url_base()) {
        return Err(FalhaLeitura::NaoConfirmado);
    }
    let action = url_da_acao_individual_inline(&dom, "frmBlocoLista", funcao_onclick)
        .ok_or(FalhaLeitura::NaoConfirmado)?;
    bloco::resolver_link(instalacao, url_lista, &action, acao_real, None)?;
    Ok(OfertaLista::Script(action))
}

pub(super) fn derivar_submissao_na_lista(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    numero: &str,
    action_observada: &str,
    acao: AcaoDoSei,
    efeito_estado: EstadoDoProcesso,
) -> anyhow::Result<SubmissaoDerivada> {
    let eh_sintetica_local = eh_sintetica(&instalacao.url_base());
    anyhow::ensure!(
        (!eh_sintetica_local
            || tela
                .url
                .starts_with("https://sei.test/sei/controlador.php?"))
            && !numero.is_empty()
            && numero.bytes().all(|b| b.is_ascii_digit()),
        FalhaLeitura::NaoConfirmado
    );
    anyhow::ensure!(
        crate::bloco::escopo_criacao(tela.html),
        FalhaLeitura::NaoConfirmado
    );
    let dom = arvore(tela.html);
    let form = crate::formulario_web::localizar_formulario(&dom, "frmBlocoLista")?;
    for nome in ["hdnInfraItemId", "hdnInfraItensSelecionados"] {
        let mut nos = form
            .descendentes()
            .filter(|n| n.atributo("name") == Some(nome));
        let no = nos.next().ok_or(FalhaLeitura::NaoConfirmado)?;
        anyhow::ensure!(
            nos.next().is_none()
                && no.nome() == "input"
                && no.atributo("type") == Some("hidden")
                && !no.presente("disabled")
                && no.atributo("value") == Some(""),
            FalhaLeitura::NaoConfirmado
        );
    }
    anyhow::ensure!(
        !form.descendentes().any(|n| n
            .atributo("name")
            .is_some_and(|v| v.starts_with("chkInfraItem"))
            && n.presente("checked")),
        FalhaLeitura::NaoConfirmado
    );
    let operacao = OperacaoDeFormulario {
        acao,
        formulario: "frmBlocoLista",
        envio: EnvioDoFormulario::SubmitPorScript,
        campos_ocultos_exigidos: &["hdnInfraItemId", "hdnInfraItensSelecionados"],
        campos_ocultos_reescritos: &["hdnInfraItemId"],
        campos_usuario: &[
            "txtPalavrasPesquisaBloco",
            "selGrupoBloco",
            "selUnidadeGeradora",
            "chkSinEstadoGerado",
            "chkSinEstadoDisponibilizado",
            "chkSinEstadoRecebido",
            "chkSinEstadoRetornado",
        ],
        resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
        unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
        efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
            o_que: efeito_estado,
        },
    };
    let s = derivar_submissao_com_action(
        &operacao,
        instalacao,
        tela,
        Some(unidade),
        &[
            ("hdnInfraItemId", numero),
            ("txtPalavrasPesquisaBloco", ""),
            ("selGrupoBloco", ""),
            ("selUnidadeGeradora", ""),
            ("chkSinEstadoGerado", "on"),
            ("chkSinEstadoDisponibilizado", "on"),
            ("chkSinEstadoRecebido", "on"),
            ("chkSinEstadoRetornado", "on"),
        ],
        Some(action_observada),
    )?;
    let (_, query) = s.url().split_once('?').ok_or(FalhaLeitura::NaoConfirmado)?;
    let q = ConsultaDoControlador::ler(query)?;
    anyhow::ensure!(
        q.sem_chaves_repetidas()
            && q.acao_de_origem() == Ok(AcaoDoSei::BlocoAssinaturaListar.como_na_url())
            && s.nomes_dos_campos()
                .iter()
                .filter(|n| n.as_str() == "hdnInfraItemId")
                .count()
                == 1
            && !s
                .nomes_dos_campos()
                .iter()
                .any(|n| n == "sbmPesquisar" || n.starts_with("chkInfraItem")),
        FalhaLeitura::NaoConfirmado
    );
    Ok(s)
}
