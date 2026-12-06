//! O leitor da CLI percorre as respostas originais da caixa em R, sem HTTP externo.
use super::*;
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, conferir_cassette_ate, html_da_resposta};
use std::path::{Path, PathBuf};

#[test]
#[ignore = "exige ZIP público UnB conferido em IES_ACERVO_CACHE"]
fn replay_original_caixa_marcador_unb() {
    conferir_cassette("unb", "c1e9af3ecd35", (1, 1));
}

#[test]
#[ignore = "exige ZIP público GO conferido em IES_ACERVO_CACHE"]
fn replay_original_caixa_marcador_go() {
    conferir_cassette("go", "3073a2c5e59c", (0, 6));
}

fn conferir_cassette(origem: &str, revisao: &str, totais: (usize, usize)) {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR"));
    let card = raiz.join(format!(
        "cassettes/{origem}/marcador-listar-processos-{origem}--{revisao}.md"
    ));
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("cache do acervo"));
    let zip = ZipDoAcervo::ler(&cache.join(format!("todos-sei-cassettes-{origem}.zip"))).unwrap();
    let conferida = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    assert_eq!(conferida.instalacao, origem);
    let instalacao = gravacao::instalacao(&conferida.json).unwrap();
    let respostas = gravacao::respostas(&conferida.json);
    assert_eq!(respostas.len(), 5);
    let telas: Vec<_> = respostas
        .iter()
        .zip(["GET", "GET", "POST", "POST", "GET"])
        .map(|(passo, metodo)| {
            assert_eq!(
                (passo.metodo, passo.operacao, passo.status),
                (metodo, "procedimento_controlar", 200)
            );
            HtmlServido::de_teste(&html_da_resposta(passo.interacao).unwrap())
        })
        .collect();
    let [inicio, por_marcadores, filtrada, retorno, releitura] = telas.as_slice() else {
        panic!("sequência original de {origem}")
    };
    let atual = unidade(inicio, None).unwrap();
    for tela in [por_marcadores, filtrada, retorno, releitura] {
        unidade(tela, Some(&atual)).unwrap();
    }
    let inicial = filtro(inicio).unwrap();
    let menu = filtro(por_marcadores).unwrap();
    assert_eq!(menu.campo, inicial.campo);
    assert!(inicial.anterior.is_empty());
    assert_eq!(menu.anterior, inicial.anterior);
    let id = valor(filtrada, &menu.campo).unwrap();
    let item = marcador(por_marcadores, &id).unwrap();
    let leitura = ler_filtrada(filtrada, &atual, &menu.campo, &item).unwrap();
    assert!(leitura.completa);
    assert_eq!(item.processos_declarados, totais.0 + totais.1);
    assert_eq!(
        (
            leitura.recebidos.total_declarado,
            leitura.gerados.total_declarado
        ),
        totais
    );
    if totais.0 == 0 {
        // O original GO omite a tabela de Recebidos. O leitor só pode
        // declarar zero a partir da estrutura da categoria vazia.
        assert!(
            arvore(filtrada)
                .com_id("tblProcessosRecebidos")
                .next()
                .is_none()
        );
        assert!(leitura.recebidos.processos.is_empty());
        assert!(leitura.recebidos.faixa.is_none());
    }
    assert!(crate::controle_contexto::filtro_de_marcador_ativo(filtrada));
    for tela in [retorno, releitura] {
        confirmar_visao_por_marcadores(tela).unwrap();
        assert!(!crate::controle_contexto::filtro_de_marcador_ativo(tela));
        assert_eq!(valor(tela, &menu.campo).unwrap(), inicial.anterior);
    }
    let resposta_menu = respostas[1].interacao;
    let url = gravacao::url_sem_consulta(&conferida.json, resposta_menu);
    let mime = gravacao::mime(resposta_menu);
    let tela = TelaServida {
        url: &url,
        html: por_marcadores,
        codificacao: crate::pagina_do_controle::codificacao_da_tela(&mime).unwrap(),
    };
    for (acao, valor, tipo_esperado) in [
        (&menu.filtrar, id.as_str(), false),
        (&menu.limpar, "", true),
    ] {
        let envio = derivar_submissao_com_action(
            &OPERACAO,
            &instalacao,
            &tela,
            Some(&atual),
            &[(&menu.campo, valor)],
            Some(acao),
        )
        .unwrap();
        assert!(envio.nomes_dos_campos().contains(&menu.campo));
        assert_eq!(envio.url().contains("tipo_filtro=M"), tipo_esperado);
        let corpo = std::str::from_utf8(envio.corpo()).expect("formulário codificado em ASCII");
        assert!(
            corpo
                .split('&')
                .any(|campo| campo == format!("{}={valor}", menu.campo))
        );
    }
}
