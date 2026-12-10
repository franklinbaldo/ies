use super::*;

const ROTULO: &str = "Contato documental";

#[test]
fn busca_documental_guarda_o_autocomplete_para_consultar_contatos() {
    let [frio, aquecido] = [false, true].map(|indice| {
        let pasta = Pasta::nova_com_indice();
        let modo = Abertura::OfertaDocumental { indice };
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

        let custo_contatos = if indice { 1 } else { 3 };
        let contatos = executar_requisicoes(
            &pasta,
            &["--json", "contato", "buscar", ROTULO],
            estado,
            custo_contatos,
            modo,
        );
        assert!(
            contatos.status.success(),
            "{}",
            String::from_utf8_lossy(&contatos.stderr)
        );
        let contatos: Value = serde_json::from_slice(&contatos.stdout).unwrap();
        assert_eq!(contatos["requisicoes"], custo_contatos);
        assert_eq!(contatos["sugestoes"].as_array().unwrap().len(), 1);
        assert_eq!(contatos["sugestoes"][0]["id"], "007");
        assert_eq!(contatos["sugestoes"][0]["rotulo"], ROTULO);
        3 + custo_contatos
    });
    assert_eq!(frio, 6);
    assert_eq!(aquecido, 4);
}
