//! Vista S/N do catálogo; o POST só altera o filtro da sessão sintética.
use super::{Escopo, Item, barra};
use crate::processo_envio::{campo_unico, pares};
use crate::{Estado, Resposta, escapar, parametro_unico, protocolo_sintetico::INFRA_HASH};
use rusqlite::{Connection, OptionalExtension, params};
use std::fmt::Write as _;

const CAMPO: &str = "hdnMarcadoresFiltro";

fn consultar(banco: &Connection, e: Escopo<'_>) -> rusqlite::Result<Option<String>> {
    // Bancadas antigas e a família mista não precisam de estado S/N.
    let existe: bool = banco.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='marcador_catalogo_vista')",
        [],
        |r| r.get(0),
    )?;
    if !existe {
        return Ok(None);
    }
    banco
        .query_row(
            "SELECT filtro FROM marcador_catalogo_vista
             WHERE origem=?1 AND cenario=?2 AND unidade=?3",
            params![e.origem, e.cenario, e.unidade],
            |r| r.get(0),
        )
        .optional()
}

fn selecionar<'a>(itens: &'a [Item], filtro: &str) -> Vec<&'a Item> {
    itens
        .iter()
        .filter(|m| m.ativo == (filtro == "S"))
        .collect()
}

fn ocultos<'a>(filtro: &'a str, quantidade: &'a str) -> [(&'static str, &'a str); 10] {
    [
        ("hdnInfraTipoPagina", "1"),
        (CAMPO, filtro),
        ("hdnInfraNroItens", quantidade),
        ("hdnInfraItemId", ""),
        ("hdnInfraItens", ""),
        ("hdnInfraItensHash", ""),
        ("hdnInfraItensSelecionados", ""),
        ("hdnInfraSelecoes", ""),
        ("hdnInfraCampoOrd", ""),
        ("hdnInfraTipoOrd", ""),
    ]
}

fn html(unidade: &str, itens: &[Item], filtro: &str, post: bool) -> String {
    let mut pagina = barra(unidade);
    let selecionados = selecionar(itens, filtro);
    let n = selecionados.len();
    let inativos = filtro == "N";
    let outro = if inativos { "S" } else { "N" };
    let rotulo = if inativos { "Ativos" } else { "Inativos" };
    let acao = format!("controlador.php?acao=marcador_listar&infra_hash={INFRA_HASH}");
    write!(
        pagina,
        "<script>function filtrar(sinAtivos) {{
          document.getElementById('hdnMarcadoresFiltro').value = sinAtivos;
          document.getElementById('frmMarcadorLista').action = '{acao}';
          document.getElementById('frmMarcadorLista').submit();
        }}</script><form id='frmMarcadorLista' method='post' action='{}'>",
        escapar(&acao)
    )
    .expect("String");
    for (nome, valor) in ocultos(filtro, &n.to_string()) {
        write!(
            pagina,
            "<input type='hidden' id='{nome}' name='{nome}' value='{}'>",
            escapar(valor)
        )
        .expect("String");
    }
    write!(
        pagina,
        "<a href='#' onclick=\"filtrar('{outro}')\">{rotulo}</a><div id='divInfraAreaTabela'>"
    )
    .expect("String");
    if inativos && n == 0 {
        // PEN2/PEN3/UFRJ: somente a resposta ao POST testemunha zero.
        if post {
            pagina.push_str(
                "<label class='infraLabelTabelaNenhumRegistro'>Nenhum registro encontrado.</label>",
            );
        }
    } else {
        let sufixo = if inativos { " Inativos" } else { "" };
        let plural = if n == 1 { "registro" } else { "registros" };
        write!(
            pagina,
            "<table summary='Tabela de Marcadores{sufixo}.'>\
             <caption>Lista de Marcadores{sufixo} ({n} {plural}):</caption>\
             <tr><th></th><th>ID</th><th>Nome</th><th>Ícone</th><th>Ações</th></tr>"
        )
        .expect("String");
        for m in selecionados {
            let estado = if m.ativo {
                "Desativar Marcador"
            } else {
                "Reativar Marcador"
            };
            write!(
                pagina,
                "<tr><td><input type='checkbox' value='{}'></td><td>{}</td>\
                 <td>{}</td><td><img title='{}'></td><td><img title='{estado}'></td></tr>",
                m.id,
                m.id,
                escapar(&m.nome),
                escapar(&m.rotulo)
            )
            .expect("String");
        }
        pagina.push_str("</table>");
    }
    pagina.push_str("</div></form></body></html>");
    pagina
}

