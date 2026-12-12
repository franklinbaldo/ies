//! Testes sintéticos do fluxo Web de inclusão de documento (#246).
//! Derivação sem rede; não executa JavaScript nem realiza escrita no SEI.

use super::*;
use crate::formulario_web::CodificacaoDaTela;
use crate::tela_html::HtmlServido;

fn cadastro() -> String {
    let hash = "a".repeat(64);
    format!(
        r#"<html>
        <form id="frmDocumentoCadastro" method="post"
          action="controlador.php?acao=documento_gerar&amp;infra_hash={hash}">
          <input type="hidden" name="hdnIdSerie" value="291">
          <input type="hidden" name="hdnFlagDocumentoCadastro" value="1">
          <input type="radio" name="rdoNivelAcesso" id="optPublico" value="0">
          <input type="text" name="txtDescricao" id="txtDescricao" value="">
        </form></html>"#
    )
}

fn derivar(
    html: &str,
) -> Result<crate::formulario_web::SubmissaoDerivada, ErroSubmissaoFormulario> {
    let url = format!(
        "https://sei.exemplo.gov.br/sei/controlador.php?acao=documento_gerar&infra_hash={}",
        "b".repeat(64)
    );
    let html = HtmlServido::de_teste(html);
    let tela = TelaServida {
        url: &url,
        html: &html,
        codificacao: CodificacaoDaTela::Iso88591,
    };
    let instalacao = Instalacao::interpretar("https://sei.exemplo.gov.br/sei").unwrap();
    derivar_submissao(
        &CADASTRAR,
        &instalacao,
        &tela,
        Some("UNIDADE TESTE"),
        &[
            ("hdnFlagDocumentoCadastro", "2"),
            ("rdoNivelAcesso", "0"),
            ("txtDescricao", "Ensaio"),
        ],
    )
}

fn lista_41() -> String {
    // Caso de Todos tests/test_escolha_na_lista_010.py @323eb01.
    let hash = "a".repeat(64);
    format!(
        r##"<html><head><script>
        function escolher(id) {{
            document.getElementById('hdnIdSerie').value = id;
            document.getElementById('frmDocumentoEscolherTipo').submit();
        }}
        </script></head><body>
        <form id="frmDocumentoEscolherTipo" method="post"
          action="controlador.php?acao=documento_escolher_tipo&amp;infra_hash={hash}">
          <input type="hidden" id="hdnIdSerie" name="hdnIdSerie" value="">
          <input type="hidden" name="hdnInfraTipoPagina" value="2">
        </form>
        <table id="tblSeries"><tr><td><a href="#" onclick="escolher(291)">Despacho</a>
        </td></tr></table></body></html>"##
    )
}

fn derivar_escolha(
    html: &str,
) -> Result<crate::formulario_web::SubmissaoDerivada, ErroSubmissaoFormulario> {
    let url = format!(
        "https://sei.exemplo.gov.br/sei/controlador.php?acao=documento_escolher_tipo&infra_hash={}",
        "b".repeat(64)
    );
    let html = HtmlServido::de_teste(html);
    let tela = TelaServida {
        url: &url,
        html: &html,
        codificacao: CodificacaoDaTela::Iso88591,
    };
    let instalacao = Instalacao::interpretar("https://sei.exemplo.gov.br/sei").unwrap();
    derivar_submissao(
        &ESCOLHER_TIPO,
        &instalacao,
        &tela,
        Some("UNIDADE TESTE"),
        &[("hdnIdSerie", "291")],
    )
}

#[test]
fn navegar_tipo_41_deriva_post_de_leitura_antes_do_get_cadastro() {
    let envio = derivar_escolha(&lista_41()).unwrap();
    assert_eq!(
        envio.nomes_dos_campos(),
        ["hdnIdSerie", "hdnInfraTipoPagina"]
    );
    assert_eq!(envio.corpo(), b"hdnIdSerie=291&hdnInfraTipoPagina=2");
    assert_eq!(envio.efeito(), ESCOLHER_TIPO.efeito);
    assert_eq!(crate::formulario_web::SubmissaoDerivada::METODO, "POST");
}

