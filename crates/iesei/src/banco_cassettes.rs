//! Banco efêmero derivado das cassettes, separado de ies.sqlite3.
use crate::instalacao::Instalacao;
use crate::observacao::{FaixaObservada, TabelaObservada, UnidadeExibida};
use rusqlite::{Connection, OptionalExtension, params};

pub const ESQUEMA: &str = concat!(
    include_str!("../migrations/0001_controle_resumido.sql"),
    "\n",
    include_str!("../migrations/0002_retornos_mensais.sql"),
    "\n",
    include_str!("../migrations/0003_documento_versoes.sql"),
    "\n",
    include_str!("../migrations/0004_documentos_simulados.sql"),
    "\n",
    include_str!("../migrations/0005_documento_processo.sql"),
    "\n",
    include_str!("../migrations/0006_controle_detalhado.sql"),
    "\n",
    include_str!("../migrations/0007_processo_envio.sql"),
    "\n",
    include_str!("../migrations/0008_pdf_externo.sql"),
    "\n",
    include_str!("../migrations/0009_versao_inacessivel.sql"),
    "\n",
    include_str!("../migrations/0010_sessao_bloqueada.sql"),
    "\n",
    include_str!("../migrations/0011_editor_documento.sql"),
    "\n",
    include_str!("../migrations/0012_pdf_original.sql"),
    "\n",
    include_str!("../migrations/0013_cancelamento_documento.sql"),
    "\n",
    include_str!("../migrations/0014_pesquisa_documento_sem_resultado.sql"),
    "\n",
    include_str!("../migrations/0015_pesquisa_documento_paginas.sql"),
    "\n",
    include_str!("../migrations/0016_processo_relacionamentos.sql"),
    "\n",
    include_str!("../migrations/0017_tipo_processo_simulado.sql"),
    "\n",
    include_str!("../migrations/0018_processo_atribuicao.sql"),
    "\n",
    include_str!("../migrations/0019_ciencia_documental.sql"),
    "\n",
    include_str!("../migrations/0020_prazo_processo.sql"),
    "\n",
    include_str!("../migrations/0021_prazo_dias.sql"),
    "\n",
    include_str!("../migrations/0022_sessao_usuario_ciencia.sql"),
    "\n",
    include_str!("../migrations/0023_ciencia_documental_lista_invisivel.sql"),
    "\n",
    include_str!("../migrations/0024_ciencia_processo.sql"),
    "\n",
    include_str!("../migrations/0025_pasta_pendente.sql"),
    "\n",
    include_str!("../migrations/0026_blocos_listados.sql"),
    "\n",
    include_str!("../migrations/0027_andamento_processo.sql"),
    "\n",
    include_str!("../migrations/0028_blocos_paginas.sql"),
    "\n",
    include_str!("../migrations/0029_bloco_detalhe.sql"),
    "\n",
    include_str!("../migrations/0030_sobrestamento.sql"),
    "\n",
    include_str!("../migrations/0031_marcadores.sql"),
    "\n",
    include_str!("../migrations/0032_anexacao_processo.sql"),
    "\n",
    include_str!("../migrations/0033_comentarios.sql"),
    "\n",
    include_str!("../migrations/0034_catalogo_marcadores.sql"),
    "\n",
    include_str!("../migrations/0035_acompanhamentos.sql"),
    "\n",
    include_str!("../migrations/0036_validacao_acesso.sql"),
    "\n",
    include_str!("../migrations/0037_validacao_acesso_recusada.sql"),
    "\n",
    include_str!("../migrations/0038_colunas_detalhe.sql"),
    "\n",
    include_str!("../migrations/0039_processo_criado.sql"),
    "\n",
    include_str!("../migrations/0040_texto_padrao_simulado.sql"),
    "\n",
    include_str!("../migrations/0041_pesquisa_processo_periodo.sql"),
    "\n",
    include_str!("../migrations/0042_documento_revisao_secao.sql"),
    "\n",
    include_str!("../migrations/0043_grupos_envio.sql"),
    "\n",
    include_str!("../migrations/0044_processo_criado_assunto.sql"),
    "\n",
    include_str!("../migrations/0045_processo_criado_cadastro.sql"),
    "\n",
    include_str!("../migrations/0046_bloco_destino_sintetico.sql"),
    "\n",
    include_str!("../migrations/0047_pesquisa_documento_q.sql"),
    "\n",
    include_str!("../migrations/0048_grupos_acompanhamento.sql"),
    "\n",
    include_str!("../migrations/0049_bloco_disponibilizar_sintetico.sql"),
    "\n",
    include_str!("../migrations/0050_bloco_numero_retirado.sql"),
    "\n",
    include_str!("../migrations/0051_lupa_unidades.sql"),
    "\n",
    include_str!("../migrations/0052_pdf_integral_observado.sql"),
    "\n",
    include_str!("../migrations/0053_pesquisa_processo_contato.sql"),
    "\n",
    include_str!("../migrations/0054_pesquisa_documento_numero_proprio.sql"),
    "\n",
    include_str!("../migrations/0055_lupa_paginada.sql"),
    "\n",
    include_str!("../migrations/0056_pesquisa_processo_texto.sql"),
    "\n",
    include_str!("../migrations/0057_pesquisa_documento_nome_arvore.sql"),
    "\n",
    include_str!("../migrations/0058_filtro_caixa_marcador.sql"),
    "\n",
    include_str!("../migrations/0059_coorte_caixa_marcador.sql"),
    "\n",
    include_str!("../migrations/0060_pesquisa_documento_tipo_documental.sql"),
    "\n",
    include_str!("../migrations/0061_pesquisa_processo_orgaos.sql"),
    "\n",
    include_str!("../migrations/0062_pesquisa_avancada.sql"),
    "\n",
    include_str!("../migrations/0063_pesquisa_avancada_documental.sql"),
    "\n",
    include_str!("../migrations/0064_processo_criado_nivel.sql"),
    "\n",
    include_str!("../migrations/0065_pesquisa_avancada_documental_paginas.sql"),
    "\n",
    include_str!("../migrations/0066_pesquisa_documento_texto_avancado.sql"),
    "\n",
    include_str!("../migrations/0067_pesquisa_documento_nome_externo_unico.sql"),
    "\n",
    include_str!("../migrations/0068_pesquisa_processo_restringir_orgao.sql"),
    "\n",
    include_str!("../migrations/0069_bloco_rota_sintetica.sql"),
    "\n",
    include_str!("../migrations/0070_pesquisa_documental_periodo.sql"),
    "\n",
    include_str!("../migrations/0071_pesquisa_processo_papeis_contato.sql"),
    "\n",
    include_str!("../migrations/0072_pesquisa_documental_contato.sql"),
    "\n",
    include_str!("../migrations/0073_documento_movido.sql"),
    "\n",
    include_str!("../migrations/0074_conteudo_texto_padrao.sql"),
    "\n",
    include_str!("../migrations/0075_pontos_de_controle.sql"),
    "\n",
    include_str!("../migrations/0076_processo_acessos_externos.sql"),
    "\n",
    include_str!("../migrations/0077_grupos_email.sql"),
    "\n",
    include_str!("../migrations/0078_grupos_bloco.sql"),
    "\n",
    include_str!("../migrations/0079_documento_externo_movido.sql"),
    "\n",
    include_str!("../migrations/0080_sequencia_grupos_bloco.sql"),
    "\n",
    include_str!("../migrations/0081_unidade_painel.sql"),
    "\n",
    include_str!("../migrations/0082_desempenho.sql"),
    "\n",
    include_str!("../migrations/0083_estatisticas_unidade.sql"),
    "\n",
    include_str!("../migrations/0084_grupos_contato.sql"),
    "\n",
    include_str!("../migrations/0085_publicacao_documento.sql"),
    "\n",
    include_str!("../migrations/0086_processo_excluido.sql"),
    "\n",
    include_str!("../migrations/0087_liberacao_acesso_externo.sql"),
    "\n",
    include_str!("../migrations/0088_assinaturas_externas.sql"),
    "\n",
    include_str!("../migrations/0089_publicacao_relacionada.sql"),
    "\n",
    include_str!("../migrations/0090_documento_excluido.sql"),
    "\n",
    include_str!("../migrations/0091_base_conhecimento.sql"),
    "\n",
    include_str!("../migrations/0092_sequencia_acompanhamentos.sql"),
    "\n",
    include_str!("../migrations/0093_documento_nivel.sql"),
    "\n",
    include_str!("../migrations/0094_documento_alteracao_cadastral.sql"),
    "\n",
    include_str!("../migrations/0095_acesso_externo_parcial.sql"),
    "\n",
    include_str!("../migrations/0096_reabertura_notificacao.sql"),
    "\n",
    include_str!("../migrations/0097_bloco_alterar_estendido.sql"),
    "\n",
    include_str!("../migrations/0098_sobrestamento_vinculo.sql"),
    "\n",
    include_str!("../migrations/0099_desempenho_filtros_detalhe.sql"),
    "\n",
    include_str!("../migrations/0100_favoritos.sql"),
    "\n",
    include_str!("../migrations/0101_anotacao_prioridade.sql"),
    "\n",
    include_str!("../migrations/0102_documento_numero_data.sql"),
    "\n",
    include_str!("../migrations/0103_bloco_lista_filtros.sql"),
    "\n",
    include_str!("../migrations/0104_prioridade_processo.sql"),
    "\n",
    include_str!("../migrations/0105_documento_participantes.sql"),
    "\n",
    include_str!("../migrations/0106_grupos_favoritos.sql")
);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Linha {
    pub id: String,
    pub numero: String,
    pub visualizado: bool,
    pub sigiloso: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ControleResumido {
    pub instalacao: Instalacao,
    pub unidade: UnidadeExibida,
    pub recebidos: TabelaObservada<Linha>,
    pub gerados: TabelaObservada<Linha>,
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub enum ErroBancoCassettes {
    Sqlite(#[from] rusqlite::Error),
    ObservacaoInsuficiente,
    DadoInvalido,
}

/// Total e faixa publicados para uma categoria no esquema SQL.
struct TabelaSql {
    total: Option<i64>,
    inicio: Option<i64>,
    fim: Option<i64>,
}

/// Metadados SQL de uma observação R, sem tupla anônima de sete valores.
struct Metadados {
    unidade: String,
    rec_total: Option<i64>,
    rec_inicio: Option<i64>,
    rec_fim: Option<i64>,
    ger_total: Option<i64>,
    ger_inicio: Option<i64>,
    ger_fim: Option<i64>,
}

/// Cria o esquema da sessão de testes; nunca migra um banco operacional.
///
/// # Errors
/// Propaga a falha de SQLite.
pub fn iniciar(banco: &Connection) -> rusqlite::Result<()> {
    banco.execute_batch(ESQUEMA)
}

fn numero_sql(numero: usize) -> Result<i64, ErroBancoCassettes> {
    i64::try_from(numero).map_err(|_| ErroBancoCassettes::DadoInvalido)
}

fn metadados(tabela: &TabelaObservada<Linha>) -> Result<TabelaSql, ErroBancoCassettes> {
    if !tabela.pagina_verificavel() {
        return Err(ErroBancoCassettes::ObservacaoInsuficiente);
    }
    let total = tabela.total_declarado.map(numero_sql).transpose()?;
    let inicio = tabela
        .faixa_observada
        .map(|f| numero_sql(f.inicio()))
        .transpose()?;
    let fim = tabela
        .faixa_observada
        .map(|f| numero_sql(f.fim()))
        .transpose()?;
    Ok(TabelaSql { total, inicio, fim })
}

/// Guarda somente o Controle R cujo conteúdo o IES realmente leu.
///
/// # Errors
/// Recusa páginas insuficientes, IDs inválidos e erros SQL.
pub fn guardar(
    banco: &mut Connection,
    cenario: &str,
    controle: &ControleResumido,
) -> Result<(), ErroBancoCassettes> {
    if cenario.is_empty() {
        return Err(ErroBancoCassettes::DadoInvalido);
    }
    let rec = metadados(&controle.recebidos)?;
    let ger = metadados(&controle.gerados)?;
    for linha in controle
        .recebidos
        .linhas
        .iter()
        .chain(&controle.gerados.linhas)
    {
        if linha.id.is_empty()
            || !linha.id.bytes().all(|b| b.is_ascii_digit())
            || linha.numero.is_empty()
        {
            return Err(ErroBancoCassettes::DadoInvalido);
        }
    }
    let origem = controle.instalacao.url_base();
    let transacao = banco.transaction()?;
    transacao.execute(
        "INSERT INTO controle_resumido
         (origem, cenario, unidade, recebidos_total, recebidos_inicio,
          recebidos_fim, gerados_total, gerados_inicio, gerados_fim)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
         ON CONFLICT(origem, cenario) DO UPDATE SET
         unidade=excluded.unidade,
         recebidos_total=excluded.recebidos_total,
         recebidos_inicio=excluded.recebidos_inicio,
         recebidos_fim=excluded.recebidos_fim,
         gerados_total=excluded.gerados_total,
         gerados_inicio=excluded.gerados_inicio,
         gerados_fim=excluded.gerados_fim",
        params![
            origem,
            cenario,
            controle.unidade.as_str(),
            rec.total,
            rec.inicio,
            rec.fim,
            ger.total,
            ger.inicio,
            ger.fim
        ],
    )?;
    transacao.execute(
        "DELETE FROM controle_linha WHERE origem=?1 AND cenario=?2",
        params![origem, cenario],
    )?;
    for (categoria, tabela) in [
        ("recebidos", &controle.recebidos),
        ("gerados", &controle.gerados),
    ] {
        for (posicao, linha) in tabela.linhas.iter().enumerate() {
            transacao.execute(
                "INSERT INTO controle_linha
                 (origem, cenario, categoria, posicao, id, numero,
                  visualizado, sigiloso) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    origem,
                    cenario,
                    categoria,
                    numero_sql(posicao)?,
                    linha.id,
                    linha.numero,
                    linha.visualizado,
                    linha.sigiloso
                ],
            )?;
        }
    }
    // Alternar R/D na sessão remove a visão anterior, sem snapshots concorrentes.
    transacao.execute(
        "DELETE FROM controle_detalhado_linha WHERE origem=?1 AND cenario=?2",
        params![origem, cenario],
    )?;
    transacao.execute(
        "DELETE FROM controle_detalhado WHERE origem=?1 AND cenario=?2",
        params![origem, cenario],
    )?;
    transacao.commit()?;
    Ok(())
}

fn positivo(numero: Option<i64>) -> Result<Option<usize>, ErroBancoCassettes> {
    numero
        .map(|n| usize::try_from(n).map_err(|_| ErroBancoCassettes::DadoInvalido))
        .transpose()
}

fn tabela(
    total: Option<i64>,
    inicio: Option<i64>,
    fim: Option<i64>,
    linhas: Vec<Linha>,
) -> Result<TabelaObservada<Linha>, ErroBancoCassettes> {
    let faixa = match (positivo(inicio)?, positivo(fim)?) {
        (None, None) => None,
        (Some(i), Some(f)) => {
            Some(FaixaObservada::nova(i, f).ok_or(ErroBancoCassettes::DadoInvalido)?)
        }
        _ => return Err(ErroBancoCassettes::DadoInvalido),
    };
    let tabela = TabelaObservada::nova(positivo(total)?, faixa, linhas)
        .map_err(|_| ErroBancoCassettes::DadoInvalido)?;
    if !tabela.pagina_verificavel() {
        return Err(ErroBancoCassettes::ObservacaoInsuficiente);
    }
    Ok(tabela)
}

/// Um SELECT de metadados e um SELECT de linhas, sem N+1.
/// Ausência de snapshot não significa unidade ou lista vazia.
///
/// # Errors
/// Propaga erros SQLite e rejeita estado malformado sem inferências.
pub fn ler(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Result<Option<ControleResumido>, ErroBancoCassettes> {
    let origem = instalacao.url_base();
    let dados: Option<Metadados> = banco
        .query_row(
            "SELECT unidade, recebidos_total, recebidos_inicio, recebidos_fim,
                    gerados_total, gerados_inicio, gerados_fim
             FROM controle_resumido WHERE origem=?1 AND cenario=?2",
            params![origem, cenario],
            |r| {
                Ok(Metadados {
                    unidade: r.get(0)?,
                    rec_total: r.get(1)?,
                    rec_inicio: r.get(2)?,
                    rec_fim: r.get(3)?,
                    ger_total: r.get(4)?,
                    ger_inicio: r.get(5)?,
                    ger_fim: r.get(6)?,
                })
            },
        )
        .optional()?;
    let Some(dados) = dados else {
        return Ok(None);
    };
    let unidade = UnidadeExibida::nova(&dados.unidade).ok_or(ErroBancoCassettes::DadoInvalido)?;
    let mut recebidos = Vec::new();
    let mut gerados = Vec::new();
    let mut consulta = banco.prepare(
        "SELECT categoria, id, numero, visualizado, sigiloso
         FROM controle_linha WHERE origem=?1 AND cenario=?2
         ORDER BY categoria, posicao",
    )?;
    let rows = consulta.query_map(params![origem, cenario], |r| {
        Ok((
            r.get::<_, String>(0)?,
            Linha {
                id: r.get(1)?,
                numero: r.get(2)?,
                visualizado: r.get(3)?,
                sigiloso: r.get(4)?,
            },
        ))
    })?;
    for item in rows {
        let (categoria, linha) = item?;
        match categoria.as_str() {
            "recebidos" => recebidos.push(linha),
            "gerados" => gerados.push(linha),
            _ => return Err(ErroBancoCassettes::DadoInvalido),
        }
    }
    Ok(Some(ControleResumido {
        instalacao: instalacao.clone(),
        unidade,
        recebidos: tabela(dados.rec_total, dados.rec_inicio, dados.rec_fim, recebidos)?,
        gerados: tabela(dados.ger_total, dados.ger_inicio, dados.ger_fim, gerados)?,
    }))
}
