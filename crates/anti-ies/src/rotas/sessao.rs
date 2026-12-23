//! Classifica as rotas AJAX e aplica a sessão sintética antes do despacho.
use crate::{Estado, Resposta, eh_controlador_sei, parametro_unico, pesquisa_documento};
use iesei::acesso_sessao::{self, AcessoSessao};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum RotaAjax {
    Pesquisa,
    Contato,
    AcessoExterno(&'static str),
    Hipotese,
    Assunto,
    Interessado,
    Bloco,
    Grupo,
    TextoPadrao,
    AssinaturaExterna,
}

impl RotaAjax {
    /// Classifica a rota AJAX na mesma precedência usada pelo despachante.
    pub(super) fn identificar(alvo: &str) -> Option<Self> {
        if pesquisa_documento::avancada::eh_autocomplete(alvo) {
            return Some(Self::Pesquisa);
        }
        let acao = parametro_unico(alvo, "acao_ajax")?;
        match acao {
            "contato_auto_completar_pesquisa" => Some(Self::Contato),
            acao if acao == crate::processo_acessos_externos::liberacao::AUTOCOMPLETE => Some(
                Self::AcessoExterno(crate::processo_acessos_externos::liberacao::AUTOCOMPLETE),
            ),
            acao if acao == crate::processo_acessos_externos::liberacao::COMPLEMENTO => Some(
                Self::AcessoExterno(crate::processo_acessos_externos::liberacao::COMPLEMENTO),
            ),
            "hipotese_legal_select_nome_base_legal" => Some(Self::Hipotese),
            "assunto_auto_completar_RI1223" => Some(Self::Assunto),
            "contato_auto_completar_contexto_RI1225" => Some(Self::Interessado),
            "unidade_auto_completar_outras" => Some(Self::Bloco),
            "unidade_auto_completar_envio_processo"
                if matches!(
                    parametro_unico(alvo, "acao_origem"),
                    Some("grupo_unidade_cadastrar" | "grupo_unidade_alterar")
                ) =>
            {
                Some(Self::Grupo)
            }
            "texto_padrao_auto_completar" => Some(Self::TextoPadrao),
            acao if acao == crate::assinaturas_externas::AUTOCOMPLETE => {
                Some(Self::AssinaturaExterna)
            }
            _ => None,
        }
    }

    /// A recusa vale também para uploads, antes de interpretar o corpo.
    pub(super) fn recusa_sessao(
        ajax: Option<Self>,
        alvo: &str,
        banco: &Connection,
        instalacao: &Instalacao,
        cenario: &str,
    ) -> Option<Resposta> {
        let caminho = alvo.split_once('?').map_or(alvo, |(c, _)| c);
        let exige_sessao = eh_controlador_sei(alvo)
            || caminho.ends_with("/controlador_ajax.php")
            || caminho.ends_with("/editor/editor_processar.php")
            || parametro_unico(alvo, "acao_ajax").is_some()
            || parametro_unico(alvo, "acao") == Some("editor_salvar")
            || ajax.is_some();
        if !exige_sessao {
            return None;
        }
        match acesso_sessao::consultar(banco, instalacao, cenario) {
            Ok(AcessoSessao::Permitido) => None,
            Ok(AcessoSessao::Recusado) => Some(Resposta::nova(Estado::AcessoNegado)),
            Err(_) => Some(Resposta::nova(Estado::DadosInsuficientes)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sessao_recusada_prevalece_sobre_processo_excluido_e_bloqueia_rotas_ajax_e_editor() {
        let banco = Connection::open_in_memory().unwrap();
        iesei::banco_cassettes::iniciar(&banco).unwrap();
        let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let cenario = "teste-sessao";
        acesso_sessao::bloquear(&banco, &instalacao, cenario).unwrap();
        banco
            .execute(
                "INSERT INTO processo_excluido (origem, cenario, id_procedimento, nup, unidade)
                 VALUES (?1, ?2, '10', '00001.000001/2026-01', 'TESTE')",
                rusqlite::params![instalacao.url_base(), cenario],
            )
            .unwrap();

        let excluido = crate::rotas::responder(
            "GET",
            "/sei/controlador.php?acao=procedimento_trabalhar&id_procedimento=10",
            b"",
            &banco,
            &instalacao,
            cenario,
        );
        assert_eq!(excluido.estado, Estado::AcessoNegado);

        for (metodo, alvo) in [
            (
                "POST",
                "/sei/editor/editor_processar.php?acao=editor_salvar&id_documento=1",
            ),
            (
                "POST",
                "/sei/controlador_ajax.php?acao_ajax=unidade_auto_completar_envio_processo",
            ),
            (
                "POST",
                "/sei/controlador_ajax.php?acao_ajax=procedimento_anexacao_verificar",
            ),
            (
                "POST",
                "/sei/controlador_ajax.php?acao_ajax=protocolo_RI1023",
            ),
            (
                "POST",
                "/sei/controlador_ajax.php?acao_ajax=documento_verificar_assinatura",
            ),
        ] {
            let resposta = crate::rotas::responder(metodo, alvo, b"", &banco, &instalacao, cenario);
            assert_eq!(resposta.estado, Estado::AcessoNegado, "{alvo}");
        }

        let saude = crate::rotas::responder(
            "GET",
            "/__anti_ies/health",
            b"",
            &banco,
            &instalacao,
            cenario,
        );
        assert_eq!(saude.estado, Estado::Ok);
    }
}
