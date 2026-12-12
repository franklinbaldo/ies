//! Apoio compartilhado para ações de linha e escopo da lista de assinatura.
use super::FalhaLeitura;
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco::{self, ListaComLinks};
use crate::consulta_do_controlador::{ConsultaDoControlador, menciona_acao};
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    consulta_do_controlador, derivar_submissao_com_action,
};
use crate::instalacao::Instalacao;
use crate::tela_html::javascript::url_da_acao_individual_inline;
use crate::tela_html::{HtmlServido, arvore};

const ESTADOS_DO_FILTRO: [&str; 5] = [
    "chkSinEstadoGerado",
    "chkSinEstadoDisponibilizado",
    "chkSinEstadoRecebido",
    "chkSinEstadoRetornado",
    "chkSinEstadoConcluido",
];

/// Confere os filtros não-estado da lista (`selGrupoBloco`, `selUnidadeGeradora`,
/// `txtPalavrasPesquisaBloco`, `hdnMeusBlocos`, sinalizações) e a presença
/// dos cinco checkboxes de estado, sem exigir que todos estejam marcados.
pub(super) fn escopo_base_lista_assinatura(html: &HtmlServido) -> bool {
    let dom = arvore(html);
    let mut forms = dom.com_id("frmBlocoLista");
    let Some(form) = forms.next() else {
        return false;
    };
    if form.nome() != "form" || forms.next().is_some() {
        return false;
    }
    let controle = |nome: &str| {
        let mut nos = form
            .descendentes()
            .filter(|no| no.atributo("name") == Some(nome));
        let no = nos.next()?;
        (nos.next().is_none() && !no.presente("disabled")).then_some(no)
    };
    let select_vazio = |nome: &str| {
        controle(nome).is_some_and(|no| {
            if no.nome() != "select" || no.presente("multiple") {
                return false;
            }
            let mut selecionadas = no.elementos("option").filter(|o| o.presente("selected"));
            selecionadas
                .next()
                .is_some_and(|o| o.atributo("value") == Some("") && !o.presente("disabled"))
                && selecionadas.next().is_none()
        })
    };
    let valor = |nome: &str, esperado: &str| {
        controle(nome).is_some_and(|no| {
            no.nome() == "input"
                && no.atributo("type") != Some("checkbox")
                && no.atributo("value") == Some(esperado)
        })
    };
    select_vazio("selGrupoBloco")
        && select_vazio("selUnidadeGeradora")
        && valor("txtPalavrasPesquisaBloco", "")
        && valor("hdnMeusBlocos", "T")
        && ["chkSinPrioridade", "chkSinRevisao", "chkSinComentario"]
            .into_iter()
            .all(|nome| {
                controle(nome).is_some_and(|no| {
                    no.nome() == "input"
                        && no.atributo("type") == Some("checkbox")
                        && !no.presente("checked")
                })
            })
        && ESTADOS_DO_FILTRO.into_iter().all(|nome| {
            controle(nome)
                .is_some_and(|no| no.nome() == "input" && no.atributo("type") == Some("checkbox"))
        })
}

pub(super) fn estados_marcados(html: &HtmlServido) -> Vec<(&'static str, &'static str)> {
    let dom = arvore(html);
    let Some(form) = dom.com_id("frmBlocoLista").next() else {
        return Vec::new();
    };
    ESTADOS_DO_FILTRO
        .into_iter()
        .filter_map(|nome| {
            let no = form
                .descendentes()
                .find(|no| no.atributo("name") == Some(nome))?;
            no.presente("checked").then_some((
                nome,
                if no.atributo("value") == Some("") {
                    ""
                } else {
                    "on"
                },
            ))
        })
        .collect()
}

pub(super) struct AcaoLinhaSpec {
    pub(super) funcao_js: &'static str,
    pub(super) real: AcaoDoSei,
    pub(super) sintetica: AcaoDoSei,
}

