//! Navegação adicional na lista de comentários: visão `Ver todos` (`T`) e paginação Infra.
use super::{ErroProcessoComentarios, Resultado};
use crate::acao_do_sei::AcaoDoSei;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDeSessao, OperacaoDeFormulario,
    RespostaDoEnvio, TelaServida, derivar_submissao, enviar_submissao_via, localizar_formulario,
};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::paginacao_infra::{AlcanceDaLista, PAGINA_ATUAL, TelaPaginavel, coletar_alcance};
use crate::processo::NumeroProcesso;
use crate::processo_comentarios::{
    ComentarioLido, ErroComentarios, VisaoDosComentarios, ler_pagina_da_lista,
};
use crate::processo_concluir::escrita::Contador;
use crate::processo_obter::EnvioDoProcesso;
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::sessao::CookieDaSessao;
use crate::visao_do_controle::EnvioDoControle;

#[derive(Clone, Copy, Debug)]
pub(crate) struct OpcoesDeComentarios {
    pub(crate) todos: bool,
    pub(crate) alcance: AlcanceDaLista,
}

impl Default for OpcoesDeComentarios {
    fn default() -> Self {
        Self {
            todos: false,
            alcance: AlcanceDaLista::Padrao,
        }
    }
}

fn alternar_para_todos_oferecido(html: &HtmlServido) -> bool {
    let dom = arvore(html);
    let Ok(form) = localizar_formulario(&dom, "frmComentarioLista") else {
        return false;
    };
    form.com_id("ancVisualizacao").any(|no| {
        no.nome() == "a"
            && no.atributo("onclick").is_some_and(|valor| {
                valor
                    .chars()
                    .filter(|c| !c.is_ascii_whitespace())
                    .eq("verComentarios('T');".chars())
            })
    })
}

fn operacao_ver_todos() -> OperacaoDeFormulario {
    OperacaoDeFormulario {
        acao: AcaoDoSei::ComentarioListar,
        formulario: "frmComentarioLista",
        envio: EnvioDoFormulario::SubmitPorScript,
        campos_ocultos_exigidos: &["hdnVisualizacao"],
        campos_ocultos_reescritos: &["hdnVisualizacao"],
        campos_usuario: &[],
        resultado: crate::formulario_web::ResultadoDoEnvio::ConferidoPorLeituraPosterior,
        unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
        efeito: EfeitoAvaliado::AlteraEstadoDaSessao {
            o_que: EstadoDeSessao::PreferenciaDeVisualizacao,
        },
    }
}

fn operacao_paginacao() -> OperacaoDeFormulario {
    OperacaoDeFormulario {
        acao: AcaoDoSei::ComentarioListar,
        formulario: "frmComentarioLista",
        envio: EnvioDoFormulario::SubmitPorScript,
        campos_ocultos_exigidos: &[PAGINA_ATUAL],
        campos_ocultos_reescritos: &[PAGINA_ATUAL],
        campos_usuario: &["selInfraPaginacaoSuperior", "selInfraPaginacaoInferior"],
        resultado: crate::formulario_web::ResultadoDoEnvio::ConferidoPorLeituraPosterior,
        unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
        efeito: EfeitoAvaliado::AlteraEstadoDaSessao {
            o_que: EstadoDeSessao::PaginaOuFiltroLembrado,
        },
    }
}

pub(crate) struct ContextoDaLista<'a> {
    pub(crate) instalacao: &'a Instalacao,
    pub(crate) cookie: &'a CookieDaSessao,
    pub(crate) unidade_id: Option<&'a str>,
    pub(crate) nup: &'a NumeroProcesso,
    pub(crate) id_procedimento: String,
}

pub(crate) fn finalizar_lista<V: EnvioDoProcesso>(
    ctx: ContextoDaLista<'_>,
    opcoes: OpcoesDeComentarios,
    tela: TelaPaginavel,
    rede: &mut Contador<'_, V>,
) -> Result<Resultado, ErroProcessoComentarios> {
    let ContextoDaLista {
        instalacao,
        cookie,
        unidade_id,
        nup,
        id_procedimento,
    } = ctx;
    let TelaPaginavel {
        mut url,
        mut mime,
        mut html,
    } = tela;
    let mut pagina = ler_pagina_da_lista(&html)?;

    if opcoes.todos && pagina.visao != VisaoDosComentarios::Todos {
        if pagina.visao != VisaoDosComentarios::Processo || !alternar_para_todos_oferecido(&html) {
            return Err(ErroProcessoComentarios::VisualizacaoTodosNaoOferecida);
        }
        let codificacao = codificacao_da_tela(&mime).ok_or(ErroProcessoComentarios::Leitura(
            ErroComentarios::TelaDeComentariosNaoReconhecida,
        ))?;
        let tela = TelaServida {
            url: &url,
            html: &html,
            codificacao,
        };
        let operacao = operacao_ver_todos();
        let submissao = derivar_submissao(
            &operacao,
            instalacao,
            &tela,
            unidade_id,
            &[("hdnVisualizacao", "T")],
        )
        .map_err(|erro| ErroProcessoComentarios::Paginacao(erro.into()))?;
        url = submissao.url().to_owned();
        let resposta = enviar_submissao_via(submissao, cookie, |envio, ck| {
            mime.clear();
            let resp = rede.post(envio, ck)?;
            mime.clone_from(&resp.resposta.mime);
            Ok(resp)
        })
        .map_err(|erro| ErroProcessoComentarios::Paginacao(erro.into()))?;
        let RespostaDoEnvio::Html(nova_html) = resposta else {
            return Err(ErroProcessoComentarios::RedirecionamentoNaoComprovado);
        };
        let nova_pagina = ler_pagina_da_lista(&nova_html)?;
        if nova_pagina.visao != VisaoDosComentarios::Todos {
            return Err(ErroProcessoComentarios::VisualizacaoTodosNaoOferecida);
        }
        html = nova_html;
        pagina = nova_pagina;
    }

    let visao = pagina.visao;
    let unidade_pag = unidade_id.unwrap_or("");
    let operacao = operacao_paginacao();
    let coleta = coletar_alcance(
        &operacao,
        instalacao,
        cookie,
        unidade_pag,
        opcoes.alcance,
        TelaPaginavel { url, mime, html },
        pagina.legenda,
        pagina.itens,
        |h| {
            let lida = ler_pagina_da_lista(h)?;
            if lida.visao != visao {
                anyhow::bail!("Visão dos comentários mudou durante a paginação");
            }
            Ok((lida.legenda, lida.itens))
        },
        |envio, ck| rede.post(envio, ck),
        Some(|c: &ComentarioLido| c.id.as_str()),
    )
    .map_err(|erro| {
        if let Some(e) = erro.downcast_ref::<ErroComentarios>() {
            ErroProcessoComentarios::Leitura(e.clone())
        } else {
            ErroProcessoComentarios::Paginacao(erro)
        }
    })?;

    let lista_completa = match (&coleta.faixa_observada, opcoes.alcance) {
        (None, _) | (_, AlcanceDaLista::Todas) => true,
        (Some(faixa), _) => faixa.inicio == 1 && faixa.fim == coleta.total_declarado,
    };

    Ok(Resultado {
        numero: nup.as_str().to_owned(),
        id_procedimento,
        visao,
        itens: coleta.itens,
        total_declarado: coleta.total_declarado,
        faixa_observada: coleta.faixa_observada,
        pagina_atual: coleta.pagina_atual,
        lista_completa,
        requisicoes: rede.feitas(),
    })
}
