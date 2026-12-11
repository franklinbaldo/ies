//! Classifica as rotas AJAX e aplica a sessão sintética antes do despacho.
use crate::{Estado, Resposta, eh_controlador_sei, parametro_unico, pesquisa_documento};
use iesei::acesso_sessao::{self, AcessoSessao};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;

pub(super) struct RotaAjax {
    pub(super) grupo: bool,
    pub(super) contato: bool,
    pub(super) pesquisa: bool,
    pub(super) bloco: bool,
    pub(super) interessado: bool,
    pub(super) assunto: bool,
    pub(super) hipotese: bool,
    pub(super) texto_padrao: bool,
    pub(super) acesso_externo: Option<&'static str>,
    pub(super) assinatura_externa: bool,
}

fn eh_arquivo_sei(caminho: &str, arquivo: &str) -> bool {
    caminho == arquivo
        || caminho
            .strip_suffix(arquivo)
            .is_some_and(|prefixo| prefixo.ends_with('/'))
}

impl RotaAjax {
    pub(super) fn identificar(alvo: &str) -> Self {
        let acao = parametro_unico(alvo, "acao_ajax");
        Self {
            grupo: acao == Some("unidade_auto_completar_envio_processo")
                && matches!(
                    parametro_unico(alvo, "acao_origem"),
                    Some("grupo_unidade_cadastrar" | "grupo_unidade_alterar")
                ),
            contato: acao == Some("contato_auto_completar_pesquisa"),
            pesquisa: pesquisa_documento::avancada::eh_autocomplete(alvo),
            bloco: acao == Some("unidade_auto_completar_outras"),
            interessado: acao == Some("contato_auto_completar_contexto_RI1225"),
            assunto: acao == Some("assunto_auto_completar_RI1223"),
            hipotese: acao == Some("hipotese_legal_select_nome_base_legal"),
            texto_padrao: acao == Some("texto_padrao_auto_completar"),
            assinatura_externa: acao == Some(crate::assinaturas_externas::AUTOCOMPLETE),
            acesso_externo: match acao {
                Some(crate::processo_acessos_externos::liberacao::AUTOCOMPLETE) => {
                    Some(crate::processo_acessos_externos::liberacao::AUTOCOMPLETE)
                }
                Some(crate::processo_acessos_externos::liberacao::COMPLEMENTO) => {
                    Some(crate::processo_acessos_externos::liberacao::COMPLEMENTO)
                }
                _ => None,
            },
        }
    }

    /// A recusa vale também para uploads, antes de interpretar o corpo.
    pub(super) fn recusa_sessao(
        &self,
        alvo: &str,
        banco: &Connection,
        instalacao: &Instalacao,
        cenario: &str,
    ) -> Option<Resposta> {
        let caminho = alvo.split_once('?').map_or(alvo, |(c, _)| c);
        let exige_sessao = eh_controlador_sei(alvo)
            || eh_arquivo_sei(caminho, "controlador.php")
            || eh_arquivo_sei(caminho, "controlador_ajax.php")
            || eh_arquivo_sei(caminho, "editor/editor_processar.php")
            || parametro_unico(alvo, "acao_ajax").is_some()
            || parametro_unico(alvo, "acao") == Some("editor_salvar")
            || self.pesquisa
            || self.bloco
            || self.contato
            || self.grupo
            || self.interessado
            || self.assunto
            || self.hipotese
            || self.texto_padrao
            || self.acesso_externo.is_some()
            || self.assinatura_externa;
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

#[cfg(test)]
mod trava_sessao;
