//! WIP privado para `crates/iesei/src/bloco_destino_sintetico.rs`.
//! #876: mutador da bancada (não é GREEN do cliente IES).
//! Depende do DDL fixture-cadastro-sintetico.sql; não instalado em produto.
use crate::{bloco_detalhe, blocos, instalacao::Instalacao};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};

const ORIGEM: &str = "https://sei.test/sei";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Destino {
    pub id: String,
    pub nome: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cadastro {
    pub descricao: String,
    pub grupo: String,
    pub destinos: Vec<Destino>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Confirmacao {
    Acrescentado,
    CadastroIndisponivel,
    EstadoNaoGerado,
    FormularioObsoleto,
    DestinoInvalido,
}

fn origem_sintetica(banco: &Connection, instalacao: &Instalacao) -> rusqlite::Result<bool> {
    let fk: i64 = banco.query_row("PRAGMA foreign_keys", [], |r| r.get(0))?;
    Ok(fk == 1 && instalacao.url_base() == ORIGEM)
}

/// Leitura compartilhada por GET e POST. A view é só estrutural; os
/// leitores de produto existentes recusam a forma semântica inválida.
/// Chamar em uma transação para obter uma fotografia consistente.
///
/// # Errors
/// Propaga erros do SQLite na leitura, nas consultas e na conversão dos campos.
pub fn ler(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    numero: &str,
) -> rusqlite::Result<Option<Cadastro>> {
    if !origem_sintetica(banco, instalacao)? || cenario.is_empty() {
        return Ok(None);
    }
    let tipo = blocos::Tipo::Assinatura;
    if blocos::ler(banco, instalacao, cenario, tipo)?.is_none()
        || bloco_detalhe::ler(banco, instalacao, cenario, tipo, numero)?.is_none()
    {
        return Ok(None);
    }
    let meta: Option<(String, String)> = banco
        .query_row(
            "SELECT descricao,grupo FROM sim_bloco_cadastro_completo_sintetico
             WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND numero=?4",
            params![instalacao.url_base(), cenario, tipo.nome(), numero],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    let Some((descricao, grupo)) = meta else {
        return Ok(None);
    };
    let mut stmt = banco.prepare(
        "SELECT id,nome FROM sim_bloco_destino_sintetico
         WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND numero=?4 ORDER BY posicao",
    )?;
    let destinos = stmt
        .query_map(
            params![instalacao.url_base(), cenario, tipo.nome(), numero],
            |r| {
                Ok(Destino {
                    id: r.get(0)?,
                    nome: r.get(1)?,
                })
            },
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(Some(Cadastro {
        descricao,
        grupo,
        destinos,
    }))
}

fn normalizar_textarea(texto: &str) -> String {
    texto.replace("\r\n", "\n").replace('\r', "\n")
}

fn par_valido(d: &Destino) -> bool {
    [&d.id, &d.nome]
        .into_iter()
        .all(|s| !s.is_empty() && !s.contains(['¥', '±']))
}

/// O corpo já foi decodificado pela rota, com campos únicos, identidade
/// da action validada e candidato vindo do autocomplete sintético.
/// Não substituir lista inteira, nem alterar descrição/grupo/membros.
/// A recusa de prefixo obsoleto é distinta de erro SQLite.
///
/// # Errors
/// Propaga erros do SQLite ao iniciar a transação, ler, inserir ou confirmar
/// a alteração, inclusive se a próxima posição não puder ser representada.
pub fn confirmar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    numero: &str,
    enviado: &Cadastro,
    candidato: &Destino,
) -> rusqlite::Result<Confirmacao> {
    if !origem_sintetica(banco, instalacao)? {
        return Ok(Confirmacao::CadastroIndisponivel);
    }
    let tx = Transaction::new_unchecked(banco, TransactionBehavior::Immediate)?;
    let Some(atual) = ler(&tx, instalacao, cenario, numero)? else {
        return Ok(Confirmacao::CadastroIndisponivel);
    };
    // A leitura continua disponível nos outros estados; somente a escrita
    // exige a identidade lexical em Gerado, na mesma transação Immediate.
    let gerado: bool = tx.query_row(
        "SELECT count(*)=1 AND count(CASE WHEN estado='Gerado' THEN 1 END)=1
         FROM sim_bloco_linha WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND numero=?4",
        params![
            instalacao.url_base(),
            cenario,
            blocos::Tipo::Assinatura.nome(),
            numero
        ],
        |r| r.get(0),
    )?;
    if !gerado {
        return Ok(Confirmacao::EstadoNaoGerado);
    }
    if atual.grupo != enviado.grupo
        || normalizar_textarea(&atual.descricao) != normalizar_textarea(&enviado.descricao)
    {
        return Ok(Confirmacao::FormularioObsoleto);
    }
    let Some(resto) = enviado.destinos.strip_prefix(atual.destinos.as_slice()) else {
        return Ok(Confirmacao::FormularioObsoleto);
    };
    let [novo] = resto else {
        return Ok(Confirmacao::FormularioObsoleto);
    };
    if novo != candidato || !par_valido(novo) || atual.destinos.iter().any(|d| d.id == novo.id) {
        return Ok(Confirmacao::DestinoInvalido);
    }
    inserir(&tx, instalacao, cenario, numero, novo)?;
    tx.commit()?;
    Ok(Confirmacao::Acrescentado)
}

fn inserir(
    tx: &Transaction<'_>,
    instalacao: &Instalacao,
    cenario: &str,
    numero: &str,
    novo: &Destino,
) -> rusqlite::Result<()> {
    let tipo = blocos::Tipo::Assinatura.nome();
    let maior: Option<i64> = tx.query_row(
        "SELECT MAX(posicao) FROM sim_bloco_destino_sintetico
         WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND numero=?4",
        params![instalacao.url_base(), cenario, tipo, numero],
        |r| r.get(0),
    )?;
    let posicao = match maior {
        None => 0,
        Some(p) => p.checked_add(1).ok_or(rusqlite::Error::InvalidQuery)?,
    };
    tx.execute(
        "INSERT INTO sim_bloco_destino_sintetico(origem,cenario,tipo,numero,posicao,id,nome)
         VALUES(?1,?2,?3,?4,?5,?6,?7)",
        params![
            instalacao.url_base(),
            cenario,
            tipo,
            numero,
            posicao,
            novo.id,
            novo.nome
        ],
    )?;
    Ok(())
}

/// Leitura de cadastro para assinatura, interno ou reunião no cenário sintético.
///
/// # Errors
/// Propaga erros do SQLite.
pub fn ler_tipado(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    tipo: blocos::Tipo,
    numero: &str,
) -> rusqlite::Result<Option<Cadastro>> {
    if tipo == blocos::Tipo::Assinatura {
        return ler(banco, instalacao, cenario, numero);
    }
    if !origem_sintetica(banco, instalacao)? || cenario.is_empty() {
        return Ok(None);
    }
    let Some(pagina) = blocos::ler(banco, instalacao, cenario, tipo)? else {
        return Ok(None);
    };
    if bloco_detalhe::ler(banco, instalacao, cenario, tipo, numero)?.is_none() {
        return Ok(None);
    }
    let Some(linha) = pagina.linhas.into_iter().find(|l| l.numero == numero) else {
        return Ok(None);
    };
    let grupo: Option<String> = banco
        .query_row(
            "SELECT grupo FROM sim_bloco_cadastro_tipado
             WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND numero=?4",
            params![instalacao.url_base(), cenario, tipo.nome(), numero],
            |r| r.get(0),
        )
        .optional()?;
    let Some(grupo) = grupo else {
        return Ok(None);
    };
    let destinos = if tipo == blocos::Tipo::Reuniao {
        let mut stmt = banco.prepare(
            "SELECT id,nome FROM sim_bloco_destino_tipado
             WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND numero=?4 ORDER BY posicao",
        )?;
        stmt.query_map(
            params![instalacao.url_base(), cenario, tipo.nome(), numero],
            |r| {
                Ok(Destino {
                    id: r.get(0)?,
                    nome: r.get(1)?,
                })
            },
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?
    } else {
        Vec::new()
    };
    Ok(Some(Cadastro {
        descricao: linha.descricao,
        grupo,
        destinos,
    }))
}

/// Aplica alteração cadastral tipada (descrição e/ou destinos) em transação Immediate.
///
/// # Errors
/// Propaga erros do SQLite.
pub fn alterar_tipado(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    tipo: blocos::Tipo,
    numero: &str,
    enviado: &Cadastro,
    catalogo: &[Destino],
) -> rusqlite::Result<Confirmacao> {
    if !origem_sintetica(banco, instalacao)? {
        return Ok(Confirmacao::CadastroIndisponivel);
    }
    let tx = Transaction::new_unchecked(banco, TransactionBehavior::Immediate)?;
    let Some(atual) = ler_tipado(&tx, instalacao, cenario, tipo, numero)? else {
        return Ok(Confirmacao::CadastroIndisponivel);
    };
    let gerado: bool = tx.query_row(
        "SELECT count(*)=1 AND count(CASE WHEN estado='Gerado' THEN 1 END)=1
         FROM sim_bloco_linha WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND numero=?4",
        params![instalacao.url_base(), cenario, tipo.nome(), numero],
        |r| r.get(0),
    )?;
    if !gerado {
        return Ok(Confirmacao::EstadoNaoGerado);
    }
    if enviado.grupo.trim().is_empty() || enviado.descricao.trim().is_empty() {
        return Ok(Confirmacao::FormularioObsoleto);
    }
    if atual.grupo != enviado.grupo && enviado.grupo != "null" {
        let valido = match crate::banco_cassettes::ler(&tx, instalacao, cenario) {
            Ok(Some(controle)) => crate::grupos_bloco::listar(
                &tx,
                crate::grupos_bloco::Escopo {
                    instalacao,
                    cenario,
                    unidade: controle.unidade.as_str(),
                },
            )?
            .is_some_and(|lista| lista.iter().any(|g| g.id == enviado.grupo)),
            _ => false,
        };
        if !valido {
            return Ok(Confirmacao::FormularioObsoleto);
        }
    }
    if tipo == blocos::Tipo::Interno && !enviado.destinos.is_empty() {
        return Ok(Confirmacao::DestinoInvalido);
    }
    let mut vistos = std::collections::HashSet::new();
    let mut destinos_norm = Vec::with_capacity(enviado.destinos.len());
    for d in &enviado.destinos {
        if !par_valido(d) || !vistos.insert(d.id.as_str()) {
            return Ok(Confirmacao::DestinoInvalido);
        }
        if let Some(previo) = atual.destinos.iter().find(|a| a.id == d.id) {
            if previo.nome != d.nome {
                return Ok(Confirmacao::FormularioObsoleto);
            }
            destinos_norm.push(previo.clone());
        } else {
            let mut matches = catalogo.iter().filter(|c| c.id == d.id);
            let Some(cand) = matches.next() else {
                return Ok(Confirmacao::DestinoInvalido);
            };
            if matches.next().is_some() || cand != d {
                return Ok(Confirmacao::DestinoInvalido);
            }
            destinos_norm.push(cand.clone());
        }
    }
    if atual.grupo != enviado.grupo {
        let tabela = if tipo == blocos::Tipo::Assinatura {
            "sim_bloco_cadastro_sintetico"
        } else {
            "sim_bloco_cadastro_tipado"
        };
        tx.execute(
            &format!(
                "UPDATE {tabela} SET grupo=?5
                 WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND numero=?4"
            ),
            params![
                instalacao.url_base(),
                cenario,
                tipo.nome(),
                numero,
                enviado.grupo
            ],
        )?;
        if enviado.grupo == "null" {
            tx.execute(
                "DELETE FROM sim_bloco_linha_grupo
                 WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND numero=?4",
                params![instalacao.url_base(), cenario, tipo.nome(), numero],
            )?;
        } else {
            tx.execute(
                "INSERT OR REPLACE INTO sim_bloco_linha_grupo(origem,cenario,tipo,numero,id_grupo)
                 VALUES(?1,?2,?3,?4,?5)",
                params![
                    instalacao.url_base(),
                    cenario,
                    tipo.nome(),
                    numero,
                    enviado.grupo
                ],
            )?;
        }
    }
    if normalizar_textarea(&atual.descricao) != normalizar_textarea(&enviado.descricao) {
        let desc = normalizar_textarea(&enviado.descricao);
        tx.execute(
            "UPDATE sim_bloco_linha SET descricao=?5
             WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND numero=?4",
            params![instalacao.url_base(), cenario, tipo.nome(), numero, desc],
        )?;
    }
    if atual.grupo != enviado.grupo {
        let tabela_cadastro = if tipo == blocos::Tipo::Assinatura {
            "sim_bloco_cadastro_sintetico"
        } else {
            "sim_bloco_cadastro_tipado"
        };
        tx.execute(
            &format!(
                "UPDATE {tabela_cadastro} SET grupo=?5
                 WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND numero=?4"
            ),
            params![
                instalacao.url_base(),
                cenario,
                tipo.nome(),
                numero,
                enviado.grupo
            ],
        )?;
        if enviado.grupo == "null" {
            tx.execute(
                "DELETE FROM sim_bloco_linha_grupo
                 WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND numero=?4",
                params![instalacao.url_base(), cenario, tipo.nome(), numero],
            )?;
        } else {
            tx.execute(
                "INSERT OR REPLACE INTO sim_bloco_linha_grupo(origem,cenario,tipo,numero,id_grupo)
                 VALUES(?1,?2,?3,?4,?5)",
                params![
                    instalacao.url_base(),
                    cenario,
                    tipo.nome(),
                    numero,
                    enviado.grupo
                ],
            )?;
        }
    }
    if tipo != blocos::Tipo::Interno && atual.destinos != destinos_norm {
        let tabela = if tipo == blocos::Tipo::Assinatura {
            "sim_bloco_destino_sintetico"
        } else {
            "sim_bloco_destino_tipado"
        };
        let mut prox: i64 = tx
            .query_row(
                &format!(
                    "SELECT MAX(posicao) FROM {tabela}
                     WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND numero=?4"
                ),
                params![instalacao.url_base(), cenario, tipo.nome(), numero],
                |r| r.get::<_, Option<i64>>(0),
            )?
            .map_or(0, |m| m + 1);
        for remoto in &atual.destinos {
            if !destinos_norm.iter().any(|d| d.id == remoto.id) {
                tx.execute(
                    &format!(
                        "DELETE FROM {tabela}
                         WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND numero=?4 AND id=?5"
                    ),
                    params![
                        instalacao.url_base(),
                        cenario,
                        tipo.nome(),
                        numero,
                        remoto.id
                    ],
                )?;
            }
        }
        for d in &destinos_norm {
            if !atual.destinos.iter().any(|a| a.id == d.id) {
                tx.execute(
                    &format!(
                        "INSERT INTO {tabela}(origem,cenario,tipo,numero,posicao,id,nome)
                         VALUES(?1,?2,?3,?4,?5,?6,?7)"
                    ),
                    params![
                        instalacao.url_base(),
                        cenario,
                        tipo.nome(),
                        numero,
                        prox,
                        d.id,
                        d.nome
                    ],
                )?;
                prox = prox.checked_add(1).ok_or(rusqlite::Error::InvalidQuery)?;
            }
        }
    }
    tx.commit()?;
    Ok(Confirmacao::Acrescentado)
}

#[cfg(test)]
#[path = "bloco_destino_sintetico_tests.rs"]
mod tests;
