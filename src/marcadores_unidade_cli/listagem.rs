//! Listagem de marcadores com reuso da oferta publicada no Controle.
use super::*;
use crate::sessao_login::{ControleDoRelogin, Relogado};

#[derive(Serialize)]
struct Saida {
    unidade: String,
    origem: &'static str,
    requisicoes: u8,
    #[serde(flatten)]
    selecao: marcadores_unidade::Selecao,
}

struct LeituraWeb {
    unidade: String,
    selecao: marcadores_unidade::Selecao,
    requisicoes: u8,
}

#[allow(clippy::too_many_arguments)]
fn ler_selecao_alcance(
    sessao: &ReferenciasDaSessao,
    instalacao: &Instalacao,
    unidade: &str,
    url: &str,
    html: HtmlServido,
    mime: &str,
    estado: Estado,
    anterior: Option<Estado>,
    alcance: crate::paginacao_infra::AlcanceDaLista,
) -> Result<(marcadores_unidade::Selecao, u8), FalhaLeitura> {
    if let Some(filtro_atual) = anterior
        && filtro_atual != estado
    {
        if alcance == crate::paginacao_infra::AlcanceDaLista::Padrao {
            let selecao =
                filtro_sn::consultar(sessao, instalacao, unidade, url, &html, mime, estado)
                    .map_err(FalhaLeitura::TrocaDeVista)?;
            return Ok((selecao, 4));
        }
        return filtro_sn::consultar_com(
            sessao,
            instalacao,
            unidade,
            url,
            &html,
            mime,
            estado,
            |_post, atual, mime_atual| {
                super::paginacao::ler_alcance_sn(
                    instalacao,
                    sessao.cookie(),
                    unidade,
                    crate::visao_do_controle::TelaAtual {
                        url: url.to_owned(),
                        mime: mime_atual.to_owned(),
                        html: atual,
                    },
                    estado,
                    alcance,
                )
            },
        )
        .map_err(FalhaLeitura::TrocaDeVista);
    }
    if alcance == crate::paginacao_infra::AlcanceDaLista::Padrao {
        let sel =
            confirmacao::ler_selecao_ou_vazia_sn(&html, estado).map_err(FalhaLeitura::Catalogo)?;
        return Ok((sel, 0));
    }
    super::paginacao::ler_alcance_sn(
        instalacao,
        sessao.cookie(),
        unidade,
        crate::visao_do_controle::TelaAtual {
            url: url.to_owned(),
            mime: mime.to_owned(),
            html,
        },
        estado,
        alcance,
    )
    .map_err(FalhaLeitura::TrocaDeVista)
}

fn ler_web(
    arquivos: &configuracao::ArquivosDeAcesso,
    indice: &IndiceLocal,
    unidade: Option<&str>,
    estado: Estado,
    alcance: crate::paginacao_infra::AlcanceDaLista,
    controle_login: Option<&ControleDoRelogin>,
) -> Result<LeituraWeb, FalhaLeitura> {
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let colheita = Colheita::das_referencias(indice, &sessao);
    let mut contagem = crate::transporte::contagem::ContagemDeRequisicoes::default();
    let mut url_guardada = None;
    let guardada = colheita.tentar_lista(
        AcaoDoSei::MarcadorListar,
        unidade,
        |url| {
            url_guardada = Some(url.to_owned());
            let tela = transporte::envio_post::ler_tela_contada(&sessao, url, &mut contagem)?;
            Ok((tela.html, tela.mime))
        },
        |(html, mime), esperada| {
            let dom = arvore(&html);
            let unidade_publicada = crate::controle_contexto::unidade_html(&dom)
                .ok()
                .flatten()?;
            if unidade_publicada != esperada {
                return None;
            }
            let anterior = filtro_sn::valor(&html).ok().flatten()?;
            Some((html, mime, anterior))
        },
    )?;
    if let Some((atual, (html, mime, anterior))) = guardada {
        let url = url_guardada.as_deref().ok_or(FalhaLeitura::LinkAusente)?;
        let instalacao =
            Instalacao::interpretar(sessao.origem()).ok_or(FalhaLeitura::LinkInvalido)?;
        let (selecao, extras) = ler_selecao_alcance(
            &sessao,
            &instalacao,
            &atual,
            url,
            html,
            &mime,
            estado,
            Some(anterior),
            alcance,
        )?;
        return Ok(LeituraWeb {
            unidade: atual,
            selecao,
            requisicoes: contagem.total_u8().saturating_add(extras),
        });
    }
    let controle_login = controle_login.filter(|_| contagem.total_u8() == 0);
    let controle = relogin_cli::tela_do_controle_via(&sessao, controle_login, || {
        transporte::envio_post::ler_tela_contada(&sessao, sessao.url_do_controle(), &mut contagem)
    })?;
    let atual = controle_reconhecido::unidade_do_controle(&controle.html)?;
    if unidade.is_some_and(|esperada| esperada != atual) {
        return Err(FalhaLeitura::UnidadeInesperada);
    }
    colheita.colher(&controle.html, Some(&controle.mime));
    let url = link_do_menu(&controle.html, &controle.url, &controle.instalacao)?;
    let resposta = transporte::get_https(&url, sessao.cookie().valor()?)?;
    let mime = resposta.mime.clone();
    let html = transporte::decodificar_resposta(resposta)?;
    conferir_unidade_da_lista(&html, &atual)?;
    let base = contagem.total_u8();
    let anterior = filtro_sn::valor(&html)?;
    let (selecao, extras) = ler_selecao_alcance(
        &sessao,
        &controle.instalacao,
        &atual,
        &url,
        html,
        &mime,
        estado,
        anterior,
        alcance,
    )?;
    Ok(LeituraWeb {
        unidade: atual,
        selecao,
        requisicoes: base.saturating_add(1).saturating_add(extras),
    })
}

