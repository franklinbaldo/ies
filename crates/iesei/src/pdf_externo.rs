//! Estado tipado do PDF externo simulado, comum ao IES e ao anti-IES.
//! O upload temporário e o cadastro definitivo são transições independentes.
use crate::documentos_simulados as documentos;
pub use crate::documentos_simulados::Processo;
use crate::instalacao::Instalacao;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TipoExterno {
    pub id: String,
    pub nome: String,
    pub limite_bytes: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Temporario {
    pub id: i64,
    pub nome: String,
    pub tamanho: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Documento {
    pub id: i64,
    pub numero_sei: String,
    pub id_serie: String,
    pub tipo: String,
    pub nome: String,
    pub tamanho: u64,
}

impl Documento {
    /// Identidade pública única entre árvore JS e redirecionamento HTTP.
    /// Os rowids dos documentos internos e externos são independentes.
    #[must_use]
    pub fn id_publico(&self) -> String {
        format!("8{:012}", self.id)
    }
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub enum ErroPdfExterno {
    Sqlite(#[from] rusqlite::Error),
    EntradaInvalida,
    ProcessoAusente,
    ProcessoNaoAbertoNaUnidade,
    TipoAusente,
    UploadAusente,
    UploadSemConteudoRecuperavel,
    LimiteExcedido,
}

impl From<documentos::ErroDocumentosSimulados> for ErroPdfExterno {
    fn from(erro: documentos::ErroDocumentosSimulados) -> Self {
        match erro {
            documentos::ErroDocumentosSimulados::Sqlite(erro) => Self::Sqlite(erro),
            documentos::ErroDocumentosSimulados::EntradaInvalida => Self::EntradaInvalida,
            documentos::ErroDocumentosSimulados::ProcessoIndisponivel => Self::ProcessoAusente,
            documentos::ErroDocumentosSimulados::ProcessoNaoAbertoNaUnidade => {
                Self::ProcessoNaoAbertoNaUnidade
            }
            documentos::ErroDocumentosSimulados::TipoIndisponivel => Self::TipoAusente,
        }
    }
}

fn id_valido(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())
}

fn texto_valido(texto: &str) -> bool {
    !texto.trim().is_empty() && !texto.contains(['\r', '\n', '±', '#'])
}

fn numero(tamanho: u64) -> Result<i64, ErroPdfExterno> {
    i64::try_from(tamanho).map_err(|_| ErroPdfExterno::EntradaInvalida)
}

/// Semeia uma hipótese sintética, sempre isolada por origem e cenário.
///
/// # Errors
/// Preserva a causa SQLite e recusa identidades ou limites inválidos.
pub fn semear(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    processo: &Processo,
    tipo: &TipoExterno,
) -> Result<(), ErroPdfExterno> {
    if !texto_valido(cenario)
        || !id_valido(&processo.id)
        || !texto_valido(&processo.nup)
        || !texto_valido(&processo.unidade)
        || !id_valido(&tipo.id)
        || !texto_valido(&tipo.nome)
        || tipo.limite_bytes == 0
    {
        return Err(ErroPdfExterno::EntradaInvalida);
    }
    documentos::registrar_processo(banco, origem, cenario, processo)?;
    banco.execute(
        "INSERT INTO externo_tipo (origem, cenario, id_procedimento, id_serie, nome, limite_bytes)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT (origem, cenario, id_procedimento, id_serie)
         DO UPDATE SET nome=excluded.nome, limite_bytes=excluded.limite_bytes",
        params![
            origem.url_base(),
            cenario,
            processo.id,
            tipo.id,
            tipo.nome,
            numero(tipo.limite_bytes)?
        ],
    )?;
    Ok(())
}

/// Ausência de processo é distinta de processo sem documentos.
///
/// # Errors
/// Propaga erros SQLite sem convertê-los em ausência.
pub fn processo(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id: &str,
) -> Result<Option<Processo>, ErroPdfExterno> {
    documentos::ler_processo(banco, origem, cenario, id).map_err(ErroPdfExterno::from)
}

/// Tipos realmente disponíveis no cenário, sem inventar alternativas.
///
/// # Errors
/// Propaga a falha SQL ou recusa tamanho negativo na projeção.
pub fn tipos(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id: &str,
) -> Result<Vec<TipoExterno>, ErroPdfExterno> {
    let mut consulta = banco.prepare(
        "SELECT id_serie, nome, limite_bytes FROM externo_tipo
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 ORDER BY id_serie",
    )?;
    let linhas = consulta.query_map(params![origem.url_base(), cenario, id], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, i64>(2)?,
        ))
    })?;
    let mut tipos = Vec::new();
    for linha in linhas {
        let (id, nome, limite) = linha?;
        tipos.push(TipoExterno {
            id,
            nome,
            limite_bytes: u64::try_from(limite).map_err(|_| ErroPdfExterno::EntradaInvalida)?,
        });
    }
    Ok(tipos)
}