pub(super) fn atender(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    e: Escopo<'_>,
    itens: &[Item],
) -> Result<Option<Resposta>, Estado> {
    let insuficiente = Estado::DadosInsuficientes;
    let invalida = Estado::RequisicaoInvalida;
    let Some(atual) = consultar(banco, e).map_err(|_| insuficiente)? else {
        return Ok(None);
    };
    if metodo == "GET" {
        return Ok(Some(Resposta::html(html(e.unidade, itens, &atual, false))));
    }
    if metodo != "POST" {
        return Err(Estado::MetodoNaoPermitido);
    }
    if parametro_unico(alvo, "infra_hash") != Some(INFRA_HASH) {
        return Err(invalida);
    }
    let campos = pares(corpo).ok_or(invalida)?;
    let destino = if atual == "S" { "N" } else { "S" };
    let quantidade = selecionar(itens, &atual).len().to_string();
    let esperados = ocultos(destino, &quantidade);
    if campos.len() != esperados.len()
        || esperados
            .iter()
            .any(|(nome, valor)| campo_unico(&campos, nome) != Some(*valor))
    {
        return Err(invalida);
    }
    let n = banco
        .execute(
            "UPDATE marcador_catalogo_vista SET filtro=?4
             WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND filtro=?5",
            params![e.origem, e.cenario, e.unidade, destino, atual],
        )
        .map_err(|_| insuficiente)?;
    if n != 1 {
        return Err(insuficiente);
    }
    Ok(Some(Resposta::html(html(e.unidade, itens, destino, true))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use iesei::cadastro_marcadores_sintetico::{ESQUEMA, ORIGEM};

    #[test]
    fn filtro_persiste_e_zero_do_post_nao_e_inventado_no_get() {
        let b = Connection::open_in_memory().unwrap();
        b.execute_batch(ESQUEMA).unwrap();
        b.execute_batch(
            "INSERT INTO marcador_cadastro_escopo VALUES ('https://sei.test/sei','T','A');
             INSERT INTO marcador_cadastro_escopo VALUES ('https://sei.test/sei','T','B');
             INSERT INTO marcador_catalogo_vista VALUES ('https://sei.test/sei','T','A','S');",
        )
        .unwrap();
        let e = Escopo {
            origem: ORIGEM,
            cenario: "T",
            unidade: "A",
        };
        let itens = [Item {
            id: 1,
            nome: "Ativo".into(),
            codigo: "0".into(),
            rotulo: "Cinza".into(),
            descricao: String::new(),
            ativo: true,
        }];
        let alvo = format!("/sei/controlador.php?acao=marcador_listar&infra_hash={INFRA_HASH}");
        let chamar = |metodo: &str, corpo: &str| atender(metodo, &alvo, corpo, &b, e, &itens);
        let inicial = chamar("GET", "").unwrap().unwrap().corpo;
        assert!(inicial.contains("value='S'") && inicial.contains("Ativo"));
        let corpo = |filtro, quantidade| {
            ocultos(filtro, quantidade)
                .iter()
                .map(|(k, v)| format!("{k}={v}"))
                .collect::<Vec<_>>()
                .join("&")
        };
        let troca = corpo("N", "1");
        assert_eq!(
            chamar("POST", &format!("{troca}&hdnMarcadoresFiltro=S")),
            Err(Estado::RequisicaoInvalida)
        );
        assert_eq!(consultar(&b, e).unwrap().as_deref(), Some("S"));
        let resposta = chamar("POST", &troca).unwrap().unwrap().corpo;
        assert!(resposta.contains("Nenhum registro encontrado."));
        let get = chamar("GET", "").unwrap().unwrap().corpo;
        assert!(get.contains("value='N'") && !get.contains("Nenhum registro encontrado."));
        assert_eq!(consultar(&b, e).unwrap().as_deref(), Some("N"));
        assert_eq!(consultar(&b, Escopo { unidade: "B", ..e }).unwrap(), None);
        chamar("POST", &corpo("S", "0")).unwrap().unwrap();
        assert_eq!(chamar("GET", "").unwrap().unwrap().corpo, inicial);
    }
}