pub(super) fn listar(
    unidade: Option<&str>,
    json_mode: bool,
    inativos: bool,
    pagina: Option<u32>,
    todas: bool,
) -> anyhow::Result<()> {
    let estado = if inativos {
        Estado::Inativo
    } else {
        Estado::Ativo
    };
    let alcance = crate::paginacao_infra::AlcanceDaLista::de_opcoes(pagina, todas);
    let arquivos = configuracao::arquivos_de_acesso()?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let (leitura, nota) = relogin_cli::ler_reusando_controle(
        &arquivos,
        &indice,
        unidade,
        FalhaLeitura::sessao_encerrada,
        || ler_web(&arquivos, &indice, unidade, estado, alcance, None),
        |relogado| match relogado {
            Relogado::LoginRealizado { controle, .. } => Some(ler_web(
                &arquivos,
                &indice,
                unidade,
                estado,
                alcance,
                Some(&controle),
            )),
            Relogado::GeracaoJaTrocada => None,
        },
    )
    .map_err(relogin_cli::subir)?;
    let LeituraWeb {
        unidade: atual,
        selecao,
        requisicoes: pedidos,
    } = leitura;
    let requisicoes = relogin_cli::somar(pedidos, nota.as_ref());
    if json_mode {
        let mut valor = serde_json::to_value(Saida {
            unidade: atual,
            origem: "web",
            requisicoes,
            selecao,
        })?;
        relogin_cli::anotar(&mut valor, nota.as_ref());
        indice_local::anexar_avisos(&mut valor, &indice);
        println!("{valor}");
    } else {
        relogin_cli::avisar(false, nota.as_ref());
        indice_local::avisar_no_texto(&indice);
        println!(
            "Marcadores da unidade {atual}: {} selecionado(s) de {} observado(s); {} declarados na vista; {requisicoes} requisição(ões).",
            selecao.itens.len(),
            selecao.total_observado,
            selecao.total_declarado
        );
        let estado = match selecao.estado {
            Estado::Ativo => "ativo",
            Estado::Inativo => "inativo",
        };
        println!("Estado solicitado: {estado}");
        if selecao.escopo_total.is_some() {
            println!("Total da vista filtrada, não do catálogo inteiro.");
        }
        if let Some(faixa) = &selecao.faixa_observada {
            println!("Faixa observada: {} a {}", faixa.inicio, faixa.fim);
        }
        for item in selecao.itens {
            println!("{}#{} | {}", item.id, item.nome, item.cor);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filtro_sn_le_estado_publicado_no_formulario_de_lista() {
        let html = HtmlServido::de_teste(
            "<form id='frmMarcadorLista'><input id='hdnMarcadoresFiltro' name='hdnMarcadoresFiltro' type='hidden' value='S'></form>",
        );
        assert_eq!(filtro_sn::valor(&html), Ok(Some(Estado::Ativo)));
    }
}
