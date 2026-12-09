//! Listagem de marcadores com reuso da oferta publicada no Controle.
use super::*;

#[derive(Serialize)]
struct Saida {
    unidade: String,
    origem: &'static str,
    requisicoes: u8,
    #[serde(flatten)]
    selecao: marcadores_unidade::Selecao,
}

pub(super) fn listar(unidade: Option<&str>, json_mode: bool, inativos: bool) -> anyhow::Result<()> {
    let estado = if inativos {
        Estado::Inativo
    } else {
        Estado::Ativo
    };
    let arquivos = configuracao::arquivos_de_acesso()?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let ((atual, selecao, pedidos), nota) = relogin_cli::ler(
        &arquivos,
        &indice,
        unidade,
        FalhaLeitura::sessao_encerrada,
        || {
            let sessao = ReferenciasDaSessao::ler(
                &arquivos.url_controle,
                &arquivos.origem,
                &arquivos.cookie,
            )?;
            let colheita = Colheita::das_referencias(&indice, &sessao);
            let mut tentativas_guardadas =
                crate::transporte::contagem::ContagemDeRequisicoes::default();
            let mut url_guardada = None;
            let guardada = colheita.tentar_lista(
                AcaoDoSei::MarcadorListar,
                unidade,
                |url| {
                    url_guardada = Some(url.to_owned());
                    let tela = transporte::envio_post::ler_tela_contada(
                        &sessao,
                        url,
                        &mut tentativas_guardadas,
                    )?;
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
                if anterior == estado {
                    let selecao = marcadores_unidade::ler_para_listagem(&html, estado)?;
                    return Ok((atual, selecao, 1));
                }
                let instalacao =
                    Instalacao::interpretar(sessao.origem()).ok_or(FalhaLeitura::LinkInvalido)?;
                let selecao =
                    filtro_sn::consultar(&sessao, &instalacao, &atual, url, &html, &mime, estado)
                        .map_err(FalhaLeitura::TrocaDeVista)?;
                return Ok((atual, selecao, 5));
            }
            let tentativa_anterior = tentativas_guardadas.total_u8();
            let controle = transporte::envio_post::ler_tela_do_controle(&sessao)?;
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
            if let Some(anterior) = filtro_sn::valor(&html)?
                && anterior != estado
            {
                let selecao = filtro_sn::consultar(
                    &sessao,
                    &controle.instalacao,
                    &atual,
                    &url,
                    &html,
                    &mime,
                    estado,
                )
                .map_err(FalhaLeitura::TrocaDeVista)?;
                return Ok((atual, selecao, tentativa_anterior.saturating_add(6)));
            }
            let selecao = marcadores_unidade::ler_para_listagem(&html, estado)?;
            Ok((atual, selecao, tentativa_anterior.saturating_add(2)))
        },
    )
    .map_err(relogin_cli::subir)?;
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
