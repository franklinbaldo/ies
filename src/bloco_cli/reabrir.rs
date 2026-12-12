//! Candidato posterior a #967: cliente de reabertura sintética.
//! Compor com backend Polvo R501. Não é replay do SEI real.
use super::{EnvioDoControle, EnvioHttps, FalhaLeitura, ReferenciasDaSessao, abertura::Abertura};
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco::{self, BlocoLido, ListaComLinks, TipoBloco};
use crate::bloco_estado::EstadoDoBloco;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::{ConsultaDoControlador, menciona_acao};
use crate::formulario_web::{RespostaDoEnvio, TelaServida, enviar_submissao_via};
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::tela_html::{HtmlServido, arvore};
use crate::{Cli, configuracao, controle_contexto};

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
    lista: &ListaComLinks,
    instalacao: &Instalacao,
    url: &str,
    numero: &str,
) -> anyhow::Result<(BlocoLido, AcaoDoSei, String)> {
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
    let mut ofertas = linha.elementos("a").filter_map(|a| {
        let href = a.atributo("href")?;
        if menciona_acao(href, AcaoDoSei::BlocoReabrir) {
            Some((AcaoDoSei::BlocoReabrir, href))
        } else if menciona_acao(href, ACAO) {
            Some((ACAO, href))
        } else {
            None
        }
    });
    let (acao_usada, href) = ofertas.next().ok_or(FalhaLeitura::NaoConfirmado)?;
    anyhow::ensure!(ofertas.next().is_none(), FalhaLeitura::NaoConfirmado);
    let destino = bloco::resolver_link(instalacao, url, href, acao_usada, Some(numero))?;
    let (_, consulta) = href.split_once('?').ok_or(FalhaLeitura::NaoConfirmado)?;
    let pares = ConsultaDoControlador::ler(consulta)?;
    anyhow::ensure!(
        pares.sem_chaves_repetidas()
            && pares.acao_de_origem()? == AcaoDoSei::BlocoAssinaturaListar.como_na_url(),
        FalhaLeitura::NaoConfirmado
    );
    Ok((item.clone(), acao_usada, destino))
}

fn reler<V: EnvioDoControle>(
    abertura: &mut Abertura<'_, '_, V>,
    unidade: &str,
    antes: &BlocoLido,
) -> anyhow::Result<()> {
    let (_, instalacao, tela) = super::acao_lista::abrir_lista_assinatura_para_alvo(
        abertura,
        Some(unidade),
        &antes.numero,
    )?;
    let depois = tela
        .lista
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
        &instalacao,
        &tela.url,
        tela.lista.href_do_bloco(&antes.numero)?,
        AcaoDoSei::RelBlocoProtocoloListar,
        Some(&antes.numero),
    )?;
    Ok(())
}

fn executar_via<V: EnvioDoControle>(
    mut abertura: Abertura<'_, '_, V>,
    unidade_esperada: Option<&str>,
    numero: &str,
    confirmar: bool,
) -> anyhow::Result<Previa> {
    let sessao = abertura.sessao;
    let (unidade, aberta) = abertura.lista(TipoBloco::Assinatura, unidade_esperada)?;
    let tela = aberta.tela;
    let cookie = sessao.cookie().valor()?;
    conferir_unidade(&tela.html, &unidade)?;
    let lista = aberta.lista;
    let filtro_consultado = !lista.lista.itens.iter().any(|b| b.numero == numero);
    let (mut bloco, acao_usada, destino) = if filtro_consultado {
        let filtro = super::concluir::filtro::derivar_filtro(
            &tela.instalacao,
            &TelaServida {
                url: &tela.url,
                html: &tela.html,
                codificacao: crate::pagina_do_controle::codificacao_da_tela(&tela.mime)
                    .ok_or(FalhaLeitura::NaoConfirmado)?,
            },
            &unidade,
        )?;
        let url_filtro = filtro.url().to_owned();
        let resposta =
            enviar_submissao_via(filtro, sessao.cookie(), |s, c| abertura.envio.post(s, c))?;
        let RespostaDoEnvio::Html(filtrada) = resposta else {
            return Err(FalhaLeitura::NaoConfirmado.into());
        };
        conferir_unidade(&filtrada, &unidade)?;
        let lista_filtrada = bloco::ler_lista(&filtrada, TipoBloco::Assinatura)?;
        projetar(
            &filtrada,
            &lista_filtrada,
            &tela.instalacao,
            &url_filtro,
            numero,
        )?
    } else {
        projetar(&tela.html, &lista, &tela.instalacao, &tela.url, numero)?
    };
    if confirmar {
        // GET mutador uma vez; 302 é dado, nunca navegação.
        let resposta = abertura
            .envio
            .get(&destino, cookie)
            .map_err(|e| anyhow::Error::new(e).context(AVISO))?;
        if resposta.status_code != 302
            || !super::acao_lista::location_lista_assinatura_ok(
                resposta.localizacao.as_deref(),
                &destino,
                acao_usada,
            )
        {
            return Err(anyhow::Error::new(FalhaLeitura::NaoConfirmado).context(AVISO));
        }
        reler(&mut abertura, &unidade, &bloco).map_err(|e| e.context(AVISO))?;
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
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let previa = executar_via(
        Abertura::nova(&sessao, &colheita, &mut EnvioHttps),
        cli.unidade.as_deref(),
        numero,
        confirmar,
    )?;
    if cli.json {
        println!("{}", serde_json::to_string_pretty(&previa)?);
    } else if previa.alterado {
        println!(
            "IES: bloco {} reaberto na unidade {}.",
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
    fn testar(linhas: &str, total: usize) -> anyhow::Result<(BlocoLido, AcaoDoSei, String)> {
        let html = HtmlServido::de_teste(&format!(
            "<table id='tblBlocos'><caption>Lista de Blocos ({total} registros):</caption><tr><th>Número</th><th>Estado</th><th>Descrição</th><th>Ações</th></tr>{linhas}</table>"
        ));
        let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let lista = bloco::ler_lista(&html, TipoBloco::Assinatura)?;
        projetar(
            &html,
            &lista,
            &origem,
            "https://sei.test/sei/controlador.php?acao=bloco_assinatura_listar",
            "007",
        )
    }

    #[test]
    fn oferta_lexical_na_mesma_linha() {
        let linhas =
            linha("007", "Concluído", &oferta("007")) + &linha("7", "Concluído", &oferta("7"));
        let (b, _, destino) = testar(&linhas, 2).unwrap();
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
