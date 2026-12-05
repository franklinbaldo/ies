use super::{Caso, ORIGEM};
use rusqlite::{Connection, types::Value as Sql};
use std::collections::BTreeMap;
#[derive(Debug, PartialEq)]
pub(super) struct Tabela {
    colunas: Vec<String>,
    linhas: Vec<Vec<Sql>>,
}
pub(super) type Foto = BTreeMap<String, Tabela>;
pub(super) fn foto(db: &Connection) -> Foto {
    let nomes = db
        .prepare("SELECT name FROM sqlite_schema WHERE type='table' ORDER BY name")
        .unwrap()
        .query_map([], |r| r.get::<_, String>(0))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    nomes
        .into_iter()
        .map(|nome| {
            let tabela = format!("\"{}\"", nome.replace('"', "\"\""));
            let consulta = format!("SELECT * FROM {tabela}");
            let stmt = db.prepare(&consulta).unwrap();
            let colunas = stmt.column_names().map(str::to_owned).collect::<Vec<_>>();
            let ordem = (1..=colunas.len())
                .map(|i| i.to_string())
                .collect::<Vec<_>>()
                .join(",");
            let mut stmt = db.prepare(&format!("{consulta} ORDER BY {ordem}")).unwrap();
            let linhas = stmt
                .query_map([], |r| {
                    (0..colunas.len())
                        .map(|i| r.get::<_, Sql>(i))
                        .collect::<rusqlite::Result<Vec<_>>>()
                })
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
            (nome, Tabela { colunas, linhas })
        })
        .collect()
}
fn s(v: &str) -> Sql {
    Sql::Text(v.to_owned())
}
pub(super) fn total(db: &Connection) -> i64 {
    db.query_row("SELECT total_changes()", [], |r| r.get(0))
        .unwrap()
}
fn mudar(
    f: &mut Foto,
    tabela: &str,
    filtros: &[(&str, Sql)],
    campo: &str,
    anterior: &Sql,
    novo: Sql,
) {
    let t = f.get_mut(tabela).unwrap();
    let index = |k: &str| t.colunas.iter().position(|c| c == k).unwrap();
    let pred = filtros
        .iter()
        .map(|(k, v)| (index(k), v))
        .collect::<Vec<_>>();
    let c = index(campo);
    let mut alvos = t
        .linhas
        .iter_mut()
        .filter(|r| pred.iter().all(|(i, v)| &r[*i] == *v));
    let r = alvos.next().expect("alvo semeado");
    assert_eq!(&r[c], anterior);
    r[c] = novo;
    assert!(alvos.next().is_none());
}
fn retirar_membro(foto_esperada: &mut Foto) {
    let tabela = foto_esperada.get_mut("sim_bloco_item").unwrap();
    let indice = |k: &str| {
        tabela
            .colunas
            .iter()
            .position(|cenario| cenario == k)
            .unwrap()
    };
    let (origem, cenario, tipo, numero, documento) = (
        indice("origem"),
        indice("cenario"),
        indice("tipo"),
        indice("numero"),
        indice("documento"),
    );
    let antes_len = tabela.linhas.len();
    tabela.linhas.retain(|r| {
        !(r[origem] == s(ORIGEM)
            && r[cenario] == s("destino")
            && r[tipo] == s("assinatura")
            && r[numero] == s("2195")
            && r[documento] == s("100002"))
    });
    assert_eq!(antes_len - tabela.linhas.len(), 1);
    let filtros = [
        ("origem", s(ORIGEM)),
        ("cenario", s("destino")),
        ("tipo", s("assinatura")),
        ("numero", s("2195")),
    ];
    mudar(
        foto_esperada,
        "sim_bloco_detalhe",
        &filtros,
        "total",
        &Sql::Integer(2),
        Sql::Integer(1),
    );
    mudar(
        foto_esperada,
        "sim_bloco_detalhe",
        &filtros,
        "fim",
        &Sql::Integer(2),
        Sql::Integer(1),
    );
}
pub(super) fn conferir_foto(mut antes: Foto, depois: &Foto, delta: i64, caso: Caso) {
    let mut d = i64::from(caso.efetiva());
    if caso.efetiva() {
        mudar(
            &mut antes,
            "sim_bloco_linha",
            &[
                ("origem", s(ORIGEM)),
                ("cenario", s("destino")),
                ("tipo", s("assinatura")),
                ("pagina", Sql::Integer(1)),
                ("numero", s("2195")),
            ],
            "estado",
            &s("Gerado"),
            s("Disponibilizado"),
        );
    }
    if caso == Caso::TrocaUnidade {
        mudar(
            &mut antes,
            "controle_resumido",
            &[("origem", s(ORIGEM)), ("cenario", s("destino"))],
            "unidade",
            &s("ORIGEM"),
            s("OUTRA"),
        );
        d += 1;
    }
    if caso == Caso::TrocaIdDestino {
        mudar(
            &mut antes,
            "sim_bloco_destino_sintetico",
            &[
                ("origem", s(ORIGEM)),
                ("cenario", s("destino")),
                ("tipo", s("assinatura")),
                ("numero", s("2195")),
                ("posicao", Sql::Integer(1)),
            ],
            "id",
            &s("007"),
            s("7"),
        );
        d += 1;
    }
    if caso == Caso::PerdeWhitespace {
        mudar(
            &mut antes,
            "sim_bloco_item",
            &[
                ("origem", s(ORIGEM)),
                ("cenario", s("destino")),
                ("tipo", s("assinatura")),
                ("numero", s("2195")),
                ("documento", s("100001")),
            ],
            "anotacoes",
            &s("Revisão  inicial"),
            s("Revisão inicial"),
        );
        d += 1;
    }
    if caso == Caso::PerdeMembro {
        retirar_membro(&mut antes);
        d += 2;
    }
    assert_eq!(delta, d, "{caso:?}: total_changes");
    assert_eq!(&antes, depois, "{caso:?}: foto SQL integral independente");
}