pub(super) fn resolver_acao_linha(
    html: &HtmlServido,
    lista: &ListaComLinks,
    instalacao: &Instalacao,
    url_lista: &str,
    numero: &str,
    spec: AcaoLinhaSpec,
) -> Option<(AcaoDoSei, String)> {
    let detalhe = lista.href_do_bloco(numero).ok()?;
    let dom = arvore(html);
    let tabela = dom.com_id("tblBlocos").next()?;
    let mut linhas = tabela.elementos("tr").filter(|linha| {
        linha
            .elementos("a")
            .any(|a| a.atributo("href") == Some(detalhe))
    });
    let linha = linhas.next()?;
    if linhas.next().is_some() {
        return None;
    }
    let mut ofertas = linha.elementos("a").filter(|a| {
        a.atributo("onclick")
            .is_some_and(|v| v.contains(spec.funcao_js))
    });
    let oferta = ofertas.next()?;
    let esperado = format!("{}('{numero}');", spec.funcao_js);
    if oferta.atributo("onclick") != Some(esperado.as_str()) || ofertas.next().is_some() {
        return None;
    }
    if let Some(href) = oferta.atributo("href") {
        bloco::resolver_link(instalacao, url_lista, href, spec.sintetica, None).ok()?;
        return Some((spec.sintetica, href.to_owned()));
    }
    let inline = url_da_acao_individual_inline(&dom, "frmBlocoLista", spec.funcao_js)?;
    bloco::resolver_link(instalacao, url_lista, &inline, spec.real, None).ok()?;
    Some((spec.real, inline))
}

pub(super) fn ausencia_acao_linha(
    html: &HtmlServido,
    lista: &ListaComLinks,
    numero: &str,
    funcao_js: &str,
    acao_real: AcaoDoSei,
    acao_sintetica: AcaoDoSei,
) -> bool {
    let Ok(detalhe) = lista.href_do_bloco(numero) else {
        return false;
    };
    let dom = arvore(html);
    let Some(tabela) = dom.com_id("tblBlocos").next() else {
        return false;
    };
    let mut linhas = tabela.elementos("tr").filter(|linha| {
        linha
            .elementos("a")
            .any(|a| a.atributo("href") == Some(detalhe))
    });
    let Some(linha) = linhas.next() else {
        return false;
    };
    if linhas.next().is_some() {
        return false;
    }
    !linha.elementos("a").any(|a| {
        a.atributo("onclick").is_some_and(|v| v.contains(funcao_js))
            || a.atributo("href")
                .is_some_and(|h| menciona_acao(h, acao_real) || menciona_acao(h, acao_sintetica))
    })
}

