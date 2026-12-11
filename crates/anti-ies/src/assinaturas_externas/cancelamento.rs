//! Modal de cancelamento observado na UFRJ e transição no banco da bancada.
use super::{GERENCIAR, contexto};
use crate::processo_envio::{campo_unico, decodificar_formulario_latin1, pares};
use crate::protocolo_sintetico::INFRA_HASH;
use crate::{Estado, Resposta, escapar};
use iesei::assinaturas_externas::{self, Escopo};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;

pub(super) const ACAO: &str = "assinatura_externa_cancelar";
const PREFIXO_SINTETICO: &str = "ANTI_IES_UFRJ";

#[derive(Clone, Copy)]
struct Alvo<'a> {
    processo: &'a str,
    documento: &'a str,
    acesso: &'a str,
}

#[derive(Clone, Copy)]
enum Endereco {
    Modal,
    Formulario,
    Retorno,
}

impl<'a> Alvo<'a> {
    fn endereco(self, endereco: Endereco) -> String {
        let (acao, origem, retorno) = match endereco {
            Endereco::Modal => (
                ACAO,
                GERENCIAR,
                "&acao_retorno=assinatura_externa_gerenciar",
            ),
            Endereco::Formulario => (ACAO, ACAO, ""),
            Endereco::Retorno => (GERENCIAR, ACAO, ""),
        };
        format!(
            "controlador.php?acao={acao}&acao_origem={origem}{retorno}&arvore=1&id_procedimento={}&id_documento={}&id_acesso_externo={}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={INFRA_HASH}",
            self.processo, self.documento, self.acesso
        )
    }

    fn identificar(url: &'a str, endereco: Endereco) -> Option<Self> {
        let (caminho, consulta) = url.split_once('?')?;
        if caminho.rsplit('/').next() != Some("controlador.php") {
            return None;
        }
        let campos = pares(consulta)?;
        let decimal = |id: &&str| !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit());
        let alvo = Self {
            processo: campo_unico(&campos, "id_procedimento").filter(decimal)?,
            documento: campo_unico(&campos, "id_documento").filter(decimal)?,
            acesso: campo_unico(&campos, "id_acesso_externo").filter(decimal)?,
        };
        let url_esperada = alvo.endereco(endereco);
        let (_, consulta_esperada) = url_esperada.split_once('?')?;
        let esperado = pares(consulta_esperada)?;
        (campos.len() == esperado.len()
            && esperado
                .iter()
                .all(|(campo, valor)| campo_unico(&campos, campo) == Some(*valor)))
        .then_some(alvo)
    }

    fn formulario(self) -> Resposta {
        let destino = escapar(&self.endereco(Endereco::Formulario));
        let mut resposta = Resposta::html(format!(
            "<html><body><form id='frmAcessoExternoCancelar' method='post' action='{destino}'>\
             <textarea id='txaMotivo' name='txaMotivo'></textarea>\
             <button type='submit' name='sbmSalvar' value='Salvar'>Salvar</button>\
             </form><input type='hidden' name='hdnInfraPrefixoCookie' id='hdnInfraPrefixoCookie' value='{PREFIXO_SINTETICO}'>\
             </body></html>"
        ));
        resposta.tipo_conteudo = "text/html; charset=iso-8859-1";
        resposta
    }

    fn resposta(self) -> Resposta {
        let retorno = self.endereco(Endereco::Retorno);
        let acesso = self.acesso;
        Resposta::html(format!(
            "<html><body><script>\n\
             infraObterJanelaOrigemModal().location.href = '{retorno}#ID-{acesso}';\n\
             infraFecharJanelaModal();\n\
             </script></body></html>"
        ))
    }
}

pub(super) fn acao_da_linha(processo: &str, documento: &str, acesso: &str) -> String {
    let alvo = Alvo {
        processo,
        documento,
        acesso,
    };
    let endereco = escapar(&alvo.endereco(Endereco::Modal));
    format!("<a href='#ID-{acesso}' onclick=\"acaoCancelarLiberacao('{endereco}');\">Cancelar</a>")
}

pub(super) fn identidade_do_retorno(url: &str) -> Option<(&str, &str)> {
    let alvo = Alvo::identificar(url, Endereco::Retorno)?;
    Some((alvo.processo, alvo.documento))
}

fn motivo_enviado(corpo: &str) -> bool {
    let Some(campos) = pares(corpo) else {
        return false;
    };
    campos.len() == 2
        && campo_unico(&campos, "sbmSalvar") == Some("Salvar")
        && campo_unico(&campos, "txaMotivo")
            .and_then(decodificar_formulario_latin1)
            .is_some_and(|motivo| !motivo.trim().is_empty())
}

