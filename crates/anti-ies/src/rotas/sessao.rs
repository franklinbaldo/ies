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
        let exige_sessao = eh_controlador_sei(alvo)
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
