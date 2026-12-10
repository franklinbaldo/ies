use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::{Alvo, contexto_menu};
use crate::consulta_do_controlador::id_decimal;
use crate::tela_html::HtmlServido;

pub(super) fn colher(alvo: &Alvo<'_>, unidade: &str, nome: &str, html: &HtmlServido) {
    let (indice, instalacao) = (alvo.indice, &alvo.instalacao);
    let controle = &alvo.url_do_controle;
    let menus = [
        (
            AcaoDoSei::InfraTrocarUnidade,
            crate::unidade_trocar::link_da_troca(instalacao, controle, html).ok(),
        ),
        (
            AcaoDoSei::GerarEstatisticasDesempenho,
            crate::unidade_desempenho::link_do_menu(instalacao, html).ok(),
        ),
        (
            AcaoDoSei::GerarEstatisticasUnidade,
            crate::unidade_acervo::link_para_indice(instalacao, html),
        ),
        (
            AcaoDoSei::TextoPadraoInternoListar,
            crate::unidade_textos_padrao::link(instalacao, html, unidade).ok(),
        ),
        (
            AcaoDoSei::GrupoContatoListar,
            crate::unidade_grupos_contatos::link_para_indice(instalacao, controle, html),
        ),
        (
            AcaoDoSei::GrupoEmailListar,
            crate::unidade_lupa::destino(
                html,
                controle,
                &instalacao.url_base(),
                AcaoDoSei::GrupoEmailListar,
            )
            .ok(),
        ),
        (
            AcaoDoSei::PainelControleVisualizar,
            crate::unidade_painel::link(instalacao, controle, html).ok(),
        ),
        (
            AcaoDoSei::GrupoUnidadeListar,
            crate::unidade_lupa::destino(
                html,
                controle,
                &instalacao.url_base(),
                AcaoDoSei::GrupoUnidadeListar,
            )
            .ok(),
        ),
        (
            AcaoDoSei::LixeiraListar,
            crate::unidade_lixeira::link(instalacao, html, unidade).ok(),
        ),
        (
            AcaoDoSei::ProcedimentoSobrestadoListar,
            crate::unidade_sobrestados::link_para_indice(instalacao, controle, html),
        ),
        (
            AcaoDoSei::AcompanhamentoListar,
            crate::cli_unidade_aux::link_para_acompanhamentos(instalacao, controle, html),
        ),
        (
            AcaoDoSei::MarcadorListar,
            crate::marcadores_unidade_cli::link_para_indice(html, controle, instalacao),
        ),
        (
            AcaoDoSei::ControlePrazoListar,
            crate::processo_prazo_cli::link_da_lista(html, &instalacao.url_base()).ok(),
        ),
        (
            AcaoDoSei::ProcedimentoEscolherTipo,
            crate::processo_criar_menu::link_de_iniciar(instalacao, controle, html).ok(),
        ),
        (
            AcaoDoSei::BaseConhecimentoPesquisar,
            crate::base_conhecimento_cli::link_para_colheita(instalacao, html),
        ),
        (
            AcaoDoSei::InfraAcessoUsuarioListar,
            crate::unidade_lupa::destino(
                html,
                controle,
                &instalacao.url_base(),
                AcaoDoSei::InfraAcessoUsuarioListar,
            )
            .ok(),
        ),
    ];
    if let Ok(sistema) = id_decimal(controle, "infra_sistema") {
        let blocos = crate::bloco::TipoBloco::TODOS.map(|tipo| {
            (
                tipo.acao(),
                crate::bloco::link_do_menu(instalacao, controle, html, tipo).ok(),
            )
        });
        for (acao, url) in menus.into_iter().chain(blocos) {
            if let Some(url) = url
                && contexto_menu::serve_a_unidade(&url, sistema, unidade, acao)
            {
                // Uma sigla fora dos limites da chave só impede o atalho.
                let _ = indice.registrar_link(instalacao, alvo.chave(unidade, acao, nome), &url);
            }
        }
    }
}
