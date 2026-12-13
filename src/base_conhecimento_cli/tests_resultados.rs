use super::*;

fn ler(html: &str) -> Result<(u32, Vec<Linha>), Erro> {
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    ler_resultados(&instalacao, &HtmlServido::de_teste(html), "007")
}

#[test]
fn lista_vazia_reconhecida_sem_contador_preserva_zero() {
    let (total, resultados) =
        ler(r#"<div id="conteudo"><p>Nenhum resultado encontrado</p></div>"#).unwrap();
    assert_eq!(total, 0);
    assert!(resultados.is_empty());
}

#[test]
fn lista_vazia_com_contador_positivo_e_inconsistente() {
    assert!(matches!(
        ler(
            r#"<div id="conteudo"><div class="pesquisaBarraD">3 resultados</div><p>Nenhum resultado encontrado</p></div>"#
        ),
        Err(Erro::RespostaInvalida)
    ));
}

#[test]
fn lista_com_resultado_e_contador_compativeis_permanece_normal() {
    let hash = "a".repeat(64);
    let html = format!(
        r#"<div id="conteudo"><div class="pesquisaBarraD">1 resultados</div><table><tr class="pesquisaTituloRegistro"><td><a href="controlador.php?acao=base_conhecimento_visualizar&amp;id_base_conhecimento=12&amp;infra_unidade_atual=007&amp;infra_hash={hash}">Manual</a></td></tr></table></div>"#
    );
    let (total, resultados) = ler(&html).unwrap();
    assert_eq!(total, 1);
    let [resultado] = resultados.as_slice() else {
        panic!("esperado um resultado, recebido {}", resultados.len());
    };
    assert_eq!(resultado.id, 12);
    assert_eq!(resultado.titulo, "Manual");
}

#[test]
fn barra_paginada_exibindo_intervalo_e_total_e_reconhecida() {
    let hash = "a".repeat(64);
    let html = format!(
        r#"<div id="conteudo"><div class="pesquisaBarraD">Exibindo 1 - 10 de 15</div><table><tr class="pesquisaTituloRegistro"><td><a href="controlador.php?acao=base_conhecimento_visualizar&amp;id_base_conhecimento=12&amp;infra_unidade_atual=007&amp;infra_hash={hash}">Manual</a></td></tr></table></div>"#
    );
    let (total, resultados) = ler(&html).unwrap();
    assert_eq!(total, 15);
    assert_eq!(resultados.len(), 1);
}

#[test]
fn barra_paginada_com_intervalo_inconsistente_falha() {
    let hash = "a".repeat(64);
    let html = format!(
        r#"<div id="conteudo"><div class="pesquisaBarraD">Exibindo 12 - 10 de 15</div><table><tr class="pesquisaTituloRegistro"><td><a href="controlador.php?acao=base_conhecimento_visualizar&amp;id_base_conhecimento=12&amp;infra_unidade_atual=007&amp;infra_hash={hash}">Manual</a></td></tr></table></div>"#
    );
    assert!(matches!(ler(&html), Err(Erro::RespostaInvalida)));
}
