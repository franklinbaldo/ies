use super::{
    EnvioDoProcesso, ErroProcessoObter, Lida, PedidoDoProcesso, SessaoDoProcesso, preparar_abertura,
};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{ArvoreLida, EnderecoDaArvore, ErroArvore};
use crate::colheita_do_controle::compativel_com_unidade;
use crate::consulta_do_controlador::id_decimal;
use crate::indice_local::IndiceLocal;
use crate::processo_obter::abertura::{ArvoreAberta, ler_arvore_aberta};
use crate::tela_html::HtmlServido;
use crate::transporte::FalhaTransporte;

/// Relê uma árvore publicada pela tela de trabalho conferida no mesmo comando.
pub(crate) fn reler_arvore_publicada<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoProcesso<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    endereco: &EnderecoDaArvore,
    id: &str,
) -> Result<Option<ArvoreLida>, ErroProcessoObter> {
    Ok(
        reler_arvore_publicada_com_html(sessao, pedido, indice, envio, endereco, id)?
            .map(|aberta| aberta.arvore),
    )
}

/// Releitura direta de uma árvore após escrita quando a unidade foi explícita
/// e já conferida na tela de trabalho que publicou o endereço.
pub(crate) fn reler_arvore_publicada_com_unidade<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoProcesso<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    endereco: &EnderecoDaArvore,
    id: &str,
) -> Result<Option<ArvoreLida>, ErroProcessoObter> {
    if pedido.unidade.is_none() {
        return Ok(None);
    }
    Ok(
        reler_arvore_publicada_impl(sessao, pedido, indice, envio, endereco, id, true)?
            .map(|aberta| aberta.arvore),
    )
}

/// Relê o HTML da árvore publicada pelo trabalho que conferiu a unidade neste comando.
pub(crate) fn reler_html_da_arvore_publicada<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoProcesso<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    endereco: &EnderecoDaArvore,
    id: &str,
) -> Result<Option<HtmlServido>, ErroProcessoObter> {
    Ok(
        reler_arvore_publicada_impl(sessao, pedido, indice, envio, endereco, id, true)?
            .map(|aberta| aberta.html),
    )
}

pub(in crate::processo_obter) fn reler_arvore_publicada_com_html<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoProcesso<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    endereco: &EnderecoDaArvore,
    id: &str,
) -> Result<Option<ArvoreAberta>, ErroProcessoObter> {
    reler_arvore_publicada_impl(sessao, pedido, indice, envio, endereco, id, false)
}

/// Releitura de árvore depois de a tela de trabalho conferir a unidade pedida.
pub(in crate::processo_obter) fn reler_arvore_publicada_com_html_e_unidade<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoProcesso<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    endereco: &EnderecoDaArvore,
    id: &str,
) -> Result<Option<ArvoreAberta>, ErroProcessoObter> {
    if pedido.unidade.is_none() {
        return Ok(None);
    }
    reler_arvore_publicada_impl(sessao, pedido, indice, envio, endereco, id, true)
}

fn reler_arvore_publicada_impl<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoProcesso<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    endereco: &EnderecoDaArvore,
    id: &str,
    unidade_ja_conferida: bool,
) -> Result<Option<ArvoreAberta>, ErroProcessoObter> {
    let (Ok(sistema), Ok(unidade)) = (
        id_decimal(sessao.url_do_controle, "infra_sistema"),
        id_decimal(sessao.url_do_controle, "infra_unidade_atual"),
    ) else {
        return Ok(None);
    };
    let url = endereco.as_str();
    // A oferta vem da tela de trabalho já conferida na abertura. Um endereço
    // sem parâmetros de escopo herda a sessão; valores presentes não podem
    // contradizer a unidade/sistema ativos. Chamadores sem prova inicial
    // continuam no helper público mais restritivo.
    if (pedido.unidade.is_some() && !unidade_ja_conferida)
        || !compativel_com_unidade(url, sistema, unidade)
    {
        return Ok(None);
    }
    let (contexto, mut rede) = preparar_abertura(sessao, pedido, indice, envio)?;
    let resposta = match rede.get(url) {
        Ok(resposta) => resposta,
        Err(ErroProcessoObter::Transporte(FalhaTransporte::Status(status)))
            if matches!(status.status, 404 | 410) =>
        {
            contexto.esquecer_link_lido(AcaoDoSei::ProcedimentoVisualizar, id, url);
            return Ok(None);
        }
        Err(erro) => return Err(erro),
    };
    match resposta {
        Lida::Html { html, .. } => match ler_arvore_aberta(&contexto, &html, id) {
            Ok(aberta) => {
                let aberta =
                    crate::processo_obter::pastas::completar(&contexto, &mut rede, &html, aberta)?;
                return Ok(Some(aberta));
            }
            Err(ErroArvore::NoDoProcessoAusenteNaArvore) => {}
            Err(erro) => return Err(erro.into()),
        },
        Lida::Login => {
            return Err(ErroProcessoObter::SessaoEncerrada(
                crate::erro_publico::SessaoEncerrada,
            ));
        }
        Lida::Redirecionamento(_) | Lida::Falha(_) => {}
    }
    contexto.esquecer_link_lido(AcaoDoSei::ProcedimentoVisualizar, id, url);
    Ok(None)
}

