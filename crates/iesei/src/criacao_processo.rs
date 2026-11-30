//! Tipos de processo oferecidos pelo cadastro simulado, com identidade no SQLite.
//! Observação real e hipóteses sintéticas devem permanecer identificadas pelo cenário.
use crate::instalacao::Instalacao;
use rusqlite::{Connection, OptionalExtension, params};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TipoDeProcesso {
    pub id: String,
    pub nome: String,
    pub id_assunto: String,
    pub assunto: String,
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub enum ErroCriacaoProcesso {
    Sqlite(#[from] rusqlite::Error),
    DadoInvalido,
}

fn validar(tipo: &TipoDeProcesso) -> bool {
    [&tipo.id, &tipo.id_assunto]
        .iter()
        .all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        && [&tipo.nome, &tipo.assunto]
            .iter()
            .all(|s| !s.trim().is_empty() && !s.chars().any(char::is_control))
}

/// Registra uma escolha de tipo que a instalação ofereceu, sem criar processo.
///
/// # Errors
/// Recusa dados inválidos e preserva falhas SQLite.
pub fn registrar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    tipo: &TipoDeProcesso,
) -> Result<(), ErroCriacaoProcesso> {
    if cenario.is_empty() || !validar(tipo) {
        return Err(ErroCriacaoProcesso::DadoInvalido);
    }
    banco.execute(
        "INSERT INTO tipo_processo_simulado
         (origem, cenario, id_tipo, nome, id_assunto, assunto)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(origem, cenario, id_tipo) DO UPDATE SET
         nome=excluded.nome, id_assunto=excluded.id_assunto,
         assunto=excluded.assunto",
        params![
            instalacao.url_base(),
            cenario,
            tipo.id,
            tipo.nome,
            tipo.id_assunto,
            tipo.assunto
        ],
    )?;
    Ok(())
}

/// Nenhuma linha significa cenário de escolha não observado, não lista vazia.
///
/// # Errors
/// Propaga falhas de leitura do SQLite.
pub fn listar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> rusqlite::Result<Option<Vec<TipoDeProcesso>>> {
    let mut consulta = banco.prepare(
        "SELECT id_tipo, nome, id_assunto, assunto
         FROM tipo_processo_simulado WHERE origem=?1 AND cenario=?2
         ORDER BY id_tipo",
    )?;
    let tipos = consulta
        .query_map(params![instalacao.url_base(), cenario], |r| {
            Ok(TipoDeProcesso {
                id: r.get(0)?,
                nome: r.get(1)?,
                id_assunto: r.get(2)?,
                assunto: r.get(3)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok((!tipos.is_empty()).then_some(tipos))
}

/// Identificador de tipo informado na URL não autoriza inventar uma escolha.
///
/// # Errors
/// Preserva erro SQLite.
pub fn consultar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id: &str,
) -> rusqlite::Result<Option<TipoDeProcesso>> {
    banco
        .query_row(
            "SELECT id_tipo, nome, id_assunto, assunto FROM tipo_processo_simulado
         WHERE origem=?1 AND cenario=?2 AND id_tipo=?3",
            params![instalacao.url_base(), cenario, id],
            |r| {
                Ok(TipoDeProcesso {
                    id: r.get(0)?,
                    nome: r.get(1)?,
                    id_assunto: r.get(2)?,
                    assunto: r.get(3)?,
                })
            },
        )
        .optional()
}

/// Associação cadastral, independente da sugestão do tipo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssuntoDoProcesso {
    pub id: String,
    pub rotulo: String,
}

/// Registro causal de uma criacao sintética. O ID/NUP nascem de UMA transacao.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Criado {
    pub id_procedimento: String,
    pub nup: String,
    pub id_tipo: String,
    pub tipo: String,
    pub assuntos: Vec<AssuntoDoProcesso>,
    pub especificacao: String,
}

/// Cria uma unica identidade na unidade ativa, com propriedades e abertura
/// compartilhadas com a arvore e o Controle. Esta hipotese aceita apenas
/// acesso publico, sem interessados: outras variantes seguem fechadas.
///
/// # Errors
/// Rejeita tipo ou entrada nao observada e propaga erros SQLite.
pub fn criar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id_tipo: &str,
    especificacao: &str,
    unidade: &str,
) -> Result<Criado, ErroCriacaoProcesso> {
    if cenario.is_empty()
        || unidade.trim().is_empty()
        || especificacao.trim().is_empty()
        || especificacao.chars().any(char::is_control)
        || especificacao.encode_utf16().count() > 250
    {
        return Err(ErroCriacaoProcesso::DadoInvalido);
    }
    let tx = banco.unchecked_transaction()?;
    let tipo =
        consultar(&tx, instalacao, cenario, id_tipo)?.ok_or(ErroCriacaoProcesso::DadoInvalido)?;
    let origem = instalacao.url_base();
    tx.execute(
        "INSERT INTO processo_criado
         (origem, cenario, id_tipo, especificacao, nivel)
         VALUES (?1, ?2, ?3, ?4, 0)",
        params![origem, cenario, id_tipo, especificacao],
    )?;
    let sequencia = tx.last_insert_rowid();
    let assunto = AssuntoDoProcesso {
        id: tipo.id_assunto,
        rotulo: tipo.assunto,
    };
    tx.execute(
        "INSERT INTO processo_criado_assunto
         (id_processo, posicao, id_assunto, assunto)
         VALUES (?1, 0, ?2, ?3)",
        params![sequencia, assunto.id, assunto.rotulo],
    )?;
    let id_procedimento = format!("9{sequencia}");
    let nup = format!("00000.{sequencia:06}/2026-01");
    tx.execute(
        "UPDATE processo_criado SET id_procedimento=?1 WHERE id=?2",
        params![id_procedimento, sequencia],
    )?;
    tx.execute(
        "INSERT INTO sim_processo
         (origem, cenario, id_procedimento, nup, unidade)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![origem, cenario, id_procedimento, nup, unidade],
    )?;
    tx.execute(
        "INSERT INTO processo_simulado
         (origem, cenario, id_procedimento, anotacao_origem)
         VALUES (?1, ?2, ?3, NULL)",
        params![origem, cenario, id_procedimento],
    )?;
    tx.execute(
        "INSERT INTO processo_abertura
         (origem, cenario, id_procedimento, posicao, unidade)
         VALUES (?1, ?2, ?3, 0, ?4)",
        params![origem, cenario, id_procedimento, unidade],
    )?;
    tx.commit()?;
    Ok(Criado {
        id_procedimento,
        nup,
        id_tipo: tipo.id,
        tipo: tipo.nome,
        assuntos: vec![assunto],
        especificacao: especificacao.to_owned(),
    })
}

/// Relê a identidade e propriedades do processo criado a partir do SQLite.
/// Nenhuma correspondencia retorna None: ausencia nao cria documento ficticio.
///
/// # Errors
/// Preserva falhas de leitura SQLite.
pub fn ler_criado(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id: &str,
) -> rusqlite::Result<Option<Criado>> {
    let mut consulta = banco.prepare(
        "SELECT c.id_procedimento, p.nup, t.id_tipo, t.nome,
                c.especificacao, a.id_assunto, a.assunto
         FROM processo_criado c
         JOIN sim_processo p ON p.origem=c.origem AND p.cenario=c.cenario
           AND p.id_procedimento=c.id_procedimento
         JOIN tipo_processo_simulado t ON t.origem=c.origem AND t.cenario=c.cenario
           AND t.id_tipo=c.id_tipo
         LEFT JOIN processo_criado_assunto a ON a.id_processo=c.id
         WHERE c.origem=?1 AND c.cenario=?2 AND c.id_procedimento=?3
         ORDER BY a.posicao",
    )?;
    let mut linhas = consulta.query(params![instalacao.url_base(), cenario, id])?;
    let Some(mut linha) = linhas.next()? else {
        return Ok(None);
    };
    let mut criado = Criado {
        id_procedimento: linha.get(0)?,
        nup: linha.get(1)?,
        id_tipo: linha.get(2)?,
        tipo: linha.get(3)?,
        especificacao: linha.get(4)?,
        assuntos: Vec::new(),
    };
    loop {
        if let Some(id) = linha.get::<_, Option<String>>(5)? {
            criado.assuntos.push(AssuntoDoProcesso {
                id,
                rotulo: linha.get(6)?,
            });
        }
        let Some(proxima) = linhas.next()? else {
            break;
        };
        linha = proxima;
    }
    Ok(Some(criado))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::banco_cassettes::iniciar;

    #[test]
    fn mudar_sugestao_do_tipo_nao_reescreve_assuntos_dos_processos_criados() {
        let banco = Connection::open_in_memory().unwrap();
        iniciar(&banco).unwrap();
        let origem = Instalacao::interpretar("https://simulado.invalid/sei").unwrap();
        let mut tipo = TipoDeProcesso {
            id: "12".to_owned(),
            nome: "Ensaio".to_owned(),
            id_assunto: "021".to_owned(),
            assunto: "Assunto anterior".to_owned(),
        };
        registrar(&banco, &origem, "cenario", &tipo).unwrap();
        let a = criar(&banco, &origem, "cenario", "12", "Processo A", "U1").unwrap();
        let b = criar(&banco, &origem, "cenario", "12", "Processo B", "U1").unwrap();

        tipo.id_assunto = "022".to_owned();
        tipo.assunto = "Assunto novo".to_owned();
        registrar(&banco, &origem, "cenario", &tipo).unwrap();
        let sugestao: (String, String) = banco
            .query_row(
                "SELECT id_assunto, assunto FROM tipo_processo_simulado
                 WHERE origem=?1 AND cenario=?2 AND id_tipo=?3",
                params![origem.url_base(), "cenario", "12"],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(sugestao, ("022".to_owned(), "Assunto novo".to_owned()));

        let c = criar(&banco, &origem, "cenario", "12", "Processo C", "U1").unwrap();
        assert_eq!(c.id_tipo, tipo.id);
        assert_eq!(c.tipo, tipo.nome);
        assert_eq!(
            c.assuntos,
            [AssuntoDoProcesso {
                id: "022".to_owned(),
                rotulo: "Assunto novo".to_owned(),
            }]
        );
        let reler = |p: &Criado| {
            ler_criado(&banco, &origem, "cenario", &p.id_procedimento)
                .unwrap()
                .unwrap()
        };
        assert_eq!(reler(&c), c);
        let mut consulta = banco
            .prepare(
                "SELECT id_procedimento, especificacao FROM processo_criado
                 WHERE origem=?1 AND cenario=?2 ORDER BY id",
            )
            .unwrap();
        let linhas: Vec<(String, String)> = consulta
            .query_map(params![origem.url_base(), "cenario"], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(
            linhas,
            [&a, &b, &c].map(|p| (p.id_procedimento.clone(), p.especificacao.clone()))
        );

        let mut associacoes = banco
            .prepare(
                "SELECT c.id_procedimento, a.id_assunto, a.assunto
                 FROM processo_criado_assunto a
                 JOIN processo_criado c ON c.id=a.id_processo
                 ORDER BY c.id, a.posicao",
            )
            .unwrap();
        let persistidas: Vec<(String, String, String)> = associacoes
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(
            persistidas,
            [
                (
                    a.id_procedimento.clone(),
                    "021".to_owned(),
                    "Assunto anterior".to_owned(),
                ),
                (
                    b.id_procedimento.clone(),
                    "021".to_owned(),
                    "Assunto anterior".to_owned(),
                ),
                (
                    c.id_procedimento.clone(),
                    "022".to_owned(),
                    "Assunto novo".to_owned(),
                ),
            ]
        );
        assert_eq!([reler(&a), reler(&b)], [a, b]);
    }

    #[test]
    fn falha_na_abertura_reverte_cadastro_e_assuntos_na_mesma_transacao() {
        let banco = Connection::open_in_memory().unwrap();
        iniciar(&banco).unwrap();
        let origem = Instalacao::interpretar("https://simulado.invalid/sei").unwrap();
        let tipo = TipoDeProcesso {
            id: "12".to_owned(),
            nome: "Ensaio".to_owned(),
            id_assunto: "021".to_owned(),
            assunto: "Assunto".to_owned(),
        };
        registrar(&banco, &origem, "cenario", &tipo).unwrap();
        let anterior = criar(&banco, &origem, "cenario", "12", "Anterior", "U1").unwrap();
        let contar = || {
            [
                "SELECT COUNT(*) FROM processo_criado",
                "SELECT COUNT(*) FROM processo_criado_assunto",
                "SELECT COUNT(*) FROM sim_processo",
                "SELECT COUNT(*) FROM processo_simulado",
                "SELECT COUNT(*) FROM processo_abertura",
            ]
            .map(|sql| banco.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap())
        };
        assert_eq!(contar(), [1; 5]);
        // A abertura é a última escrita de criar(), depois das associações.
        banco
            .execute_batch(
                "CREATE TEMP TRIGGER falha_abertura BEFORE INSERT ON processo_abertura
                 BEGIN SELECT RAISE(ABORT, 'falha sintetica'); END;",
            )
            .unwrap();
        assert!(matches!(
            criar(&banco, &origem, "cenario", "12", "Recusado", "U1"),
            Err(ErroCriacaoProcesso::Sqlite(_))
        ));
        assert_eq!(contar(), [1; 5]);
        assert_eq!(
            ler_criado(&banco, &origem, "cenario", &anterior.id_procedimento).unwrap(),
            Some(anterior)
        );
        banco.execute_batch("DROP TRIGGER falha_abertura").unwrap();
        let posterior = criar(&banco, &origem, "cenario", "12", "Posterior", "U1").unwrap();
        assert_eq!(contar(), [2; 5]);
        assert_eq!(
            ler_criado(&banco, &origem, "cenario", &posterior.id_procedimento).unwrap(),
            Some(posterior)
        );
    }

    #[test]
    fn registrar_processo_e_propriedades_num_unico_sqlite() {
        let banco = Connection::open_in_memory().unwrap();
        iniciar(&banco).unwrap();
        let origem = Instalacao::interpretar("https://simulado.invalid/sei").unwrap();
        let tipo = TipoDeProcesso {
            id: "12".to_owned(),
            nome: "Ensaio".to_owned(),
            id_assunto: "21".to_owned(),
            assunto: "Assunto de Ensaio".to_owned(),
        };
        registrar(&banco, &origem, "cenario", &tipo).unwrap();
        assert!(
            ler_criado(&banco, &origem, "cenario", "91")
                .unwrap()
                .is_none()
        );
        let novo = criar(&banco, &origem, "cenario", "12", "Nova origem", "U1").unwrap();
        assert_eq!(novo.id_tipo, tipo.id);
        assert_eq!(novo.tipo, tipo.nome);
        assert_eq!(
            novo.assuntos,
            [AssuntoDoProcesso {
                id: tipo.id_assunto,
                rotulo: tipo.assunto,
            }]
        );
        assert_eq!(
            ler_criado(&banco, &origem, "cenario", &novo.id_procedimento).unwrap(),
            Some(novo.clone())
        );
        let processo = crate::processos::ler(&banco, &origem, "cenario", &novo.id_procedimento)
            .unwrap()
            .unwrap();
        assert_eq!(processo.numero, novo.nup);
        assert_eq!(processo.aberto_em, ["U1"]);
        assert!(matches!(
            criar(&banco, &origem, "cenario", "999", "Invalido", "U1"),
            Err(ErroCriacaoProcesso::DadoInvalido)
        ));
        assert_eq!(
            banco
                .query_row("SELECT COUNT(*) FROM sim_processo", [], |r| r
                    .get::<_, i64>(0))
                .unwrap(),
            1
        );
    }
}