/// Registra exatamente o arquivo recebido, sem cadastrar documento.
///
/// # Errors
/// Recusa upload fora do processo/limite, além de preservar erro SQLite.
pub fn receber(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id_procedimento: &str,
    nome: &str,
    tamanho: u64,
) -> Result<Temporario, ErroPdfExterno> {
    inserir_upload(banco, origem, cenario, id_procedimento, nome, tamanho, None)
}

fn inserir_upload(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id_procedimento: &str,
    nome: &str,
    tamanho: u64,
    conteudo: Option<&[u8]>,
) -> Result<Temporario, ErroPdfExterno> {
    if !texto_valido(nome) || tamanho == 0 {
        return Err(ErroPdfExterno::EntradaInvalida);
    }
    if processo(banco, origem, cenario, id_procedimento)?.is_none() {
        return Err(ErroPdfExterno::ProcessoAusente);
    }
    let limites = tipos(banco, origem, cenario, id_procedimento)?;
    if limites.is_empty() {
        return Err(ErroPdfExterno::TipoAusente);
    }
    if !limites.iter().any(|t| tamanho <= t.limite_bytes) {
        return Err(ErroPdfExterno::LimiteExcedido);
    }
    banco.execute(
        "INSERT INTO externo_upload (origem, cenario, id_procedimento, nome, tamanho, conteudo)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            origem.url_base(),
            cenario,
            id_procedimento,
            nome,
            numero(tamanho)?,
            conteudo
        ],
    )?;
    Ok(Temporario {
        id: banco.last_insert_rowid(),
        nome: nome.to_owned(),
        tamanho,
    })
}

/// Guarda os bytes reais do upload sintético sem produzir conteúdo fictício.
/// # Errors
/// Propaga a causa original do upload e do SQLite.
pub fn receber_conteudo(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id_procedimento: &str,
    nome: &str,
    bytes: &[u8],
) -> Result<Temporario, ErroPdfExterno> {
    let tamanho = u64::try_from(bytes.len()).map_err(|_| ErroPdfExterno::EntradaInvalida)?;
    inserir_upload(
        banco,
        origem,
        cenario,
        id_procedimento,
        nome,
        tamanho,
        Some(bytes),
    )
}

/// Consulta o original pelo `id_anexo` publicado na árvore de documentos.
/// # Errors
/// Preserva erros SQLite e recusa identidade inválida.
pub fn conteudo_do_anexo(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id_anexo: &str,
) -> Result<Option<Vec<u8>>, ErroPdfExterno> {
    if !id_valido(id_anexo) {
        return Err(ErroPdfExterno::EntradaInvalida);
    }
    let id = id_anexo
        .parse::<i64>()
        .map_err(|_| ErroPdfExterno::EntradaInvalida)?;
    let conteudo: Option<Option<Vec<u8>>> = banco
        .query_row(
            "SELECT u.conteudo FROM externo_documento d
             JOIN externo_upload u ON u.id=d.id_upload
             WHERE d.id=?1 AND d.origem=?2 AND d.cenario=?3",
            params![id, origem.url_base(), cenario],
            |r| r.get(0),
        )
        .optional()?;
    Ok(conteudo.flatten())
}

/// Processo proprietário de um PDF publicado na árvore.
/// A identidade pública é derivada do rowid, nunca de uma URL assinada.
/// Ausência no SQLite significa desconhecido, não prova de inexistência.
///
/// # Errors
/// Propaga a causa SQLite sem reclassificar ausência como erro.
pub fn processo_do_documento_publico(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id_publico: &str,
) -> Result<Option<String>, ErroPdfExterno> {
    let Some(sufixo) = id_publico.strip_prefix('8') else {
        return Ok(None);
    };
    let Ok(id) = sufixo.parse::<i64>() else {
        return Ok(None);
    };
    if format!("8{id:012}") != id_publico {
        return Ok(None);
    }
    banco
        .query_row(
            "SELECT id_procedimento FROM externo_documento
             WHERE origem=?1 AND cenario=?2 AND id=?3",
            params![origem.url_base(), cenario, id],
            |linha| linha.get(0),
        )
        .optional()
        .map_err(ErroPdfExterno::from)
}

