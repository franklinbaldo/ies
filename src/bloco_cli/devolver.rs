//! Prévia de devolução de bloco recebido (#876).
//! Forma da oferta: Todos `tests/paginas_reais/menu_blocos.html`,
//! blob 8c1195a4b974f14f73cce13fbcbeb8fd464e546d (`UnB`).
//! A confirmação usa exclusivamente formulário sintético, nunca executa JS.
use super::{EnvioDoControle, EnvioHttps, FalhaLeitura, ReferenciasDaSessao, abertura::Abertura};
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco::{self, BlocoLido, ListaComLinks};
use crate::bloco_estado::EstadoDoBloco;
use crate::colheita_do_controle::Colheita;
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::tela_html::{HtmlServido, arvore};
use crate::{Cli, configuracao, transporte};

mod confirmacao;

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
enum ErroDevolucao {
    Leitura(#[from] FalhaLeitura),
    Transporte(#[from] transporte::FalhaTransporte),
    EstadoNaoRecebido,
    OfertaDeDevolucaoAusenteOuAmbigua,
}

#[derive(serde::Serialize)]
struct Previa {
    unidade: String,
    bloco: BlocoLido,
    alterado: bool,
}

fn projetar(
    html: &HtmlServido,
    lido: &ListaComLinks,
    instalacao: &Instalacao,
    url: &str,
    numero: &str,
) -> Result<(BlocoLido, Option<String>), ErroDevolucao> {
    let item = lido
        .lista
        .itens
        .iter()
        .find(|item| item.numero == numero)
        .ok_or(FalhaLeitura::from(
            bloco::ErroBloco::BlocoNaoEncontradoNaPagina,
        ))?;
    if item.estado != EstadoDoBloco::Recebido {
        return Err(ErroDevolucao::EstadoNaoRecebido);
    }
    let href = lido.href_do_bloco(numero).map_err(FalhaLeitura::from)?;
    bloco::resolver_link(
        instalacao,
        url,
        href,
        AcaoDoSei::RelBlocoProtocoloListar,
        Some(numero),
    )
    .map_err(FalhaLeitura::from)?;
    let dom = arvore(html);
    let tabela = dom
        .com_id("tblBlocos")
        .next()
        .ok_or(ErroDevolucao::OfertaDeDevolucaoAusenteOuAmbigua)?;
    let mut linhas = tabela.elementos("tr").filter(|linha| {
        linha
            .elementos("a")
            .any(|a| a.atributo("href") == Some(href))
    });
    let linha = linhas
        .next()
        .ok_or(ErroDevolucao::OfertaDeDevolucaoAusenteOuAmbigua)?;
    if linhas.next().is_some() {
        return Err(ErroDevolucao::OfertaDeDevolucaoAusenteOuAmbigua);
    }
    let esperado = format!("acaoRetornarBloco('{numero}');");
    let mut ofertas = linha.elementos("a").filter(|a| {
        a.atributo("onclick")
            .is_some_and(|v| v.contains("acaoRetornarBloco"))
    });
    let oferta = ofertas
        .next()
        .ok_or(ErroDevolucao::OfertaDeDevolucaoAusenteOuAmbigua)?;
    if oferta.atributo("onclick") != Some(esperado.as_str()) || ofertas.next().is_some() {
        return Err(ErroDevolucao::OfertaDeDevolucaoAusenteOuAmbigua);
    }
    let confirmacao = oferta
        .atributo("href")
        .map(|href| {
            bloco::resolver_link(
                instalacao,
                url,
                href,
                AcaoDoSei::BlocoAssinaturaDevolverSintetico,
                Some(numero),
            )
            .map_err(FalhaLeitura::from)
        })
        .transpose()?;
    Ok((item.clone(), confirmacao))
}

fn executar_via<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade_esperada: Option<&str>,
    numero: &str,
    confirmar: bool,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> anyhow::Result<Previa> {
    let esperada = unidade_esperada.map(|v| v.split_whitespace().collect::<Vec<_>>().join(" "));
    let mut abertura = Abertura::nova(sessao, colheita, envio);
    let (unidade, instalacao, tela) = super::acao_lista::abrir_lista_assinatura_para_alvo(
        &mut abertura,
        esperada.as_deref(),
        numero,
    )?;
    let (bloco, destino) = projetar(&tela.html, &tela.lista, &instalacao, &tela.url, numero)?;
    if confirmar {
        let cookie = sessao.cookie().valor()?;
        anyhow::ensure!(
            tela.lista.lista.itens.len() == tela.lista.lista.total_declarado,
            FalhaLeitura::NaoConfirmado
        );
        super::destinos::confirmacao::ler_detalhe(
            &instalacao,
            &tela.url,
            &tela.lista,
            numero,
            cookie,
            abertura.envio,
        )?;
        let (acao_usada, submissao) = if let Some(destino) = destino {
            let resposta = abertura.envio.get(&destino, cookie)?;
            let codificacao = crate::pagina_do_controle::codificacao_da_tela(&resposta.mime)
                .ok_or(FalhaLeitura::NaoConfirmado)?;
            let html = transporte::decodificar_resposta(resposta)?;
            let s = confirmacao::derivar(
                &instalacao,
                &crate::formulario_web::TelaServida {
                    url: &destino,
                    html: &html,
                    codificacao,
                },
                &unidade,
                numero,
            )?;
            (AcaoDoSei::BlocoAssinaturaDevolverSintetico, s)
        } else {
            let (acao, action) = super::acao_lista::resolver_acao_linha(
                &tela.html,
                &tela.lista,
                &instalacao,
                &tela.url,
                numero,
                super::acao_lista::AcaoLinhaSpec {
                    funcao_js: "acaoRetornarBloco",
                    real: AcaoDoSei::BlocoRetornar,
                    sintetica: AcaoDoSei::BlocoAssinaturaDevolverSintetico,
                },
            )
            .ok_or(ErroDevolucao::OfertaDeDevolucaoAusenteOuAmbigua)?;
            let s = super::acao_lista::derivar_post_acao_lista(
                acao,
                crate::formulario_web::EstadoDoProcesso::BlocoDevolvido,
                &instalacao,
                &crate::formulario_web::TelaServida {
                    url: &tela.url,
                    html: &tela.html,
                    codificacao: tela.codificacao,
                },
                &unidade,
                numero,
                &action,
            )?;
            (acao, s)
        };
        confirmacao::executar(
            Abertura::nova(sessao, colheita, envio),
            &unidade,
            tela.lista.lista,
            tela.filtrada,
            numero,
            acao_usada,
            submissao,
        )?;
    }
    Ok(Previa {
        unidade,
        bloco,
        alterado: confirmar,
    })
}

pub(super) fn executar(cli: &Cli, numero: &str, confirmar: bool) -> anyhow::Result<()> {
    let arquivos = configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let previa = executar_via(
        &sessao,
        cli.unidade.as_deref(),
        numero,
        confirmar,
        &colheita,
        &mut EnvioHttps,
    )?;
    if cli.json {
        println!("{}", serde_json::to_string_pretty(&previa)?);
    } else if previa.alterado {
        println!(
            "IES: bloco {} devolvido e ausência conferida na unidade {}.",
            previa.bloco.numero, previa.unidade
        );
    } else {
        println!(
            "IES: prévia de devolução do bloco {} recebido na unidade {}. Nada alterado.",
            previa.bloco.numero, previa.unidade
        );
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::bloco::TipoBloco;
    fn projetar_teste(html: &HtmlServido, numero: &str) -> Result<BlocoLido, ErroDevolucao> {
        let i = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let lista = bloco::ler_lista(html, TipoBloco::Assinatura).map_err(FalhaLeitura::from)?;
        projetar(
            html,
            &lista,
            &i,
            "https://sei.test/sei/controlador.php?acao=bloco_assinatura_listar",
            numero,
        )
        .map(|(bloco, _)| bloco)
    }
    fn linha(numero: &str, estado: &str, oferta: &str) -> String {
        format!(
            "<tr><td><a href='controlador.php?acao=rel_bloco_protocolo_listar&amp;id_bloco={numero}&amp;infra_hash=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa'>{numero}</a></td><td>{estado}</td><td>Teste</td><td>{oferta}</td></tr>"
        )
    }
    fn pagina(linhas: &str, total: usize) -> HtmlServido {
        HtmlServido::de_teste(&format!(
            "<table id='tblBlocos'><caption>Lista de Blocos ({total} registros):</caption><tr><th>Número</th><th>Estado</th><th>Descrição</th><th>Ações</th></tr>{linhas}</table>"
        ))
    }
    const OFERTA: &str = "<a onclick=\"acaoRetornarBloco('2195');\">Devolver</a>";

    #[test]
    fn recebido_com_oferta_da_mesma_linha() {
        let html = pagina(&linha("2195", "Recebido", OFERTA), 1);
        assert_eq!(projetar_teste(&html, "2195").unwrap().numero, "2195");
    }

    #[test]
    fn outra_identidade_ou_oferta_ausente_ou_duplicada_nao_e_previa() {
        for oferta in [
            String::new(),
            OFERTA.replace("2195", "02195"),
            format!("{OFERTA}{OFERTA}"),
        ] {
            let html = pagina(&linha("2195", "Recebido", &oferta), 1);
            assert!(matches!(
                projetar_teste(&html, "2195"),
                Err(ErroDevolucao::OfertaDeDevolucaoAusenteOuAmbigua)
            ));
        }
        let html = pagina(
            &(linha("2195", "Recebido", "") + &linha("2196", "Recebido", OFERTA)),
            2,
        );
        assert!(matches!(
            projetar_teste(&html, "2195"),
            Err(ErroDevolucao::OfertaDeDevolucaoAusenteOuAmbigua)
        ));
    }

    #[test]
    fn href_de_detalhe_deve_concordar_com_o_id_lexical() {
        for id in ["9999", "02195", "2195&amp;id_bloco=2195"] {
            let linha = linha("2195", "Recebido", OFERTA)
                .replace("id_bloco=2195", &format!("id_bloco={id}"));
            assert!(projetar_teste(&pagina(&linha, 1), "2195").is_err());
        }
    }

    #[test]
    fn gerado_nao_e_recebido_e_numero_ausente_nao_e_alvo() {
        let html = pagina(&linha("2195", "Gerado", OFERTA), 1);
        assert!(matches!(
            projetar_teste(&html, "2195"),
            Err(ErroDevolucao::EstadoNaoRecebido)
        ));
        assert!(matches!(
            projetar_teste(&html, "2196"),
            Err(ErroDevolucao::Leitura(FalhaLeitura::Bloco(
                bloco::ErroBloco::BlocoNaoEncontradoNaPagina
            )))
        ));
    }
}
