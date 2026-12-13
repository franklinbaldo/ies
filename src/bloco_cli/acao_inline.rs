//! Suporte a ações inline (`frmBlocoLista`) e aceites 302 do SEI real em blocos (#876).
use super::FalhaLeitura;
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco::{ErroBloco, TipoBloco};
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, OperacaoDeFormulario,
    ResultadoDoEnvio, SubmissaoDerivada, TelaServida, derivar_submissao_com_action,
    localizar_formulario,
};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::tela_html::{HtmlServido, arvore};
use crate::url_observada::UrlHttps;

pub(super) const ORIGEM_SINTETICA: &str = "https://sei.test/sei";

pub(super) fn sintetico(instalacao: &Instalacao) -> bool {
    instalacao.url_base() == ORIGEM_SINTETICA
}

pub(super) fn funcao_inline(acao: AcaoDoSei) -> Option<&'static str> {
    match acao {
        AcaoDoSei::BlocoDisponibilizar => Some("acaoDisponibilizar"),
        AcaoDoSei::BlocoCancelarDisponibilizacao => Some("acaoCancelarDisponibilizacao"),
        AcaoDoSei::BlocoConcluir => Some("acaoConcluir"),
        AcaoDoSei::BlocoExcluir => Some("acaoExcluir"),
        AcaoDoSei::BlocoRetornar => Some("acaoRetornarBloco"),
        _ => None,
    }
}

fn linha_do_bloco<'a>(
    dom: &'a crate::tela_html::Documento,
    numero: &str,
) -> Result<crate::tela_html::Elemento<'a>, FalhaLeitura> {
    let mut tabelas = dom.com_id("tblBlocos");
    let tabela = tabelas
        .next()
        .ok_or(FalhaLeitura::Bloco(ErroBloco::BlocoNaoEncontradoNaPagina))?;
    if tabelas.next().is_some() {
        return Err(FalhaLeitura::HtmlDeBlocosInvalido);
    }
    let mut linhas = tabela.elementos("tr").filter(|tr| {
        tr.elementos("a").any(|a| {
            a.atributo("href").is_some_and(|href| {
                href.strip_prefix("controlador.php?")
                    .and_then(|q| ConsultaDoControlador::ler(q).ok())
                    .is_some_and(|c| {
                        c.acao() == Ok(AcaoDoSei::RelBlocoProtocoloListar.como_na_url())
                            && c.unico("id_bloco") == Ok(numero)
                    })
            })
        })
    });
    let linha = linhas
        .next()
        .ok_or(FalhaLeitura::Bloco(ErroBloco::BlocoNaoEncontradoNaPagina))?;
    if linhas.next().is_some() {
        return Err(FalhaLeitura::IdentidadeDoBlocoAmbigua);
    }
    Ok(linha)
}

pub(super) fn contar_ofertas_na_linha(
    html: &HtmlServido,
    numero: &str,
    funcao: &str,
) -> Result<usize, FalhaLeitura> {
    let dom = arvore(html);
    let linha = linha_do_bloco(&dom, numero)?;
    let prefixo = format!("{funcao}(");
    let simples = format!("{funcao}('{numero}')");
    let simples_sc = format!("{funcao}('{numero}');");
    let duplas = format!("{funcao}(\"{numero}\")");
    let duplas_sc = format!("{funcao}(\"{numero}\");");
    let mut outras = false;
    let mut exatas = 0usize;
    for a in linha.elementos("a") {
        let Some(onclick) = a.atributo("onclick") else {
            continue;
        };
        let t = onclick.trim();
        if !t.contains(&prefixo) {
            continue;
        }
        if t == simples || t == simples_sc || t == duplas || t == duplas_sc {
            exatas += 1;
        } else {
            outras = true;
        }
    }
    if outras {
        return Err(FalhaLeitura::HtmlDeBlocosInvalido);
    }
    Ok(exatas)
}

pub(super) fn exigir_oferta_inline(
    html: &HtmlServido,
    numero: &str,
    acao: AcaoDoSei,
) -> Result<String, FalhaLeitura> {
    let funcao = funcao_inline(acao).ok_or(FalhaLeitura::NaoConfirmado)?;
    if contar_ofertas_na_linha(html, numero, funcao)? != 1 {
        return Err(FalhaLeitura::NaoConfirmado);
    }
    let dom = arvore(html);
    let href =
        crate::tela_html::javascript::url_da_acao_individual_inline(&dom, "frmBlocoLista", funcao)
            .ok_or(FalhaLeitura::NaoConfirmado)?;
    let (_, query) = href.split_once('?').ok_or(FalhaLeitura::NaoConfirmado)?;
    let consulta = ConsultaDoControlador::ler(query).map_err(|_| FalhaLeitura::NaoConfirmado)?;
    if !href.starts_with("controlador.php?") || consulta.acao() != Ok(acao.como_na_url()) {
        return Err(FalhaLeitura::NaoConfirmado);
    }
    Ok(href)
}

fn efeito_da_acao(acao: AcaoDoSei) -> Result<EfeitoAvaliado, FalhaLeitura> {
    use crate::formulario_web::EstadoDoProcesso;
    let o_que = match acao {
        AcaoDoSei::BlocoDisponibilizar => EstadoDoProcesso::BlocoDisponibilizado,
        AcaoDoSei::BlocoCancelarDisponibilizacao => {
            EstadoDoProcesso::DisponibilizacaoDoBlocoCancelada
        }
        AcaoDoSei::BlocoConcluir => EstadoDoProcesso::BlocoConcluido,
        AcaoDoSei::BlocoExcluir => EstadoDoProcesso::BlocoExcluido,
        AcaoDoSei::BlocoRetornar => EstadoDoProcesso::BlocoDevolvido,
        _ => return Err(FalhaLeitura::NaoConfirmado),
    };
    Ok(EfeitoAvaliado::AlteraEstadoDoProcesso { o_que })
}