#[cfg(test)]
#[test]
fn oferta_de_arvore_que_volta_sem_raiz_reabre_pelo_roteiro_normal() {
    use crate::processo_concluir::escrita::leitura;
    use crate::processo_concluir::tests_apoio as a;
    use crate::processo_obter::{abrir_para_escrever, obter_processo};

    let mut ambiente = a::ambiente();
    ambiente.indice = IndiceLocal::desligado();
    let arvore = || a::arvore(&[a::UNIDADE], a::vazio());
    let mut respostas = a::abertura(arvore());
    respostas.push(a::ok(
        "<html><body>Árvore indisponível</body></html>".to_owned(),
    ));
    respostas.extend(a::abertura(arvore()));
    let (lido, pedidos) = a::rodar_com(&ambiente, respostas, |sessao, nup, indice, rede| {
        let pedido = leitura(nup, None, false);
        let (_, acoes) = abrir_para_escrever(sessao, &pedido, indice, rede).unwrap();
        let endereco = acoes.endereco_da_arvore.unwrap();
        assert!(
            reler_arvore_publicada(sessao, &pedido, indice, rede, &endereco, a::ID)
                .unwrap()
                .is_none()
        );
        obter_processo(sessao, &pedido, indice, rede).unwrap()
    });
    assert_eq!(lido.arvore.processo.id, a::ID);
    let mut esperados = a::pedidos_da_abertura();
    esperados.push(a::get(&a::url_arvore()));
    esperados.extend(a::pedidos_da_abertura());
    assert_eq!(pedidos, esperados);
}

#[cfg(test)]
#[test]
fn bloqueio_de_seguranca_interrompe_releitura_da_arvore_publicada() {
    use crate::processo_concluir::escrita::leitura;
    use crate::processo_concluir::tests_apoio as a;
    use crate::processo_obter::abrir_para_escrever;
    use crate::transporte::FalhaTransporte;

    let ambiente = a::ambiente();
    let mut respostas = a::abertura(a::arvore(&[a::UNIDADE], a::vazio()));
    respostas.push(Ok((
        403,
        "<html><head><title>Acesso Negado</title></head><body>Sua requisição foi bloqueada por nossa política de segurança</body></html>"
            .to_owned(),
        None,
    )));
    let (resultado, pedidos) = a::rodar_com(&ambiente, respostas, |sessao, nup, indice, rede| {
        let pedido = leitura(nup, None, false);
        let (_, acoes) = abrir_para_escrever(sessao, &pedido, indice, rede).unwrap();
        let endereco = acoes.endereco_da_arvore.unwrap();
        reler_arvore_publicada(sessao, &pedido, indice, rede, &endereco, a::ID)
    });
    assert!(matches!(
        resultado,
        Err(ErroProcessoObter::Transporte(
            FalhaTransporte::BloqueioDeSegurancaDaInstalacao(_)
        ))
    ));
    let mut esperados = a::pedidos_da_abertura();
    esperados.push(a::get(&a::url_arvore()));
    assert_eq!(pedidos, esperados);
}
