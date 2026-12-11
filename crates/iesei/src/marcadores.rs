//! Marcadores observados na unidade, como dados tipados do SQLite efêmero.
//! Hipótese para BDD-255-03. Não representa uma submissão Web nem seu aceite.
use crate::instalacao::Instalacao;
use rusqlite::{Connection, OptionalExtension, params};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Marcador {
    pub id: String,
    pub nome: String,
    pub cor: String,
    pub texto: Option<String>,
    pub usuario: Option<String>,
    pub data_hora: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observacao {
    pub total_declarado: usize,
    pub itens: Vec<Marcador>,
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub enum ErroMarcadores {
    Sqlite(#[from] rusqlite::Error),
    DadoInvalido,
    ProcessoNaoObservado,
}

fn valido(observacao: &Observacao) -> bool {
    if observacao.total_declarado != observacao.itens.len() {
        return false;
    }
    for (i, marcador) in observacao.itens.iter().enumerate() {
        if marcador.id.is_empty()
            || !marcador.id.bytes().all(|b| b.is_ascii_digit())
            || marcador.nome.is_empty()
            || marcador.cor.is_empty()
            || !marcador
                .cor
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b == b'_')
            || marcador.data_hora.is_empty()
            || observacao
                .itens
                .iter()
                .take(i)
                .any(|outro| outro.id == marcador.id)
        {
            return false;
        }
    }
    true
}

/// Registra apenas uma observação já conhecida da unidade, de modo atômico.
/// A observação vazia é explícita, não inferida da falta de dados.
///
/// # Errors
/// Rejeita entrada inválida ou processo não aberto e preserva SQLite.
pub fn registrar(
    banco: &mut Connection,
    origem: &Instalacao,
    cenario: &str,
    id: &str,
    unidade: &str,
    observacao: &Observacao,
) -> Result<(), ErroMarcadores> {
    if cenario.is_empty()
        || id.is_empty()
        || !id.bytes().all(|b| b.is_ascii_digit())
        || unidade.is_empty()
        || !valido(observacao)
    {
        return Err(ErroMarcadores::DadoInvalido);
    }
    let tx = banco.transaction()?;
    let aberto: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM processo_abertura
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4)",
        params![origem.url_base(), cenario, id, unidade],
        |linha| linha.get(0),
    )?;
    if !aberto {
        return Err(ErroMarcadores::ProcessoNaoObservado);
    }
    let total =
        i64::try_from(observacao.total_declarado).map_err(|_| ErroMarcadores::DadoInvalido)?;
    tx.execute(
        "INSERT INTO processo_marcadores_observados
         (origem, cenario, id_procedimento, unidade, total_declarado)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT (origem, cenario, id_procedimento, unidade)
         DO UPDATE SET total_declarado=excluded.total_declarado",
        params![origem.url_base(), cenario, id, unidade, total],
    )?;
    tx.execute(
        "DELETE FROM processo_marcador_linha
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4",
        params![origem.url_base(), cenario, id, unidade],
    )?;
    for (posicao, marcador) in observacao.itens.iter().enumerate() {
        let posicao = i64::try_from(posicao).map_err(|_| ErroMarcadores::DadoInvalido)?;
        tx.execute(
            "INSERT INTO processo_marcador_linha
             (origem, cenario, id_procedimento, unidade, posicao,
              id_marcador, nome, cor, texto, usuario, data_hora)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                origem.url_base(),
                cenario,
                id,
                unidade,
                posicao,
                marcador.id,
                marcador.nome,
                marcador.cor,
                marcador.texto,
                marcador.usuario,
                marcador.data_hora
            ],
        )?;
    }
    tx.commit()?;
    Ok(())
}