pub(super) fn derivar(
    instalacao: &Instalacao,
    html: &HtmlServido,
    mime: &str,
    url_lista: &str,
    unidade: &str,
    numero: &str,
    acao: AcaoDoSei,
) -> Result<SubmissaoDerivada, FalhaLeitura> {
    if numero.is_empty() || !numero.bytes().all(|b| b.is_ascii_digit()) {
        return Err(FalhaLeitura::NaoConfirmado);
    }
    let efeito = efeito_da_acao(acao)?;
    let action_observada = exigir_oferta_inline(html, numero, acao)?;
    let dom = arvore(html);
    let form = localizar_formulario(&dom, "frmBlocoLista")?;
    for nome in ["hdnInfraItemId", "hdnInfraItensSelecionados"] {
        let mut nos = form
            .descendentes()
            .filter(|n| n.atributo("name") == Some(nome));
        let no = nos.next().ok_or(FalhaLeitura::NaoConfirmado)?;
        if nos.next().is_some()
            || no.nome() != "input"
            || no.atributo("type") != Some("hidden")
            || no.presente("disabled")
            || no.atributo("value") != Some("")
        {
            return Err(FalhaLeitura::NaoConfirmado);
        }
    }
    if form.descendentes().any(|n| {
        n.atributo("name")
            .is_some_and(|v| v.starts_with("chkInfraItem"))
            && n.presente("checked")
    }) {
        return Err(FalhaLeitura::NaoConfirmado);
    }
    const FILTRO_CAMPOS: [&str; 11] = [
        "txtPalavrasPesquisaBloco",
        "selGrupoBloco",
        "selUnidadeGeradora",
        "chkSinPrioridade",
        "chkSinRevisao",
        "chkSinComentario",
        "chkSinEstadoGerado",
        "chkSinEstadoDisponibilizado",
        "chkSinEstadoRecebido",
        "chkSinEstadoRetornado",
        "chkSinEstadoConcluido",
    ];
    let mut extras: Vec<(&'static str, String)> = Vec::new();
    for nome in FILTRO_CAMPOS {
        let Some(no) = form
            .descendentes()
            .find(|n| n.atributo("name") == Some(nome) && !n.presente("disabled"))
        else {
            continue;
        };
        if nome.starts_with("chk") {
            if no.presente("checked") {
                extras.push((nome, no.atributo("value").unwrap_or("on").to_owned()));
            }
        } else if no.nome() == "select" {
            let val = no
                .elementos("option")
                .find(|o| o.presente("selected") && !o.presente("disabled"))
                .and_then(|o| o.atributo("value"))
                .unwrap_or("")
                .to_owned();
            extras.push((nome, val));
        } else {
            extras.push((nome, no.atributo("value").unwrap_or("").to_owned()));
        }
    }
    let codificacao = codificacao_da_tela(mime).ok_or(FalhaLeitura::HtmlDeBlocosInvalido)?;
    let tela = TelaServida {
        url: url_lista,
        html,
        codificacao,
    };
    let operacao = OperacaoDeFormulario {
        acao,
        formulario: "frmBlocoLista",
        envio: EnvioDoFormulario::SubmitPorScript,
        campos_ocultos_exigidos: &["hdnInfraItemId", "hdnInfraItensSelecionados"],
        campos_ocultos_reescritos: &["hdnInfraItemId"],
        campos_usuario: &FILTRO_CAMPOS,
        resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
        unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
        efeito,
    };
    let mut campos: Vec<(&str, &str)> = vec![("hdnInfraItemId", numero)];
    for (k, v) in &extras {
        campos.push((*k, v.as_str()));
    }
    Ok(derivar_submissao_com_action(
        &operacao,
        instalacao,
        &tela,
        Some(unidade),
        &campos,
        Some(&action_observada),
    )?)
}

pub(super) fn aceite_lista(
    localizacao: Option<&str>,
    url_envio: &str,
    instalacao: &Instalacao,
    acao_origem: AcaoDoSei,
) -> bool {
    aceite_lista_tipado(
        localizacao,
        url_envio,
        instalacao,
        acao_origem,
        TipoBloco::Assinatura,
    )
}

pub(super) fn aceite_lista_tipado(
    localizacao: Option<&str>,
    url_envio: &str,
    instalacao: &Instalacao,
    acao_origem: AcaoDoSei,
    tipo: TipoBloco,
) -> bool {
    let Some(local) = localizacao else {
        return false;
    };
    let sem_frag = local.split('#').next().unwrap_or(local);
    let Some(query) = sem_frag.split_once('?').map(|(_, q)| q) else {
        return false;
    };
    let base_ok = if sem_frag.starts_with("controlador.php?") {
        url_envio.starts_with(&format!("{}/controlador.php?", instalacao.url_base()))
    } else if let Some(u) = UrlHttps::interpretar(sem_frag) {
        u.host == instalacao.host() && u.caminho.ends_with("/controlador.php")
    } else {
        false
    };
    if !base_ok {
        return false;
    }
    ConsultaDoControlador::ler(query).is_ok_and(|c| {
        c.acao() == Ok(tipo.acao().como_na_url())
            && c.acao_de_origem() == Ok(acao_origem.como_na_url())
    })
}