pub(super) fn derivar_post_acao_lista(
    acao: AcaoDoSei,
    efeito: EstadoDoProcesso,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    numero: &str,
    action_observada: &str,
) -> anyhow::Result<SubmissaoDerivada> {
    anyhow::ensure!(
        !numero.is_empty() && numero.bytes().all(|b| b.is_ascii_digit()),
        FalhaLeitura::NaoConfirmado
    );
    anyhow::ensure!(
        escopo_base_lista_assinatura(tela.html),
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
            "chkSinEstadoConcluido",
        ],
        resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
        unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
        efeito: EfeitoAvaliado::AlteraEstadoDoProcesso { o_que: efeito },
    };
    let mut campos = vec![
        ("hdnInfraItemId", numero),
        ("txtPalavrasPesquisaBloco", ""),
        ("selGrupoBloco", ""),
        ("selUnidadeGeradora", ""),
    ];
    campos.extend(estados_marcados(tela.html));
    let s = derivar_submissao_com_action(
        &operacao,
        instalacao,
        tela,
        Some(unidade),
        &campos,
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

pub(super) fn location_lista_assinatura_ok(
    location: Option<&str>,
    envio: &str,
    acao_origem: AcaoDoSei,
) -> bool {
    let Some(q) = location.and_then(|l| consulta_do_controlador(l, envio)) else {
        return false;
    };
    ConsultaDoControlador::ler(q).is_ok_and(|pares| {
        pares.sem_chaves_repetidas()
            && pares.acao() == Ok(AcaoDoSei::BlocoAssinaturaListar.como_na_url())
            && pares.acao_de_origem() == Ok(acao_origem.como_na_url())
    })
}

pub(super) struct ListaAssinaturaTela {
    pub(super) url: String,
    pub(super) html: HtmlServido,
    pub(super) codificacao: crate::formulario_web::CodificacaoDaTela,
    pub(super) lista: ListaComLinks,
    pub(super) filtrada: bool,
}

pub(super) fn abrir_lista_assinatura_para_alvo<V: super::EnvioDoControle>(
    abertura: &mut super::abertura::Abertura<'_, '_, V>,
    unidade_esperada: Option<&str>,
    numero: &str,
) -> anyhow::Result<(String, Instalacao, ListaAssinaturaTela)> {
    let (unidade, aberta) =
        abertura.lista(crate::bloco::TipoBloco::Assinatura, unidade_esperada)?;
    let tela = aberta.tela;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&tela.mime)
        .ok_or(FalhaLeitura::NaoConfirmado)?;
    let dom = arvore(&tela.html);
    let publicada = crate::controle_contexto::unidade_html(&dom).map_err(FalhaLeitura::from)?;
    anyhow::ensure!(
        publicada.as_deref().is_none_or(|u| u == unidade),
        FalhaLeitura::UnidadeInesperada
    );
    if aberta.lista.lista.itens.iter().any(|b| b.numero == numero) {
        return Ok((
            unidade,
            tela.instalacao,
            ListaAssinaturaTela {
                url: tela.url,
                html: tela.html,
                codificacao,
                lista: aberta.lista,
                filtrada: false,
            },
        ));
    }
    let filtro = super::concluir::filtro::derivar_filtro(
        &tela.instalacao,
        &TelaServida {
            url: &tela.url,
            html: &tela.html,
            codificacao,
        },
        &unidade,
    )?;
    let url_filtro = filtro.url().to_owned();
    let resposta =
        crate::formulario_web::enviar_submissao_via(filtro, abertura.sessao.cookie(), |s, c| {
            abertura.envio.post(s, c)
        })?;
    let crate::formulario_web::RespostaDoEnvio::Html(filtrada) = resposta else {
        return Err(FalhaLeitura::NaoConfirmado.into());
    };
    let dom_f = arvore(&filtrada);
    let publicada_f = crate::controle_contexto::unidade_html(&dom_f).map_err(FalhaLeitura::from)?;
    anyhow::ensure!(
        publicada_f.as_deref().is_none_or(|u| u == unidade),
        FalhaLeitura::UnidadeInesperada
    );
    let lista_filtrada = bloco::ler_lista(&filtrada, crate::bloco::TipoBloco::Assinatura)?;
    Ok((
        unidade,
        tela.instalacao,
        ListaAssinaturaTela {
            url: url_filtro,
            html: filtrada,
            codificacao,
            lista: lista_filtrada,
            filtrada: true,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bloco::{self, TipoBloco};

    const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    #[test]
    fn resolve_acoes_inline_no_perfil_real_pen1() {
        let html = HtmlServido::de_teste(&format!(
            r#"<script type="text/javascript">
function acaoDisponibilizar(id){{
  //if (confirm("Confirma disponibilização do bloco \""+id+"\" para assinatura?")){{
    document.getElementById('hdnInfraItemId').value=id;
    document.getElementById('frmBlocoLista').action='controlador.php?acao=bloco_disponibilizar&acao_origem=bloco_assinatura_listar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={HASH}';
    document.getElementById('frmBlocoLista').submit();
  //}}
}}
function acaoExcluir(id){{
  if (confirm("Confirma exclusão do Bloco \""+id+"\"?")){{
    document.getElementById('hdnInfraItemId').value=id;
    document.getElementById('frmBlocoLista').action='controlador.php?acao=bloco_excluir&acao_origem=bloco_assinatura_listar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={HASH}';
    document.getElementById('frmBlocoLista').submit();
  }}
}}
</script>
<form id="frmBlocoLista" method="post" action="controlador.php?acao=bloco_assinatura_listar&infra_hash={HASH}">
<select name="selGrupoBloco"><option value="" selected="selected">Todos</option></select>
<select name="selUnidadeGeradora"><option value="" selected="selected">Todas</option></select>
<input type="text" name="txtPalavrasPesquisaBloco" value="">
<input type="hidden" name="hdnMeusBlocos" value="T">
<input type="hidden" name="hdnInfraItemId" value="">
<input type="hidden" name="hdnInfraItensSelecionados" value="">
<input type="checkbox" name="chkSinPrioridade">
<input type="checkbox" name="chkSinRevisao">
<input type="checkbox" name="chkSinComentario">
<input type="checkbox" name="chkSinEstadoGerado" checked="checked">
<input type="checkbox" name="chkSinEstadoDisponibilizado">
<input type="checkbox" name="chkSinEstadoRecebido">
<input type="checkbox" name="chkSinEstadoRetornado" checked="checked">
<input type="checkbox" name="chkSinEstadoConcluido">
<table id="tblBlocos"><caption>Lista de Blocos (1 registros):</caption>
<tr><th>Número</th><th>Estado</th><th>Descrição</th><th>Ações</th></tr>
<tr><td><a href="controlador.php?acao=rel_bloco_protocolo_listar&amp;id_bloco=67&amp;infra_hash={HASH}">67</a></td><td>Gerado</td><td>Teste</td><td><a onclick="acaoDisponibilizar('67');">D</a><a onclick="acaoExcluir('67');">X</a></td></tr>
</table></form>"#
        ));
        let inst = Instalacao::interpretar("https://sei.pen.gov.br/sei").unwrap();
        let url = "https://sei.pen.gov.br/sei/controlador.php?acao=bloco_assinatura_listar";
        let lista = bloco::ler_lista(&html, TipoBloco::Assinatura).unwrap();
        let (acao_d, act_d) = resolver_acao_linha(
            &html,
            &lista,
            &inst,
            url,
            "67",
            AcaoLinhaSpec {
                funcao_js: "acaoDisponibilizar",
                real: AcaoDoSei::BlocoDisponibilizar,
                sintetica: AcaoDoSei::BlocoAssinaturaDisponibilizarSintetico,
            },
        )
        .unwrap();
        assert_eq!(acao_d, AcaoDoSei::BlocoDisponibilizar);
        assert!(act_d.contains("acao=bloco_disponibilizar"));
        let (acao_x, act_x) = resolver_acao_linha(
            &html,
            &lista,
            &inst,
            url,
            "67",
            AcaoLinhaSpec {
                funcao_js: "acaoExcluir",
                real: AcaoDoSei::BlocoExcluir,
                sintetica: AcaoDoSei::BlocoAssinaturaExcluirSintetico,
            },
        )
        .unwrap();
        assert_eq!(acao_x, AcaoDoSei::BlocoExcluir);
        let sub = derivar_post_acao_lista(
            acao_x,
            EstadoDoProcesso::BlocoExcluido,
            &inst,
            &TelaServida {
                url,
                html: &html,
                codificacao: crate::formulario_web::CodificacaoDaTela::Iso88591,
            },
            "TESTE",
            "67",
            &act_x,
        )
        .unwrap();
        assert!(
            sub.nomes_dos_campos()
                .contains(&"hdnInfraItemId".to_owned())
        );
        assert!(
            sub.nomes_dos_campos()
                .contains(&"chkSinEstadoGerado".to_owned())
        );
        assert!(
            !sub.nomes_dos_campos()
                .contains(&"chkSinEstadoDisponibilizado".to_owned())
        );
    }
}
