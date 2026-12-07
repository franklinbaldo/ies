//! Releitura do ciclo de disponibilidade e devolução observado na UFRJ.
//! O acervo guarda metadados de requisição e respostas, sem corpos dos POSTs.
use super::{TipoBloco, gravacao, html_da_resposta, ler_lista, publicar};
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco::{ListaComLinks, escopo_criacao, resolver_link};
use crate::bloco_estado::EstadoDoBloco;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::controle_reconhecido::unidade_do_controle;
use crate::legenda::Faixa;
use crate::tela_html::{HtmlServido, arvore};
use std::path::{Path, PathBuf};

fn html(resposta: &gravacao::Resposta<'_>) -> HtmlServido {
    HtmlServido::de_teste(&html_da_resposta(resposta.interacao).expect("HTML original"))
}

fn lista_completa(resposta: &gravacao::Resposta<'_>, total: usize) -> ListaComLinks {
    let html = html(resposta);
    assert!(escopo_criacao(&html), "filtros dos blocos da unidade");
    let lida = ler_lista(&html, TipoBloco::Assinatura).expect("lista original");
    assert_eq!(lida.lista.total_declarado, total);
    assert_eq!(lida.lista.itens.len(), total);
    assert_eq!(
        lida.lista.faixa_observada,
        Some(Faixa {
            inicio: 1,
            fim: total
        })
    );
    lida
}

fn destino<'a>(resposta: &gravacao::Resposta<'a>, acao: &str) -> ConsultaDoControlador<'a> {
    assert!(gravacao::corpo(resposta.interacao).is_empty());
    let local = gravacao::localizacao(resposta.interacao).expect("Location original");
    let consulta = ConsultaDoControlador::da_url(local.split_once('?').map(|(_, query)| query))
        .expect("Location com consulta canônica");
    assert_eq!(consulta.acao(), Ok(acao));
    consulta
}

fn conferir_filtro_vazio(resposta: &gravacao::Resposta<'_>, numero: &str) {
    let html = html(resposta);
    let dom = arvore(&html);
    let formularios: Vec<_> = dom.com_id("frmBlocoLista").collect();
    let [formulario] = formularios.as_slice() else {
        panic!("formulário de filtro não é único");
    };
    let controle = |nome| {
        let mut encontrados = formulario
            .elementos("input")
            .filter(|no| no.atributo("name") == Some(nome));
        let no = encontrados.next().expect("controle do filtro");
        assert!(encontrados.next().is_none());
        assert!(!no.presente("disabled"));
        no
    };
    assert!(controle("txtPalavrasPesquisaBloco").atributo("value") == Some(numero));
    assert_eq!(controle("hdnMeusBlocos").atributo("value"), Some("T"));
    for nome in [
        "chkSinEstadoGerado",
        "chkSinEstadoDisponibilizado",
        "chkSinEstadoRecebido",
        "chkSinEstadoRetornado",
        "chkSinEstadoConcluido",
    ] {
        let caixa = controle(nome);
        assert_eq!(caixa.atributo("type"), Some("checkbox"));
        assert!(caixa.presente("checked"));
    }
    let lida = ler_lista(&html, TipoBloco::Assinatura).expect("resposta vazia do filtro");
    assert_eq!(lida.lista.total_declarado, 0);
    assert!(lida.lista.itens.is_empty());
    assert!(lida.lista.faixa_observada.is_none());
}