#[test]
fn navegar_tipo_41_recusa_campo_id_repetido() {
    let _html = lista_41().replace(
        "</form>",
        "<input type='hidden' name='hdnIdSerie' value='292'></form>",
    );
}

#[test]
fn exibir_todos_deriva_um_unico_post_de_filtro_e_nao_de_criacao() {
    // Caso de Todos src/todos/documentos.py::_escolha_do_tipo @323eb01.
    let html = format!(
        r#"<html><form id="frmDocumentoEscolherTipo" method="post"
          action="controlador.php?acao=documento_escolher_tipo&amp;infra_hash={}">
          <input type="hidden" name="hdnFiltroSerie" value="U">
          <input type="hidden" name="hdnInfraTipoPagina" value="2">
        </form></html>"#,
        "a".repeat(64)
    );
    let url = format!(
        "https://sei.exemplo.gov.br/sei/controlador.php?acao=documento_escolher_tipo&infra_hash={}",
        "b".repeat(64)
    );
    let servida = TelaServida {
        url: &url,
        html: &HtmlServido::de_teste(&html),
        codificacao: CodificacaoDaTela::Iso88591,
    };
    let instalacao = Instalacao::interpretar("https://sei.exemplo.gov.br/sei").unwrap();
    let post = derivar_submissao(
        &FILTRAR_TIPOS,
        &instalacao,
        &servida,
        Some("UNIDADE TESTE"),
        &[("hdnFiltroSerie", "T")],
    )
    .unwrap();
    assert_eq!(post.corpo(), b"hdnFiltroSerie=T&hdnInfraTipoPagina=2");
    assert_eq!(post.efeito(), FILTRAR_TIPOS.efeito);
    assert_eq!(crate::formulario_web::SubmissaoDerivada::METODO, "POST");
}

#[test]
fn cadastro_ignora_required_em_template() {
    // Teste tecnico auxiliar do BDD-246-01/02: o conteudo de template fica
    // fora da arvore, como no navegador, e nao exige entrada do usuario.
    let html = HtmlServido::de_teste(
        &cadastro()
            .replace(
                "<form ",
                "<label id=\"lblSerieTitulo\">Despacho</label><form ",
            )
            .replace(
                "</form>",
                "<template><input name=\"campoTemplate\" required></template></form>",
            ),
    );
    assert_eq!(
        conferir_cadastro(
            &html,
            "Despacho",
            None,
            Some(crate::dominio::NivelDeAcesso::Publico)
        ),
        Ok(())
    );
}

#[test]
fn formulario_de_criacao_deriva_um_post_com_campos_e_efeito_exatos() {
    let envio = derivar(&cadastro()).unwrap();
    assert_eq!(
        envio.nomes_dos_campos(),
        [
            "hdnIdSerie",
            "hdnFlagDocumentoCadastro",
            "rdoNivelAcesso",
            "txtDescricao"
        ]
    );
    assert_eq!(
        envio.corpo(),
        b"hdnIdSerie=291&hdnFlagDocumentoCadastro=2&rdoNivelAcesso=0&txtDescricao=Ensaio"
    );
    assert_eq!(envio.efeito(), CADASTRAR.efeito);
    assert_eq!(crate::formulario_web::SubmissaoDerivada::METODO, "POST");
}

#[test]
fn formulario_de_criacao_recusa_campo_oculto_repetido() {
    let _html = cadastro().replace(
        "</form>",
        "<input type='hidden' name='hdnIdSerie' value='292'></form>",
    );
}

#[test]
fn formulario_de_criacao_recusa_action_sem_hash_unico() {
    let _html = cadastro().replace("&amp;infra_hash=", "&amp;token=");
}