pub(super) fn responder(
    metodo: &str,
    url: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if !matches!(metodo, "GET" | "POST") {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let post = metodo == "POST";
    let endereco = if post {
        Endereco::Formulario
    } else {
        Endereco::Modal
    };
    let Some(alvo) = Alvo::identificar(url, endereco) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if (post && !motivo_enviado(corpo)) || (!post && !corpo.is_empty()) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let unidade = match contexto(banco, instalacao, cenario, alvo.processo, alvo.documento) {
        Ok(unidade) => unidade,
        Err(estado) => return Resposta::nova(estado),
    };
    let escopo = Escopo {
        instalacao,
        cenario,
        processo: alvo.processo,
        documento: alvo.documento,
        unidade: &unidade,
    };
    if post {
        return match assinaturas_externas::cancelar(banco, &escopo, alvo.acesso) {
            Ok(true) => alvo.resposta(),
            Ok(false) => Resposta::nova(Estado::NaoEncontrado),
            Err(_) => Resposta::nova(Estado::DadosInsuficientes),
        };
    }
    match assinaturas_externas::listar(banco, &escopo) {
        Ok(itens)
            if itens.iter().any(|linha| {
                linha.id == alvo.acesso
                    && linha.cancelamento.is_empty()
                    && linha.utilizacao.is_empty()
            }) =>
        {
            alvo.formulario()
        }
        Ok(_) => Resposta::nova(Estado::NaoEncontrado),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iesei::assinaturas_externas::{Oferta, Usuario, liberar, semear};
    use iesei::documento_versoes::{DocumentoSimulado, Revisao, guardar};
    use iesei::processos::{ProcessoSimulado, guardar as guardar_processo};
    use std::num::NonZeroU32;

    #[test]
    fn liberacao_utilizada_nao_oferece_nem_aceita_cancelamento() {
        let mut banco = Connection::open_in_memory().unwrap();
        iesei::banco_cassettes::iniciar(&banco).unwrap();
        let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let cenario = "teste-cancelamento";

        guardar_processo(
            &mut banco,
            &instalacao,
            cenario,
            &ProcessoSimulado {
                id: "10".into(),
                numero: "00001.000001/2026-01".into(),
                unidade_origem: "TESTE".into(),
                aberto_em: vec!["TESTE".into()],
                anotacao_origem: None,
                destinos: vec![],
            },
        )
        .unwrap();
        guardar(
            &mut banco,
            cenario,
            &DocumentoSimulado {
                instalacao: instalacao.clone(),
                id_documento: "21".into(),
                id_procedimento: "10".into(),
                numero_processo: "00001.000001/2026-01".into(),
                numero: "0000101".into(),
                tipo: "Despacho".into(),
                revisoes: vec![Revisao {
                    versao: NonZeroU32::new(1).unwrap(),
                    usuario: "Teste".into(),
                    unidade: "TESTE".into(),
                    modificacao: "26/11/2026".into(),
                    html_corpo: "<p>Corpo</p>".into(),
                }],
            },
        )
        .unwrap();

        let escopo = Escopo {
            instalacao: &instalacao,
            cenario,
            processo: "10",
            documento: "21",
            unidade: "TESTE",
        };
        semear(
            &banco,
            &escopo,
            &Oferta {
                remetente: "rem@sei.test".into(),
                usuarios: vec![Usuario {
                    id: "1".into(),
                    nome: "Pessoa".into(),
                    email: "p@sei.test".into(),
                }],
            },
        )
        .unwrap();
        let utilizada = liberar(&banco, &escopo, "1", 10).unwrap().unwrap();
        let ativa = liberar(&banco, &escopo, "1", 10).unwrap().unwrap();
        banco
            .execute(
                "UPDATE sim_assinatura_externa_liberacao SET utilizacao='01/01/2026 10:00' WHERE CAST(id AS TEXT)=?1",
                [&utilizada],
            )
            .unwrap();

        let gerenciamento = super::super::rotear(
            "GET",
            &format!("/sei/{}", super::super::url_gerenciar("10", "21")),
            "",
            &banco,
            &instalacao,
            cenario,
        )
        .unwrap();
        assert_eq!(gerenciamento.estado, Estado::Ok);
        assert!(
            gerenciamento
                .corpo
                .contains(&format!("id_acesso_externo={ativa}"))
        );
        assert!(
            !gerenciamento
                .corpo
                .contains(&format!("id_acesso_externo={utilizada}"))
        );

        let get_modal = responder(
            "GET",
            &format!(
                "/sei/{}",
                Alvo {
                    processo: "10",
                    documento: "21",
                    acesso: &utilizada,
                }
                .endereco(Endereco::Modal)
            ),
            "",
            &banco,
            &instalacao,
            cenario,
        );
        assert_eq!(get_modal.estado, Estado::NaoEncontrado);

        let post_cancelar = responder(
            "POST",
            &format!(
                "/sei/{}",
                Alvo {
                    processo: "10",
                    documento: "21",
                    acesso: &utilizada,
                }
                .endereco(Endereco::Formulario)
            ),
            "sbmSalvar=Salvar&txaMotivo=Teste",
            &banco,
            &instalacao,
            cenario,
        );
        assert_eq!(post_cancelar.estado, Estado::NaoEncontrado);
    }
}