#[test]
#[ignore = "ZIP UFRJ verificado em IES_ACERVO_CACHE, somente offline"]
fn replay_da_devolucao_de_bloco_ufrj_no_acervo() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/ufrj/bloco-devolver-ufrj--5ec0a808f72d.md");
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).expect("ZIP do card")))
        .expect("ZIP UFRJ no cache");
    let gravada = conferir_cassette_ate(&card, &zip, 20_000_000).expect("integridade da gravação");
    assert_eq!(gravada.instalacao, "ufrj");
    let json = &gravada.json;
    let respostas = gravacao::respostas(json);
    let [
        controle_inicial,
        criar,
        gerado,
        disponibilizar,
        distribuido,
        ir_receptora,
        controle_receptora,
        recebido,
        devolver,
        apos_devolucao,
        filtro_vazio,
        voltar_geradora,
        controle_final,
        retornado,
    ] = [1, 19, 35, 36, 37, 40, 42, 44, 45, 46, 48, 54, 56, 57].map(|passo| &respostas[passo - 1]);
    for (r, metodo, acao, status) in [
        (controle_inicial, "GET", "procedimento_controlar", 200),
        (criar, "POST", "bloco_assinatura_cadastrar", 302),
        (gerado, "GET", "bloco_assinatura_listar", 200),
        (disponibilizar, "POST", "bloco_disponibilizar", 302),
        (distribuido, "GET", "bloco_assinatura_listar", 200),
        (ir_receptora, "POST", "infra_trocar_unidade", 302),
        (controle_receptora, "GET", "procedimento_controlar", 200),
        (recebido, "GET", "bloco_assinatura_listar", 200),
        (devolver, "POST", "bloco_retornar", 302),
        (apos_devolucao, "GET", "bloco_assinatura_listar", 200),
        (filtro_vazio, "POST", "bloco_assinatura_listar", 200),
        (voltar_geradora, "POST", "infra_trocar_unidade", 302),
        (controle_final, "GET", "procedimento_controlar", 200),
        (retornado, "GET", "bloco_assinatura_listar", 200),
    ] {
        assert_eq!(
            (r.metodo, r.operacao, r.status),
            (metodo, acao, status),
            "passo {}",
            r.passo + 1
        );
        assert!(!r.interacao["request"].as_object().is_some_and(|req| {
            req.keys()
                .any(|chave| chave.contains("body") || chave.contains("post_data"))
        }));
    }
    for acao in ["bloco_disponibilizar", "bloco_retornar"] {
        assert_eq!(
            respostas
                .iter()
                .filter(|r| r.metodo == "POST" && r.operacao == acao)
                .count(),
            1,
            "POST {acao} singular na gravação"
        );
    }
    let criacao = gravacao::localizacao(criar.interacao).expect("Location da criação");
    let url_criacao = gravacao::url_sem_consulta(json, criar.interacao);
    let numero = crate::bloco_cli::criar::id_do_aceite(criacao, &url_criacao)
        .expect("identidade lexical publicada na criação");

    let geradora = unidade_do_controle(&html(controle_inicial)).expect("Controle inicial");
    let receptora = unidade_do_controle(&html(controle_receptora)).expect("Controle receptor");
    let unidade_final = unidade_do_controle(&html(controle_final)).expect("Controle da volta");
    assert!(geradora != receptora && geradora == unidade_final);
    let ids_geradora = gravacao::parametro(controle_inicial.interacao, "infra_unidade_atual");
    let ids_receptora = gravacao::parametro(controle_receptora.interacao, "infra_unidade_atual");
    let [id_geradora] = ids_geradora.as_slice() else {
        panic!("unidade inicial ambígua")
    };
    let [id_receptora] = ids_receptora.as_slice() else {
        panic!("unidade receptora ambígua")
    };
    assert!(id_geradora != id_receptora);
    for (r, id) in [
        (gerado, id_geradora),
        (disponibilizar, id_geradora),
        (distribuido, id_geradora),
        (recebido, id_receptora),
        (devolver, id_receptora),
        (apos_devolucao, id_receptora),
        (filtro_vazio, id_receptora),
        (controle_final, id_geradora),
        (retornado, id_geradora),
    ] {
        assert!(gravacao::parametro(r.interacao, "infra_unidade_atual") == [*id]);
    }
    for (r, id) in [(ir_receptora, id_receptora), (voltar_geradora, id_geradora)] {
        let loc = destino(r, "procedimento_controlar");
        assert!(loc.unico("infra_unidade_atual") == Ok(*id));
    }
    for (r, id) in [(disponibilizar, id_geradora), (devolver, id_receptora)] {
        let loc = destino(r, "bloco_assinatura_listar");
        assert_eq!(loc.acao_de_origem(), Ok(r.operacao));
        assert!(loc.unico("infra_unidade_atual") == Ok(*id));
    }

    let gerados = lista_completa(gerado, 6);
    let distribuidos = lista_completa(distribuido, 6);
    let recebidos = lista_completa(recebido, 38);
    let depois = lista_completa(apos_devolucao, 37);
    let retornados = lista_completa(retornado, 6);
    for (lida, estado) in [
        (&gerados, EstadoDoBloco::Gerado),
        (&distribuidos, EstadoDoBloco::Disponibilizado),
        (&recebidos, EstadoDoBloco::Recebido),
        (&retornados, EstadoDoBloco::Retornado),
    ] {
        assert!(
            lida.lista
                .itens
                .iter()
                .any(|b| b.numero == numero && b.estado == estado),
            "estado publicado {estado:?}"
        );
    }
    assert!(
        recebidos
            .lista
            .itens
            .iter()
            .filter(|b| b.numero != numero)
            .eq(&depois.lista.itens),
        "releitura receptora deve preservar os vizinhos e retirar só o bloco devolvido"
    );
    conferir_filtro_vazio(filtro_vazio, numero);

    let html_recebido = html(recebido);
    let dom = arvore(&html_recebido);
    let tabela = dom.com_id("tblBlocos").next().expect("tabela receptora");
    let detalhe = recebidos
        .href_do_bloco(numero)
        .expect("detalhe do bloco recebido");
    let instalacao = gravacao::instalacao(json).expect("instalação da gravação");
    let url_lista = gravacao::url_sem_consulta(json, recebido.interacao);
    assert!(
        resolver_link(
            &instalacao,
            &url_lista,
            detalhe,
            AcaoDoSei::RelBlocoProtocoloListar,
            Some(numero)
        )
        .is_ok(),
        "detalhe recebido associado ao mesmo bloco"
    );
    let linhas: Vec<_> = tabela
        .elementos("tr")
        .filter(|linha| {
            linha
                .elementos("a")
                .any(|a| a.atributo("href") == Some(detalhe))
        })
        .collect();
    let [linha] = linhas.as_slice() else {
        panic!("linha receptora ambígua")
    };
    let mut ofertas = linha
        .elementos("a")
        .filter_map(|a| a.atributo("onclick"))
        .filter(|acao| acao.contains("acaoRetornarBloco"));
    let retorno = format!("acaoRetornarBloco('{numero}');");
    assert!(ofertas.next() == Some(retorno.as_str()) && ofertas.next().is_none());

    publicar(
        "Na UFRJ, a geradora mostrou Gerado, Disponibilizado e Retornado para o mesmo bloco. A receptora mostrou Recebido com oferta de devolução, depois retirou só o alvo da lista (38 → 37). O filtro por número em todos os estados veio vazio. Os dois POSTs devolveram 302 para a lista, com resposta sem corpo. O acervo não reteve os corpos de requisição.",
    );
}
