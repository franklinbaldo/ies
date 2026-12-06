//! Candidato posterior a #967: cliente de reabertura sintética.
//! Compor com backend Polvo R501. Não é replay do SEI real.
use super::{EnvioDoControle, EnvioHttps, FalhaLeitura, ReferenciasDaSessao};
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco::{self, BlocoLido, TipoBloco};
use crate::bloco_estado::EstadoDoBloco;
use crate::consulta_do_controlador::{ConsultaDoControlador, menciona_acao};
use crate::formulario_web::{RespostaDoEnvio, TelaServida, enviar_submissao_via};
use crate::instalacao::Instalacao;
use crate::tela_html::{HtmlServido, arvore};
use crate::{Cli, configuracao, controle_contexto, controle_reconhecido, transporte};

const ACAO: AcaoDoSei = AcaoDoSei::BlocoAssinaturaReabrirSintetico;
const AVISO: &str =
    "Reabertura não confirmada; a escrita pode ter ocorrido. Consulte antes de repetir";

#[derive(serde::Serialize)]
struct Previa {
    unidade: String,
    bloco: BlocoLido,
    alterado: bool,
    filtro_consultado: bool,
}

fn conferir_unidade(html: &HtmlServido, unidade: &str) -> anyhow::Result<()> {
    let dom = arvore(html);
    let publicada = controle_contexto::unidade_html(&dom).map_err(FalhaLeitura::from)?;
    anyhow::ensure!(
        publicada.as_deref().is_none_or(|u| u == unidade),
        FalhaLeitura::UnidadeInesperada
    );
    Ok(())
}

fn projetar(
    html: &HtmlServido,
    instalacao: &Instalacao,
    url: &str,
    numero: &str,
) -> anyhow::Result<(BlocoLido, String)> {
    let lista = bloco::ler_lista(html, TipoBloco::Assinatura)?;
    let item = lista
        .lista
        .itens
        .iter()
        .find(|b| b.numero == numero)
        .ok_or(FalhaLeitura::NaoConfirmado)?;
    anyhow::ensure!(
        item.estado == EstadoDoBloco::Concluido,
        FalhaLeitura::NaoConfirmado
    );
    let detalhe = lista.href_do_bloco(numero)?;
    bloco::resolver_link(
        instalacao,
        url,
        detalhe,
        AcaoDoSei::RelBlocoProtocoloListar,
        Some(numero),
    )?;
    let dom = arvore(html);
    let tabela = dom
        .com_id("tblBlocos")
        .next()
        .ok_or(FalhaLeitura::NaoConfirmado)?;
    let mut linhas = tabela.elementos("tr").filter(|linha| {
        linha
            .elementos("a")
            .any(|a| a.atributo("href") == Some(detalhe))
    });
    let linha = linhas.next().ok_or(FalhaLeitura::NaoConfirmado)?;
    anyhow::ensure!(linhas.next().is_none(), FalhaLeitura::NaoConfirmado);
    let mut ofertas = linha
        .elementos("a")
        .filter_map(|a| a.atributo("href"))
        .filter(|href| menciona_acao(href, ACAO));
    let href = ofertas.next().ok_or(FalhaLeitura::NaoConfirmado)?;
    anyhow::ensure!(ofertas.next().is_none(), FalhaLeitura::NaoConfirmado);
    let destino = bloco::resolver_link(instalacao, url, href, ACAO, Some(numero))?;
    let (_, consulta) = href.split_once('?').ok_or(FalhaLeitura::NaoConfirmado)?;
    let pares = ConsultaDoControlador::ler(consulta)?;
    anyhow::ensure!(
        consulta.split('&').count() == 4
            && pares.sem_chaves_repetidas()
            && pares.acao_de_origem()? == AcaoDoSei::BlocoAssinaturaListar.como_na_url(),
        FalhaLeitura::NaoConfirmado
    );
    Ok((item.clone(), destino))
}

