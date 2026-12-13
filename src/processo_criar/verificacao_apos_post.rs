//! Verificação independente da criação indicada por Location legítimo.
//! ID/NUP na árvore não bastam para confirmar tipo e especificação.
use super::erro_fluxo::ProvaDaCriacao;
use super::{Criacao, ErroCriar, PedidoCriar, get};
use crate::visao_do_controle::EnvioDoControle;
use crate::{arvore_processo::EnderecoDaArvore, instalacao::Instalacao};

pub(super) struct CriacaoConferida {
    pub(super) nup: String,
    pub(super) arvore: EnderecoDaArvore,
}

#[allow(clippy::too_many_arguments)] // cada parâmetro representa um fato da operação.
pub(super) fn verificar<V: EnvioDoControle>(
    envio: &mut V,
    instalacao: &Instalacao,
    url: &str,
    id: &str,
    cookie: &str,
    feito: &Criacao,
    pedido: &PedidoCriar<'_>,
    requisicoes: &mut u32,
) -> Result<CriacaoConferida, ErroCriar> {
    let tela_do_processo = get(envio, url, cookie, requisicoes)?;
    let tela_lida = crate::arvore_processo::ler_tela_do_processo(
        instalacao,
        &tela_do_processo.html,
        id,
        Some(&feito.unidade),
    )
    .map_err(ErroCriar::Tela)?;
    let arvore = get(envio, tela_lida.arvore.as_str(), cookie, requisicoes)?;
    let nup = crate::arvore_processo::nup_declarado_na_arvore(&arvore.html)
        .ok_or(ErroCriar::NaoConfirmado)?;
    crate::arvore_processo::ler_arvore(&arvore.html, &nup, id).map_err(ErroCriar::Arvore)?;
    let endereco = crate::arvore_processo::ler_link_das_propriedades(instalacao, &arvore.html, id)
        .map_err(ErroCriar::Propriedades)?
        .ok_or(ErroCriar::PropriedadesNaoOferecidas)?;
    let pagina = get(envio, endereco.as_str(), cookie, requisicoes)?;
    let propriedades =
        crate::propriedades_processo::ler_propriedades(&pagina.html, &nup, id, endereco.fonte)
            .map_err(ErroCriar::Propriedades)?;
    let obs_esperada = feito.observacao.as_deref();
    let obs_lida = propriedades.observacoes.replace("\r\n", "\n").replace('\r', "\n");
    if propriedades.id_tipo != feito.id_tipo
        || propriedades.id_hipotese_legal.as_deref() != feito.hipotese_legal.as_deref()
        || propriedades.tipo != feito.tipo
        || propriedades.especificacao != pedido.especificacao
        || obs_esperada.is_some_and(|esperada| obs_lida != esperada)
        || propriedades.nivel_de_acesso != pedido.nivel.como_acesso()
        || !super::reconciliacao::desfechos::interessados_conferem(
            &feito.interessados,
            &propriedades
                .interessados
                .iter()
                .map(|i| i.nome.clone())
                .collect::<Vec<_>>(),
        )
    {
        return Err(ErroCriar::ProvaDaCriacao(
            ProvaDaCriacao::PropriedadesDivergentes,
        ));
    }
    Ok(CriacaoConferida {
        nup,
        arvore: tela_lida.arvore,
    })
}
