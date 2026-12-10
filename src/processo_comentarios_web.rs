//! Leitura somente GET da lista de comentários com identidade do processo.
//! A fonte da URL é a barra da árvore validada, nunca um endereço sintetizado.
use crate::indice_local::IndiceLocal;
use crate::processo::NumeroProcesso;
use crate::processo_comentarios::{
    ComentarioLido, ErroComentarios, ErroLinkDosComentarios, TelaDosComentarios,
    VisaoDosComentarios,
};
use crate::processo_concluir::escrita::{Contador, FalhaDaTela, leitura, obter_tela};
use crate::processo_obter::{
    EnvioDoProcesso, ErroProcessoObter, SessaoDoProcesso, abrir_para_escrever,
};
use crate::transporte::FalhaTransporte;

pub(crate) struct Resultado {
    pub(crate) numero: String,
    pub(crate) id_procedimento: String,
    pub(crate) visao: VisaoDosComentarios,
    pub(crate) itens: Vec<ComentarioLido>,
    pub(crate) total_declarado: usize,
    pub(crate) requisicoes: u8,
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum ErroProcessoComentarios {
    Abertura(#[from] ErroProcessoObter),
    Barra(#[from] ErroLinkDosComentarios),
    Transporte(#[from] FalhaTransporte),
    Leitura(#[from] ErroComentarios),
    ComentariosNaoOferecidos,
    RedirecionamentoNaoComprovado,
    SessaoEncerrada(#[source] crate::erro_publico::SessaoEncerrada),
}

impl ErroProcessoComentarios {
    pub(crate) fn sessao_encerrada(&self) -> bool {
        match self {
            Self::Abertura(erro) => erro.sessao_encerrada(),
            Self::Transporte(erro) => erro.sessao_encerrada(),
            Self::SessaoEncerrada(_) => true,
            Self::Barra(_)
            | Self::Leitura(_)
            | Self::ComentariosNaoOferecidos
            | Self::RedirecionamentoNaoComprovado => false,
        }
    }
}

fn endereco_do_cadastro_vazio(
    instalacao: &crate::instalacao::Instalacao,
    localizacao: Option<&str>,
    lista: &str,
    id: &str,
) -> Result<String, ErroProcessoComentarios> {
    let consulta = localizacao
        .and_then(|loc| crate::formulario_web::consulta_do_controlador(loc, lista))
        .ok_or(ErroProcessoComentarios::RedirecionamentoNaoComprovado)?;
    crate::arvore_processo::conferir_endereco_relativo(
        instalacao,
        &format!("controlador.php?{consulta}"),
        crate::acao_do_sei::AcaoDoSei::ComentarioCadastrar,
        id,
    )
    .map_err(|_| ErroProcessoComentarios::RedirecionamentoNaoComprovado)
}

/// Exige uma lista completa, sem supor lista vazia quando a URL está ausente.
///
/// # Errors
/// Recusa link não publicado, resposta diferente da lista completa e falhas da fonte.
pub(crate) fn ler<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    nup: &NumeroProcesso,
    unidade: Option<&str>,
    indice: &IndiceLocal,
    envio: &mut V,
) -> Result<Resultado, ErroProcessoComentarios> {
    let instalacao = crate::instalacao::Instalacao::interpretar(sessao.origem).ok_or(
        ErroProcessoComentarios::Transporte(FalhaTransporte::OrigemNaoAutorizada),
    )?;
    let mut rede = Contador::novo(envio);
    let (aberto, acoes) =
        abrir_para_escrever(sessao, &leitura(nup, unidade, false), indice, &mut rede)?;
    let endereco = acoes
        .comentarios?
        .ok_or(ErroProcessoComentarios::ComentariosNaoOferecidos)?;
    let cookie = acoes.cookie.clone();
    let id = aberto.arvore.processo.id;
    let resposta = rede.get_sem_seguir(endereco.as_str(), &cookie)?;
    if resposta.resposta.status_code == 302 {
        let cadastro_url = endereco_do_cadastro_vazio(
            &instalacao,
            resposta.localizacao.as_deref(),
            endereco.as_str(),
            &id,
        )?;
        let (cadastro, _) =
            obter_tela(&mut rede, &cookie, &cadastro_url).map_err(|falha| match falha {
                FalhaDaTela::Transporte(erro) => ErroProcessoComentarios::Transporte(erro),
                FalhaDaTela::Redirecionada => {
                    ErroProcessoComentarios::RedirecionamentoNaoComprovado
                }
                FalhaDaTela::SessaoEncerrada(crate::erro_publico::SessaoEncerrada) => {
                    ErroProcessoComentarios::SessaoEncerrada(crate::erro_publico::SessaoEncerrada)
                }
            })?;
        let TelaDosComentarios::CadastroSemComentarios =
            crate::processo_comentarios::ler_tela(&cadastro)?
        else {
            return Err(ErroProcessoComentarios::RedirecionamentoNaoComprovado);
        };
        return Ok(Resultado {
            numero: nup.as_str().to_owned(),
            id_procedimento: id,
            visao: VisaoDosComentarios::Processo,
            itens: Vec::new(),
            total_declarado: 0,
            requisicoes: rede.feitas(),
        });
    }
    let html = crate::transporte::decodificar_resposta(resposta.resposta).map_err(|falha| {
        if matches!(falha, FalhaTransporte::PaginaDeLoginRecebidaNoControle) {
            ErroProcessoComentarios::SessaoEncerrada(crate::erro_publico::SessaoEncerrada)
        } else {
            ErroProcessoComentarios::Transporte(falha)
        }
    })?;
    let TelaDosComentarios::Lista(lista) = crate::processo_comentarios::ler_tela(&html)? else {
        return Err(ErroProcessoComentarios::RedirecionamentoNaoComprovado);
    };
    Ok(Resultado {
        numero: nup.as_str().to_owned(),
        id_procedimento: id,
        visao: lista.visao,
        itens: lista.itens,
        total_declarado: lista.total_declarado,
        requisicoes: rede.feitas(),
    })
}

#[cfg(test)]
mod tests {
    use super::{ErroProcessoComentarios, endereco_do_cadastro_vazio};
    use crate::instalacao::Instalacao;

    #[test]
    fn somente_falhas_tipadas_de_sessao_disparam_relogin() {
        assert!(
            ErroProcessoComentarios::SessaoEncerrada(crate::erro_publico::SessaoEncerrada)
                .sessao_encerrada()
        );
        assert!(
            ErroProcessoComentarios::Transporte(
                crate::transporte::FalhaTransporte::PaginaDeLoginRecebidaNoControle
            )
            .sessao_encerrada()
        );
        assert!(
            !ErroProcessoComentarios::Transporte(
                crate::transporte::FalhaTransporte::BloqueioDeSegurancaDaInstalacao(
                    crate::transporte::StatusHttpRecusado::sem_mensagem(403)
                )
            )
            .sessao_encerrada()
        );
        assert!(
            !ErroProcessoComentarios::Transporte(crate::transporte::FalhaTransporte::Status(
                crate::transporte::StatusHttpRecusado::sem_mensagem(403)
            ))
            .sessao_encerrada()
        );
        assert!(
            !ErroProcessoComentarios::Transporte(crate::transporte::FalhaTransporte::Status(
                crate::transporte::StatusHttpRecusado::sem_mensagem(401)
            ))
            .sessao_encerrada()
        );
    }

    #[test]
    fn cadastro_vazio_exige_mesma_origem_acao_e_identidade() {
        let origem = "https://sei.test/sei";
        let instalacao = Instalacao::interpretar(origem).unwrap();
        let lista = format!("{origem}/controlador.php?acao=comentario_listar&id_procedimento=10");
        let hash = "a".repeat(64);
        let valido = format!(
            "controlador.php?acao=comentario_cadastrar&id_procedimento=10&infra_hash={hash}"
        );
        assert_eq!(
            endereco_do_cadastro_vazio(&instalacao, Some(&valido), &lista, "10").unwrap(),
            format!("{origem}/{valido}")
        );
        for invalido in [
            format!("https://outro.test/sei/{valido}"),
            valido.replace("comentario_cadastrar", "comentario_listar"),
            valido.replace("id_procedimento=10", "id_procedimento=11"),
        ] {
            assert!(
                endereco_do_cadastro_vazio(&instalacao, Some(&invalido), &lista, "10").is_err()
            );
        }
        assert!(endereco_do_cadastro_vazio(&instalacao, None, &lista, "10").is_err());
    }
}