fn reler<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade: &str,
    antes: &BlocoLido,
    envio: &mut V,
) -> anyhow::Result<()> {
    let controle = super::ler_tela_via(
        sessao.url_do_controle(),
        sessao.cookie(),
        sessao.origem(),
        |url, cookie| envio.get(url, cookie),
    )?;
    let atual = controle_reconhecido::unidade_do_controle(&controle.html)?;
    anyhow::ensure!(atual == unidade, FalhaLeitura::UnidadeInesperada);
    let url = bloco::link_do_menu(
        &controle.instalacao,
        &controle.url,
        &controle.html,
        TipoBloco::Assinatura,
    )?;
    let html = transporte::decodificar_resposta(envio.get(&url, sessao.cookie().valor()?)?)?;
    conferir_unidade(&html, unidade)?;
    let lista = bloco::ler_lista(&html, TipoBloco::Assinatura)?;
    let depois = lista
        .lista
        .itens
        .iter()
        .find(|b| b.numero == antes.numero)
        .ok_or(FalhaLeitura::NaoConfirmado)?;
    anyhow::ensure!(
        depois.tipo == antes.tipo
            && depois.estado == EstadoDoBloco::Gerado
            && depois.descricao == antes.descricao,
        FalhaLeitura::NaoConfirmado
    );
    bloco::resolver_link(
        &controle.instalacao,
        &url,
        lista.href_do_bloco(&antes.numero)?,
        AcaoDoSei::RelBlocoProtocoloListar,
        Some(&antes.numero),
    )?;
    Ok(())
}

fn executar_via<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade_esperada: Option<&str>,
    numero: &str,
    confirmar: bool,
    envio: &mut V,
) -> anyhow::Result<Previa> {
    anyhow::ensure!(
        sessao.origem() == "https://sei.test/sei",
        FalhaLeitura::NaoConfirmado
    );
    let controle = super::ler_tela_via(
        sessao.url_do_controle(),
        sessao.cookie(),
        sessao.origem(),
        |url, cookie| envio.get(url, cookie),
    )?;
    let unidade = controle_reconhecido::unidade_do_controle(&controle.html)?;
    anyhow::ensure!(
        unidade_esperada
            .is_none_or(|v| v.split_whitespace().collect::<Vec<_>>().join(" ") == unidade),
        FalhaLeitura::UnidadeInesperada
    );
    let url = bloco::link_do_menu(
        &controle.instalacao,
        &controle.url,
        &controle.html,
        TipoBloco::Assinatura,
    )?;
    let cookie = sessao.cookie().valor()?;
    let resposta = envio.get(&url, cookie)?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&resposta.mime);
    let html = transporte::decodificar_resposta(resposta)?;
    conferir_unidade(&html, &unidade)?;
    let lista = bloco::ler_lista(&html, TipoBloco::Assinatura)?;
    let filtro_consultado = !lista.lista.itens.iter().any(|b| b.numero == numero);
    let (mut bloco, destino) = if filtro_consultado {
        let filtro = super::concluir::filtro::derivar_filtro(
            &controle.instalacao,
            &TelaServida {
                url: &url,
                html: &html,
                codificacao: codificacao.ok_or(FalhaLeitura::NaoConfirmado)?,
            },
            &unidade,
        )?;
        let url_filtro = filtro.url().to_owned();
        let resposta = enviar_submissao_via(filtro, sessao.cookie(), |s, c| envio.post(s, c))?;
        let RespostaDoEnvio::Html(filtrada) = resposta else {
            return Err(FalhaLeitura::NaoConfirmado.into());
        };
        conferir_unidade(&filtrada, &unidade)?;
        projetar(&filtrada, &controle.instalacao, &url_filtro, numero)?
    } else {
        projetar(&html, &controle.instalacao, &url, numero)?
    };
    if confirmar {
        // GET mutador uma vez; 302 é dado, nunca navegação.
        let resposta = envio
            .get(&destino, cookie)
            .map_err(|e| anyhow::Error::new(e).context(AVISO))?;
        let esperado = format!(
            "controlador.php?acao=bloco_assinatura_listar&acao_origem={}",
            ACAO.como_na_url()
        );
        if resposta.status_code != 302 || resposta.localizacao.as_deref() != Some(esperado.as_str())
        {
            return Err(anyhow::Error::new(FalhaLeitura::NaoConfirmado).context(AVISO));
        }
        reler(sessao, &unidade, &bloco, envio).map_err(|e| e.context(AVISO))?;
        bloco.estado = EstadoDoBloco::Gerado;
    }
    Ok(Previa {
        unidade,
        bloco,
        alterado: confirmar,
        filtro_consultado,
    })
}

