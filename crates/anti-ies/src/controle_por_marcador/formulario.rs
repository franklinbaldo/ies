//! Formulário de Goiás para aplicar, paginar e restaurar o filtro.
use super::{CAMPO, CONTROLE, INFRA_HASH, Item, Paginas, TAMANHO_PAGINA, escapar};
use iesei::banco_cassettes::{ControleResumido, Linha};
use iesei::observacao::TabelaObservada;
use std::fmt::Write as _;

fn oculto(html: &mut String, nome: &str, valor: &str) {
    let _ = write!(
        html,
        "<input type='hidden' id='{nome}' name='{nome}' value='{}'>",
        escapar(valor)
    );
}

fn itens(html: &mut String, prefixo: &str, ids: &[&str]) {
    for (sufixo, valor) in [
        ("NroItens", ids.len().to_string()),
        ("ItemId", String::new()),
        ("Itens", ids.join(",")),
        (
            "ItensHash",
            if ids.is_empty() { "" } else { INFRA_HASH }.to_owned(),
        ),
        ("ItensSelecionados", String::new()),
    ] {
        oculto(html, &format!("hdn{prefixo}{sufixo}"), &valor);
    }
}

fn seletor(
    html: &mut String,
    posicao: &str,
    categoria: &str,
    tabela: &TabelaObservada<Linha>,
    pagina: usize,
) {
    let total = tabela
        .total_declarado
        .unwrap_or_default()
        .div_ceil(TAMANHO_PAGINA);
    if total <= 1 {
        return;
    }
    let nome = format!("sel{categoria}Paginacao{posicao}");
    let _ = write!(html, "<select id='{nome}' name='{nome}'>");
    for indice in 0..total {
        let selecionada = if indice == pagina { " selected" } else { "" };
        let _ = write!(
            html,
            "<option value='{indice}'{selecionada}>{}</option>",
            indice + 1
        );
    }
    html.push_str("</select>");
}

fn paginas_do_controle(html: &mut String, controle: &ControleResumido, paginas: Paginas) {
    let categorias = [
        ("Recebidos", &controle.recebidos, paginas.recebidos),
        ("Gerados", &controle.gerados, paginas.gerados),
    ];
    for (categoria, tabela, pagina) in categorias {
        seletor(html, "Superior", categoria, tabela, pagina);
        let ids: Vec<_> = tabela
            .linhas
            .iter()
            .map(|linha| linha.id.as_str())
            .collect();
        itens(html, categoria, &ids);
    }
    oculto(html, "hdnInfraSelecoes", "Marcadores,Recebidos,Gerados");
    for (categoria, tabela, pagina) in categorias {
        seletor(html, "Inferior", categoria, tabela, pagina);
    }
    for (categoria, _, pagina) in categorias {
        oculto(
            html,
            &format!("hdn{categoria}PaginaAtual"),
            &pagina.to_string(),
        );
        oculto(html, &format!("hdn{categoria}HashCriterios"), INFRA_HASH);
    }
}

pub(super) fn html(
    id: &str,
    catalogo: Option<&[Item]>,
    filtrado: Option<&ControleResumido>,
    paginas: Paginas,
) -> String {
    let mut html = format!(
        "<a href='{CONTROLE}&amp;tipo_filtro=M&amp;infra_hash={INFRA_HASH}'>Ver por marcadores</a>"
    );
    let filtro = if catalogo.is_some() {
        "&amp;tipo_filtro=M"
    } else {
        "&amp;tipo_filtro="
    };
    let _ = write!(
        html,
        "<form id='frmProcedimentoControlar' method='post' action='{CONTROLE}&amp;acao_origem=procedimento_controlar{filtro}&amp;infra_hash={INFRA_HASH}'>"
    );
    if let Some(catalogo) = catalogo {
        let ids: Vec<_> = catalogo.iter().map(|item| item.id.as_str()).collect();
        itens(&mut html, "Marcadores", &ids);
        oculto(&mut html, "hdnInfraSelecoes", "Marcadores");
        oculto(&mut html, "hdnMarcadoresCampoOrd", "1");
        oculto(&mut html, "hdnMarcadoresTipoOrd", "ASC");
    } else if let Some(controle) = filtrado {
        paginas_do_controle(&mut html, controle, paginas);
    }
    for (nome, valor) in [
        ("hdnTipoVisualizacao", "R"),
        ("hdnExibirRecebidos", "S"),
        ("hdnExibirGerados", "S"),
        ("hdnMeusProcessos", "N"),
        ("hdnIdBloco", ""),
    ] {
        oculto(&mut html, nome, valor);
    }
    html.push_str("<input type='text' name='txtBloco' value=''>");
    for (nome, valor) in [
        (CAMPO, id),
        ("hdnIdTipoProcedimento110000001", ""),
        ("hdnIdTipoPrioridade110000001", ""),
        ("hdnFlagControleProcessos", "1"),
    ] {
        oculto(&mut html, nome, valor);
    }
    let _ = write!(
        html,
        "</form><script>function filtrarMarcador(idMarcador) {{
           var frm = document.getElementById('frmProcedimentoControlar');
           document.getElementById('{CAMPO}').value = idMarcador;
           if (idMarcador == null) {{ frm.action = '{CONTROLE}&acao_origem=procedimento_controlar&tipo_visualizacao=R&tipo_filtro=M&infra_hash={INFRA_HASH}'; }}
           else {{ frm.action = '{CONTROLE}&acao_origem=procedimento_controlar&tipo_visualizacao=R&infra_hash={INFRA_HASH}'; }}
           frm.submit();
         }}</script>"
    );
    html
}
