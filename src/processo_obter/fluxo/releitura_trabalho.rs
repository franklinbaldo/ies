//! Releitura pela URL de trabalho já validada na abertura.
use super::super::{EnvioDoProcesso, ErroProcessoObter, PedidoDoProcesso, SessaoDoProcesso};
use super::{preparar_abertura, reler_arvore_apos_escrita};
use crate::colheita_do_controle::compativel_com_unidade;
use crate::consulta_do_controlador::id_decimal;
use crate::indice_local::IndiceLocal;
use crate::pesquisa_web::redirecionamento::UrlDeTrabalho;

/// Usa a URL de trabalho validada na abertura para reler a árvore depois da
/// escrita. Se ela não trouxer o escopo numérico da sessão, segue a resolução
/// normal; a resposta da árvore continua nova e a unidade é conferida na tela.
pub(crate) fn reler_arvore_apos_escrita_com_trabalho<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoProcesso<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    trabalho: Option<&UrlDeTrabalho>,
    processo: &str,
) -> Result<crate::arvore_processo::ArvoreLida, ErroProcessoObter> {
    let (Some(trabalho), Some(_), Ok(sistema), Ok(unidade)) = (
        trabalho,
        pedido.unidade,
        id_decimal(sessao.url_do_controle, "infra_sistema"),
        id_decimal(sessao.url_do_controle, "infra_unidade_atual"),
    ) else {
        return reler_arvore_apos_escrita(sessao, pedido, indice, envio);
    };
    if !pedido.unidade_exigida || !compativel_com_unidade(trabalho.as_str(), sistema, unidade) {
        return reler_arvore_apos_escrita(sessao, pedido, indice, envio);
    }
    let (contexto, mut rede) = preparar_abertura(sessao, pedido, indice, envio)?;
    let (arvore, _) = rede.abrir(&contexto, trabalho.as_str(), processo)?;
    Ok(arvore.arvore)
}
