//! Paginação Infra na leitura de comentários de um documento (`frmComentarioLista`).
use super::{
    FalhaDaLeituraDosComentarios, LeituraDosComentarios, ler_pagina_documental,
};
use crate::acao_do_sei::AcaoDoSei;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDeSessao, OperacaoDeFormulario,
    ResultadoDoEnvio,
};
use crate::instalacao::Instalacao;
use crate::paginacao_infra::{AlcanceDaLista, PAGINA_ATUAL, TelaPaginavel, coletar_alcance};
use crate::processo_comentarios::ComentarioLido;
use crate::processo_concluir::escrita::Contador;
use crate::processo_obter::EnvioDoProcesso;
use crate::transporte::sessao::CookieDaSessao;
use crate::visao_do_controle::EnvioDoControle;

fn operacao_paginacao() -> OperacaoDeFormulario {
    OperacaoDeFormulario {
        acao: AcaoDoSei::ComentarioListar,
        formulario: "frmComentarioLista",
        envio: EnvioDoFormulario::SubmitPorScript,
        campos_ocultos_exigidos: &[PAGINA_ATUAL],
        campos_ocultos_reescritos: &[PAGINA_ATUAL],
        campos_usuario: &["selInfraPaginacaoSuperior", "selInfraPaginacaoInferior"],
        resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
        unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
        efeito: EfeitoAvaliado::AlteraEstadoDaSessao {
            o_que: EstadoDeSessao::PaginaOuFiltroLembrado,
        },
    }
}

pub(super) fn aplicar_alcance<V: EnvioDoProcesso>(
    leitura: &mut LeituraDosComentarios,
    instalacao: &Instalacao,
    cookie: &CookieDaSessao,
    unidade_sigla: Option<&str>,
    alcance: AlcanceDaLista,
    rede: &mut Contador<'_, V>,
) -> Result<(), FalhaDaLeituraDosComentarios> {
    let (Some(html), Some(mime)) = (leitura.html.take(), leitura.mime.take()) else {
        match alcance {
            AlcanceDaLista::Pagina(p) if p > 1 => {
                return Err(FalhaDaLeituraDosComentarios::Outra(
                    "PaginaSolicitadaNaoOferecida".to_owned(),
                ));
            }
            AlcanceDaLista::Pagina(1) => leitura.pagina_atual = Some(1),
            _ => {}
        }
        leitura.lista_completa = true;
        return Ok(());
    };
    let operacao = operacao_paginacao();
    let id_procedimento = leitura.id_procedimento.clone();
    let relacao = leitura.relacao.clone();
    let itens_iniciais = std::mem::take(&mut leitura.lista.itens);
    let coleta = coletar_alcance(
        &operacao,
        instalacao,
        cookie,
        unidade_sigla.unwrap_or(""),
        alcance,
        TelaPaginavel {
            url: leitura.url_lista.clone(),
            mime,
            html,
        },
        leitura.legenda,
        itens_iniciais,
        |h| {
            let pagina = ler_pagina_documental(instalacao, h, &id_procedimento, &relacao)?;
            Ok((pagina.legenda, pagina.itens))
        },
        |envio, ck| rede.post(envio, ck),
        Some(|c: &ComentarioLido| c.id.as_str()),
    )
    .map_err(|erro| {
        if let Some(transporte) = erro.downcast_ref::<crate::transporte::FalhaTransporte>() {
            FalhaDaLeituraDosComentarios::Transporte(transporte.clone())
        } else {
            FalhaDaLeituraDosComentarios::Outra(erro.to_string())
        }
    })?;
    leitura.lista_completa = match (&coleta.faixa_observada, alcance) {
        (None, _) | (_, AlcanceDaLista::Todas) => true,
        (Some(faixa), _) => faixa.inicio == 1 && faixa.fim == coleta.total_declarado,
    };
    leitura.lista.total_declarado = coleta.total_declarado;
    leitura.lista.itens = coleta.itens;
    leitura.faixa_observada = coleta.faixa_observada;
    leitura.pagina_atual = coleta.pagina_atual;
    leitura.requisicoes = rede.feitas();
    Ok(())
}