/// Busca a observação sem confundir sua ausência com uma lista vazia.
/// A ordem das linhas da tela é preservada por posicao.
///
/// # Errors
/// Preserva SQLite e recusa quantidade inválida.
pub fn ler(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id: &str,
    unidade: &str,
) -> Result<Option<Observacao>, ErroMarcadores> {
    let total: Option<i64> = banco
        .query_row(
            "SELECT total_declarado FROM processo_marcadores_observados
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4",
            params![origem.url_base(), cenario, id, unidade],
            |linha| linha.get(0),
        )
        .optional()?;
    let Some(total) = total else { return Ok(None) };
    let total_declarado = usize::try_from(total).map_err(|_| ErroMarcadores::DadoInvalido)?;
    let mut consulta = banco.prepare(
        "SELECT id_marcador, nome, cor, texto, usuario, data_hora
         FROM processo_marcador_linha
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4
         ORDER BY posicao",
    )?;
    let itens = consulta
        .query_map(params![origem.url_base(), cenario, id, unidade], |r| {
            Ok(Marcador {
                id: r.get(0)?,
                nome: r.get(1)?,
                cor: r.get(2)?,
                texto: r.get(3)?,
                usuario: r.get(4)?,
                data_hora: r.get(5)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let observacao = Observacao {
        total_declarado,
        itens,
    };
    if !valido(&observacao) {
        return Err(ErroMarcadores::DadoInvalido);
    }
    Ok(Some(observacao))
}

/// Retira uma associação observada, atomicamente, sem alterar o catálogo da unidade.
/// Exclusivo do simulador: nenhum acesso à instalação SEI.
///
/// # Errors
/// Rejeita identidade ausente, processo não observado ou falha SQLite.
pub fn retirar(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id: &str,
    unidade: &str,
    id_marcador: &str,
) -> Result<(), ErroMarcadores> {
    if id_marcador.is_empty() || !id_marcador.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ErroMarcadores::DadoInvalido);
    }
    let tx = banco.unchecked_transaction()?;
    let lidos =
        ler(&tx, origem, cenario, id, unidade)?.ok_or(ErroMarcadores::ProcessoNaoObservado)?;
    if !lidos.itens.iter().any(|m| m.id == id_marcador) {
        return Err(ErroMarcadores::DadoInvalido);
    }
    let alteradas = tx.execute(
        "DELETE FROM processo_marcador_linha
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4
         AND id_marcador=?5",
        params![origem.url_base(), cenario, id, unidade, id_marcador],
    )?;
    if alteradas != 1 {
        return Err(ErroMarcadores::DadoInvalido);
    }
    let total_esperado =
        i64::try_from(lidos.total_declarado).map_err(|_| ErroMarcadores::DadoInvalido)?;
    let alteradas = tx.execute(
        "UPDATE processo_marcadores_observados SET total_declarado=total_declarado-1
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4
         AND total_declarado=?5",
        params![origem.url_base(), cenario, id, unidade, total_esperado],
    )?;
    if alteradas != 1 {
        return Err(ErroMarcadores::DadoInvalido);
    }
    tx.commit()?;
    Ok(())
}

/// Aplica marcador oferecido no catálogo observado da unidade ao processo
/// com observação completa, exclusivamente no banco efêmero do anti-IES.
/// O carimbo de hora é sintético e não constitui dado observado do SEI.
///
/// # Errors
/// Recusa catálogo ausente, id não oferecido, associação duplicada ou falha SQL.
pub fn atribuir(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id: &str,
    unidade: &str,
    id_marcador: &str,
    texto: &str,
) -> Result<(), ErroMarcadores> {
    if id_marcador.is_empty()
        || !id_marcador.bytes().all(|b| b.is_ascii_digit())
        || texto.chars().count() > 250
    {
        return Err(ErroMarcadores::DadoInvalido);
    }
    let tx = rusqlite::Transaction::new_unchecked(banco, rusqlite::TransactionBehavior::Immediate)?;
    let observacao =
        ler(&tx, origem, cenario, id, unidade)?.ok_or(ErroMarcadores::ProcessoNaoObservado)?;
    if observacao.itens.iter().any(|m| m.id == id_marcador) {
        return Err(ErroMarcadores::DadoInvalido);
    }
    // O catálogo independente, não as associações do processo, oferece o id.
    // Reutilizar seu leitor também exige que toda a fotografia esteja íntegra.
    let opcoes = crate::catalogo_marcadores::ler(&tx, origem, cenario, unidade)
        .map_err(|erro| match erro {
            crate::catalogo_marcadores::ErroCatalogoMarcadores::Sqlite(erro) => {
                ErroMarcadores::Sqlite(erro)
            }
            crate::catalogo_marcadores::ErroCatalogoMarcadores::DadoInvalido => {
                ErroMarcadores::DadoInvalido
            }
        })?
        .ok_or(ErroMarcadores::DadoInvalido)?;
    let opcao = opcoes
        .into_iter()
        .find(|opcao| opcao.id == id_marcador)
        .ok_or(ErroMarcadores::DadoInvalido)?;
    let (nome, cor) = (opcao.nome, opcao.cor);
    let posicao: i64 = tx.query_row(
        "SELECT COALESCE(MAX(posicao), -1) + 1
         FROM processo_marcador_linha
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4",
        params![origem.url_base(), cenario, id, unidade],
        |r| r.get(0),
    )?;
    let atual =
        i64::try_from(observacao.total_declarado).map_err(|_| ErroMarcadores::DadoInvalido)?;
    tx.execute(
        "INSERT INTO processo_marcador_linha
         (origem, cenario, id_procedimento, unidade, posicao,
          id_marcador, nome, cor, texto, usuario, data_hora)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, NULL, ?10)",
        params![
            origem.url_base(),
            cenario,
            id,
            unidade,
            posicao,
            id_marcador,
            nome,
            cor,
            texto,
            "01/01/2026 00:00"
        ],
    )?;
    let alteradas = tx.execute(
        "UPDATE processo_marcadores_observados
         SET total_declarado=total_declarado+1
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4
           AND total_declarado=?5",
        params![origem.url_base(), cenario, id, unidade, atual],
    )?;
    if alteradas != 1 {
        return Err(ErroMarcadores::DadoInvalido);
    }
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogo_marcadores::{self, Opcao};
    use crate::processos::{self, ProcessoSimulado};

    fn banco() -> (Connection, Instalacao) {
        let mut banco = Connection::open_in_memory().unwrap();
        crate::banco_cassettes::iniciar(&banco).unwrap();
        let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
        processos::guardar(
            &mut banco,
            &origem,
            "marcadores",
            &ProcessoSimulado {
                id: "10".into(),
                numero: "00001.000001/2026-01".into(),
                unidade_origem: "TESTE".into(),
                aberto_em: vec!["TESTE".into()],
                anotacao_origem: None,
                destinos: vec![],
            },
        )
        .unwrap();
        registrar(
            &mut banco,
            &origem,
            "marcadores",
            "10",
            "TESTE",
            &Observacao {
                total_declarado: 0,
                itens: vec![],
            },
        )
        .unwrap();
        catalogo_marcadores::registrar(
            &banco,
            &origem,
            "marcadores",
            "TESTE",
            &[
                Opcao {
                    id: "7".into(),
                    nome: "Prioritário".into(),
                    cor: "vermelho".into(),
                },
                Opcao {
                    id: "8".into(),
                    nome: "Acompanhar".into(),
                    cor: "azul".into(),
                },
            ],
        )
        .unwrap();
        (banco, origem)
    }

    fn associacoes(banco: &Connection, origem: &Instalacao) -> Observacao {
        ler(banco, origem, "marcadores", "10", "TESTE")
            .unwrap()
            .unwrap()
    }

    #[test]
    fn atribuir_exige_catalogo_integro_e_opcao_oferecida() {
        let (banco, origem) = banco();
        let antes = associacoes(&banco, &origem);

        assert!(matches!(
            atribuir(&banco, &origem, "marcadores", "10", "TESTE", "99", "texto"),
            Err(ErroMarcadores::DadoInvalido)
        ));
        assert_eq!(associacoes(&banco, &origem), antes);

        atribuir(&banco, &origem, "marcadores", "10", "TESTE", "7", "texto").unwrap();
        let completa = associacoes(&banco, &origem);
        assert_eq!(completa.total_declarado, 1);
        assert_eq!(completa.itens[0].id, "7");
        assert_eq!(completa.itens[0].nome, "Prioritário");

        banco
            .execute(
                "UPDATE unidade_catalogo_marcadores SET total_declarado=3
                 WHERE origem=?1 AND cenario='marcadores' AND unidade='TESTE'",
                [origem.url_base()],
            )
            .unwrap();
        assert!(matches!(
            catalogo_marcadores::ler(&banco, &origem, "marcadores", "TESTE"),
            Err(catalogo_marcadores::ErroCatalogoMarcadores::DadoInvalido)
        ));
        assert!(matches!(
            atribuir(&banco, &origem, "marcadores", "10", "TESTE", "8", "novo"),
            Err(ErroMarcadores::DadoInvalido)
        ));
        assert_eq!(associacoes(&banco, &origem), completa);
    }
}
