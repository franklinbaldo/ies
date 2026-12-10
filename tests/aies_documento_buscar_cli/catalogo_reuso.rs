use super::*;

const ROTULO: &str = "Contato documental";

#[test]
fn busca_documental_guarda_o_autocomplete_para_consultar_contatos() {
    let pasta = Pasta::nova_com_indice();
    let modo = Abertura::OfertaDocumental { indice: true };
    let estado = EstadoDeBusca::PaginasComContatoDocumental;
    let busca = executar_requisicoes(
        &pasta,
        &["--json", "documento", "buscar", TERMO_PAGINADO],
        estado,
        3,
        modo,
    );
    assert!(
        busca.status.success(),
        "{}",
        String::from_utf8_lossy(&busca.stderr)
    );
    let busca: Value = serde_json::from_slice(&busca.stdout).unwrap();
    assert_eq!(busca["requisicoes"], 3);
    assert_eq!(busca["resultado"], "lista");
    let primeira = busca["requisicoes"].as_u64().unwrap();

    // Baseline #1589, no captura de autocomplete ao ler o formulário.
    let contatos = executar_requisicoes(
        &pasta,
        &["--json", "contato", "buscar", ROTULO],
        estado,
        2,
        modo,
    );
    assert!(
        contatos.status.success(),
        "{}",
        String::from_utf8_lossy(&contatos.stderr)
    );
    let contatos: Value = serde_json::from_slice(&contatos.stdout).unwrap();
    assert_eq!(contatos["requisicoes"], 2);
    assert_eq!(contatos["sugestoes"].as_array().unwrap().len(), 1);
    assert_eq!(contatos["sugestoes"][0]["id"], "007");
    assert_eq!(contatos["sugestoes"][0]["rotulo"], ROTULO);
    let seguinte = contatos["requisicoes"].as_u64().unwrap();
    assert_eq!(primeira + seguinte, 5);
}