// O rowid é global; a identidade publicada e a pesquisa são por cenário.
fn proxima_identidade(
    banco: &Transaction<'_>,
    origem: &Instalacao,
    cenario: &str,
) -> rusqlite::Result<(i64, String)> {
    let mut id: i64 = banco.query_row(
        "SELECT MAX(
            COALESCE((SELECT seq FROM sqlite_sequence WHERE name='externo_documento'), 0),
            COALESCE((SELECT MAX(id) FROM externo_documento), 0))",
        [],
        |r| r.get(0),
    )?;
    loop {
        id = id.checked_add(1).ok_or(rusqlite::Error::InvalidQuery)?;
        let numero = id
            .checked_add(50_000_000)
            .ok_or(rusqlite::Error::InvalidQuery)?;
        let numero = format!("{numero:09}");
        let ocupado: bool = banco.query_row(
            "SELECT EXISTS(
                SELECT 1 FROM documento_simulado
                WHERE origem=?1 AND cenario=?2
                  AND (id_documento=?3 OR ltrim(numero, '0')=?4)
                UNION ALL
                SELECT 1 FROM externo_documento
                WHERE origem=?1 AND cenario=?2 AND ltrim(numero_sei, '0')=?4
                UNION ALL
                SELECT 1 FROM documento_excluido
                WHERE origem=?1 AND cenario=?2
                  AND (id_documento=?3 OR ltrim(numero, '0')=?4)
             )",
            params![
                origem.url_base(),
                cenario,
                format!("8{id:012}"),
                numero.trim_start_matches('0')
            ],
            |r| r.get(0),
        )?;
        if !ocupado {
            return Ok((id, numero));
        }
    }
}

/// Um cadastro definitivo consome um recibo existente uma única vez.
/// A reserva da identidade é atômica com a criação, sem documento fantasma.
///
/// # Errors
/// Recusa processo fechado na unidade da oferta ou cadastro incompatível.
pub fn cadastrar(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id_procedimento: &str,
    id_serie: &str,
    id_upload: i64,
) -> Result<Documento, ErroPdfExterno> {
    let tipo = tipos(banco, origem, cenario, id_procedimento)?
        .into_iter()
        .find(|tipo| tipo.id == id_serie)
        .ok_or(ErroPdfExterno::TipoAusente)?;
    let temporario: Option<(String, i64, bool)> = banco
        .query_row(
            "SELECT nome, tamanho,
                    conteudo IS NOT NULL AND typeof(conteudo)='blob'
                    AND length(conteudo)=tamanho
             FROM externo_upload
             WHERE id=?1 AND origem=?2 AND cenario=?3 AND id_procedimento=?4",
            params![id_upload, origem.url_base(), cenario, id_procedimento],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    let (nome, tamanho, conteudo_recuperavel) = temporario.ok_or(ErroPdfExterno::UploadAusente)?;
    if !conteudo_recuperavel {
        return Err(ErroPdfExterno::UploadSemConteudoRecuperavel);
    }
    let tamanho = u64::try_from(tamanho).map_err(|_| ErroPdfExterno::EntradaInvalida)?;
    if tamanho > tipo.limite_bytes {
        return Err(ErroPdfExterno::LimiteExcedido);
    }
    let transacao = Transaction::new_unchecked(banco, TransactionBehavior::Immediate)?;
    documentos::conferir_abertura(&transacao, origem, cenario, id_procedimento)?;
    let (id, numero_sei) = proxima_identidade(&transacao, origem, cenario)?;
    transacao.execute(
        "INSERT INTO externo_documento
         (id, origem, cenario, id_procedimento, id_serie, id_upload, numero_sei, nome, tamanho)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            id,
            origem.url_base(),
            cenario,
            id_procedimento,
            id_serie,
            id_upload,
            numero_sei,
            nome,
            numero(tamanho)?
        ],
    )?;
    transacao.commit()?;
    Ok(Documento {
        id,
        numero_sei,
        id_serie: id_serie.to_owned(),
        tipo: tipo.nome,
        nome,
        tamanho,
    })
}

/// Releitura independente comprova somente documentos definitivos.
///
/// # Errors
/// Propaga erros SQL sem transformar ausência em documento vazio.
pub fn documentos(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id_procedimento: &str,
) -> Result<Vec<Documento>, ErroPdfExterno> {
    let mut consulta = banco.prepare(
        "SELECT d.id, d.numero_sei, d.id_serie, t.nome, d.nome, d.tamanho
         FROM externo_documento d JOIN externo_tipo t ON
           (t.origem=d.origem AND t.cenario=d.cenario
            AND t.id_procedimento=d.id_procedimento AND t.id_serie=d.id_serie)
         WHERE d.origem=?1 AND d.cenario=?2 AND d.id_procedimento=?3 ORDER BY d.id",
    )?;
    let linhas = consulta.query_map(params![origem.url_base(), cenario, id_procedimento], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, String>(4)?,
            r.get::<_, i64>(5)?,
        ))
    })?;
    let mut documentos = Vec::new();
    for linha in linhas {
        let (id, numero_sei, id_serie, tipo, nome, tamanho) = linha?;
        documentos.push(Documento {
            id,
            numero_sei,
            id_serie,
            tipo,
            nome,
            tamanho: u64::try_from(tamanho).map_err(|_| ErroPdfExterno::EntradaInvalida)?,
        });
    }
    Ok(documentos)
}