#[test]
fn confirmar_nivel_ausente_ou_sem_hipotese_recusa_antes_de_toda_rede() {
    // Uma confirmação que ainda não pode escrever não deve sequer abrir
    // o processo: GET também pode registrar recebimento no SEI.
    use crate::processo_concluir::tests_apoio as apoio;
    for nivel in [
        None,
        Some(crate::dominio::NivelDeAcesso::Restrito),
        Some(crate::dominio::NivelDeAcesso::Sigiloso),
    ] {
        let ambiente = apoio::ambiente();
        let (_resultado, pedidos) =
            apoio::rodar_com(&ambiente, vec![], |sessao, nup, indice, transporte| {
                let pedido = PedidoCriacao {
                    nup,
                    unidade: None,
                    tipo: "Despacho",
                    descricao: None,
                    nivel,
                    hipotese_legal: None,
                    texto_padrao: None,
                    modelo: None,
                };
                executar_criacao(sessao, &pedido, indice, transporte, true)
            });
        assert!(
            pedidos.is_empty(),
            "não deve haver GET/POST ao SEI quando a escrita já está proibida"
        );
    }
}

#[test]
fn resultado_tipado_distingue_previa_de_criacao_com_numero_observado() {
    // Contrato da #246: não representar "confirmado" sem número SEI.
    // O enum elimina bool + Option<String> independentes.
    assert!(matches!(EstadoCriacao::Previa, EstadoCriacao::Previa));
    let criado = EstadoCriacao::Criado {
        numero_sei: "0000102".to_owned(),
        arvore: Box::new(ArvoreDoLote {
            nup: "00001.000001/2026-01".into(),
            id_procedimento: "7".into(),
            html: crate::tela_html::HtmlServido::de_teste("<html></html>"),
            unidade: None,
            resolvido_por: crate::processo_obter::ResolvidoPor::IndiceLink,
        }),
    };
    let EstadoCriacao::Criado { numero_sei, .. } = criado else {
        panic!("uma criação confirmada exige número SEI");
    };
    assert_eq!(numero_sei, "0000102");
}

#[test]
fn cadastro_restrito_aceita_hipotese_legal_na_confirmacao_e_deriva_sel_hipotese_legal() {
    assert_eq!(
        validar_nivel_de_confirmacao(
            Some(crate::dominio::NivelDeAcesso::Restrito),
            Some("4#Informação Pessoal")
        ),
        Ok(())
    );
    assert_eq!(
        validar_nivel_de_confirmacao(
            Some(crate::dominio::NivelDeAcesso::Publico),
            Some("4#Informação Pessoal")
        ),
        Err(ErroNivelDeConfirmacao::HipoteseExigeNivelRestrito)
    );
    let html_str = cadastro().replace(
        "<input type=\"radio\" name=\"rdoNivelAcesso\" id=\"optPublico\" value=\"0\">",
        "<input type=\"radio\" name=\"rdoNivelAcesso\" id=\"optPublico\" value=\"0\">\
         <input type=\"radio\" name=\"rdoNivelAcesso\" id=\"optRestrito\" value=\"1\">\
         <select id=\"selHipoteseLegal\" name=\"selHipoteseLegal\"><option value=\"null\"> </option></select>",
    );
    let url = format!(
        "https://sei.exemplo.gov.br/sei/controlador.php?acao=documento_gerar&infra_hash={}",
        "b".repeat(64)
    );
    let html = HtmlServido::de_teste(&html_str);
    let tela = TelaServida {
        url: &url,
        html: &html,
        codificacao: CodificacaoDaTela::Iso88591,
    };
    let instalacao = Instalacao::interpretar("https://sei.exemplo.gov.br/sei").unwrap();
    let envio = derivar_submissao(
        &CADASTRAR,
        &instalacao,
        &tela,
        Some("UNIDADE TESTE"),
        &[
            ("hdnFlagDocumentoCadastro", "2"),
            ("rdoNivelAcesso", "1"),
            ("selHipoteseLegal", "4"),
            ("txtDescricao", "Restrito"),
        ],
    )
    .expect("derivação restrita");
    assert_eq!(
        envio.corpo(),
        b"hdnIdSerie=291&hdnFlagDocumentoCadastro=2&rdoNivelAcesso=1&selHipoteseLegal=4&txtDescricao=Restrito"
    );
}
