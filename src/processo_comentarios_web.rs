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
        let consulta = resposta
            .localizacao
            .as_deref()
            .and_then(|loc| crate::formulario_web::consulta_do_controlador(loc, endereco.as_str()))
            .ok_or(ErroProcessoComentarios::RedirecionamentoNaoComprovado)?;
        let cadastro_url = crate::arvore_processo::conferir_endereco_relativo(
            &instalacao,
            &format!("controlador.php?{consulta}"),
            crate::acao_do_sei::AcaoDoSei::ComentarioCadastrar,
            &id,
        )
        .map_err(|_| ErroProcessoComentarios::RedirecionamentoNaoComprovado)?;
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