pub(super) fn executar(cli: &Cli, numero: &str, confirmar: bool) -> anyhow::Result<()> {
    let arquivos = configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let previa = executar_via(
        &sessao,
        cli.unidade.as_deref(),
        numero,
        confirmar,
        &mut EnvioHttps,
    )?;
    if cli.json {
        println!("{}", serde_json::to_string_pretty(&previa)?);
    } else if previa.alterado {
        println!(
            "IES: bloco {} reaberto na unidade {} (bancada sintética).",
            previa.bloco.numero, previa.unidade
        );
    } else {
        println!(
            "IES: prévia de reabertura do bloco {} na unidade {}. Nenhum bloco alterado. Filtro consultado: {}.",
            previa.bloco.numero, previa.unidade, previa.filtro_consultado
        );
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    fn oferta(id: &str) -> String {
        format!(
            "<a href='controlador.php?acao={}&amp;acao_origem=bloco_assinatura_listar&amp;id_bloco={id}&amp;infra_hash={HASH}'>Reabrir</a>",
            ACAO.como_na_url()
        )
    }
    fn linha(id: &str, estado: &str, oferta: &str) -> String {
        format!(
            "<tr><td><a href='controlador.php?acao=rel_bloco_protocolo_listar&amp;id_bloco={id}&amp;infra_hash={HASH}'>{id}</a></td><td>{estado}</td><td>Teste</td><td>{oferta}</td></tr>"
        )
    }
    fn testar(linhas: &str, total: usize) -> anyhow::Result<(BlocoLido, String)> {
        let html = HtmlServido::de_teste(&format!(
            "<table id='tblBlocos'><caption>Lista de Blocos ({total} registros):</caption><tr><th>Número</th><th>Estado</th><th>Descrição</th><th>Ações</th></tr>{linhas}</table>"
        ));
        let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
        projetar(
            &html,
            &origem,
            "https://sei.test/sei/controlador.php?acao=bloco_assinatura_listar",
            "007",
        )
    }

    #[test]
    fn oferta_lexical_na_mesma_linha() {
        let linhas =
            linha("007", "Concluído", &oferta("007")) + &linha("7", "Concluído", &oferta("7"));
        let (b, destino) = testar(&linhas, 2).unwrap();
        assert_eq!(b.numero, "007");
        assert!(destino.contains("id_bloco=007&"));
    }

    #[test]
    fn ofertas_incorretas_nao_sao_previa() {
        let o = oferta("007");
        for ruim in [
            String::new(),
            oferta("7"),
            format!("{o}{o}"),
            o.replace("id_bloco=007", "id_bloco=007&amp;id_bloco=7"),
            o.replace(
                "acao_origem=bloco_assinatura_listar",
                "acao_origem=bloco_interno_listar",
            ),
            o.replace("controlador.php?", "https://outra.test/controlador.php?"),
        ] {
            assert!(testar(&linha("007", "Concluído", &ruim), 1).is_err());
        }
        assert!(testar(&linha("007", "Gerado", &o), 1).is_err());
        let linhas = linha("007", "Concluído", "") + &linha("7", "Concluído", &o);
        assert!(testar(&linhas, 2).is_err());
    }
}
