use super::super::abertura::concluir;
use super::{
    EnvioDoProcesso, ErroProcessoObter, PedidoDoProcesso, SessaoDoProcesso, preparar_abertura,
};
use crate::arvore_processo::{ArvoreLida, DestinoDoMovido, EnderecoDaArvore};
use crate::colheita_do_controle::compativel_com_unidade;
use crate::consulta_do_controlador::id_decimal;
use crate::indice_local::IndiceLocal;
use crate::tela_html::HtmlServido;

pub(crate) struct ArvoreLidaPeloTrabalho {
    pub(crate) arvore: ArvoreLida,
    pub(crate) html: HtmlServido,
    pub(crate) endereco: Option<EnderecoDaArvore>,
}

/// O link vem da árvore fresca da origem, após o POST de movimentação.
pub(crate) fn reler_arvore_do_destino<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoProcesso<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    destino: &DestinoDoMovido,
) -> Result<Option<ArvoreLida>, ErroProcessoObter> {
    if destino.numero != pedido.nup.as_str() {
        return Ok(None);
    }
    // `procedimento_trabalhar` veio do nó do documento movido. Abra a oferta
    // sem persistir esse link como trabalho genérico; só a árvore neutra pode
    // ser aprendida depois da conferência de processo e unidade.
    let indice_temporario = IndiceLocal::desligado();
    let Some(lida) = abrir_arvore_pelo_trabalho_com_html(
        sessao,
        pedido,
        &indice_temporario,
        envio,
        destino.trabalhar.as_str(),
        &destino.id_procedimento,
    )?
    else {
        return Ok(None);
    };
    let Some(endereco) = lida.endereco.as_ref().filter(|endereco| {
        crate::documento_mover::url_de_arvore_processual(
            endereco.as_str(),
            &destino.id_procedimento,
        )
    }) else {
        // Sem prova de árvore processual neutra, deixa a resolução normal
        // descobrir o destino pelo Controle.
        return Ok(None);
    };
    let (contexto, _rede) = preparar_abertura(sessao, pedido, indice, envio)?;
    concluir(&contexto, &lida.arvore, None, endereco.as_str());
    Ok(Some(lida.arvore))
}

/// Abre trabalho e árvore a partir de uma oferta já conferida da sessão.
pub(crate) fn abrir_arvore_pelo_trabalho<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoProcesso<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    trabalho: &str,
    id: &str,
) -> Result<Option<ArvoreLida>, ErroProcessoObter> {
    Ok(
        abrir_arvore_pelo_trabalho_com_html(sessao, pedido, indice, envio, trabalho, id)?
            .map(|lida| lida.arvore),
    )
}

/// Variante que também devolve o HTML fresco da árvore para uma leitura
/// independente do formulário publicado nela.
pub(crate) fn abrir_arvore_pelo_trabalho_com_html<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoProcesso<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    trabalho: &str,
    id: &str,
) -> Result<Option<ArvoreLidaPeloTrabalho>, ErroProcessoObter> {
    let (Ok(sistema), Ok(unidade)) = (
        id_decimal(sessao.url_do_controle, "infra_sistema"),
        id_decimal(sessao.url_do_controle, "infra_unidade_atual"),
    ) else {
        return Ok(None);
    };
    if !compativel_com_unidade(trabalho, sistema, unidade) {
        return Ok(None);
    }
    let (contexto, mut rede) = preparar_abertura(sessao, pedido, indice, envio)?;
    let (arvore, _) = rede.abrir(&contexto, trabalho, id)?;
    Ok(Some(ArvoreLidaPeloTrabalho {
        arvore: arvore.arvore,
        html: arvore.html,
        endereco: arvore.endereco,
    }))
}
