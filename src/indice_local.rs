//! Índice local SQLite ([ADR 0003](../docs/arquitetura/0003-indice-local.md)):
//! um palpite barato que o servidor sempre vence.
//!
//! - `instalacao`: a instalação aceita a entrada sem assinatura
//!   `procedimento_trabalhar&id_procedimento=N`? (recusa expira em 30 dias);
//! - `processo`: identidade durável NUP ↔ `id_procedimento`;
//! - `documento`: número SEI ↔ (`id_procedimento`, `id_documento`);
//! - `link_assinado`: URLs assinadas **literais**, válidas só na geração de
//!   sessão (e unidade) em que foram vistas.
//!
//! Falha do banco nunca derruba um comando: o índice se desliga e tudo segue
//! como se ele não existisse (`None` nas consultas, nada nas gravações), mas
//! a causa fica guardada em [`IndiceLocal::avisos`] para a saída do comando.
//! Nenhuma requisição é feita para alimentá-lo e nenhuma transação atravessa
//! HTTP: cada chamada abre, roda uma transação minúscula e fecha.
mod abertura;
mod autocomplete;
mod continuacoes;
mod documentos;
mod entrada_por_id;
mod falhas;
mod identidade;
mod links;
mod observacoes;
mod unidades;
mod validacao;

pub(crate) use continuacoes::CursorDaContinuacao;

#[cfg(test)]
pub(crate) mod tests;
#[cfg(test)]
mod tests_documentos;
#[cfg(test)]
mod tests_entrada;
#[cfg(test)]
mod tests_falhas;
#[cfg(test)]
mod tests_links;

use crate::configuracao::ArquivosDeAcesso;
use abertura::EtapaSqlite;
use std::cell::{Cell, RefCell};
use std::ffi::OsStr;
use std::fmt;
use std::path::{Path, PathBuf};

// Lido por `ies processo NUP`; alimentado também pela colheita do Controle.
pub(crate) use autocomplete::{ChaveDoAutocomplete, OfertaDeAutocomplete};
pub(crate) use documentos::DocumentoGuardado;
pub(crate) use entrada_por_id::{
    AceiteDaEntrada, LinksPublicos, url_da_entrada_por_id, url_da_entrada_por_id_com_documento,
};
pub(crate) use falhas::{FalhaDoIndice, anexar_avisos, avisar_no_texto};
pub(crate) use links::{ChaveDoLink, unidade_dos_links};
pub(crate) use unidades::{
    ListaGuardada, UnidadeGuardada, chave as chave_da_unidade, filtrar_lista,
};
#[cfg(test)]
pub(crate) use validacao::RegistroRecusado;
pub(crate) use validacao::{UrlAssinada, conferir_numero_sei};

/// Nome do banco ao lado do `IES_URL_CONTROLE_FILE`.
pub(crate) const NOME_DO_ARQUIVO: &str = "ies.sqlite3";

type Relogio = Box<dyn Fn() -> f64 + Send>;

/// Índice de um processo `ies`. Não é `Sync`; cada processo (ou thread)
/// abre o seu e o SQLite coordena o arquivo (WAL e `busy_timeout`).
pub(crate) struct IndiceLocal {
    disponibilidade: RefCell<DisponibilidadeDoIndice>,
    relogio: Relogio,
    /// O que o índice detectou e não derrubou o comando, na ordem.
    falhas: Cell<Vec<FalhaDoIndice>>,
}

/// Ciclo de vida do cache local durante uma invocação. A abertura é tardia;
/// qualquer falha do banco é terminal para esta instância.
#[derive(Debug)]
enum DisponibilidadeDoIndice {
    DesligadoPorConfiguracao,
    AguardandoAbertura(PathBuf),
    Pronto(PathBuf),
    FalhaTerminal,
}

/// Nem o caminho (diz onde a sessão mora) nem dados.
impl fmt::Debug for IndiceLocal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("IndiceLocal")
            .field("ligado", &self.ligado())
            .finish_non_exhaustive()
    }
}

/// Caminho do banco: `None` se `IES_SEM_INDICE` tem valor não vazio
/// diferente de `0`; `IES_INDICE_FILE` não vazio; senão `ies.sqlite3` no
/// diretório do arquivo da URL do Controle.
pub(crate) fn caminho_do_indice(
    sem_indice: Option<&OsStr>,
    arquivo: Option<&OsStr>,
    url_controle: &Path,
) -> Option<PathBuf> {
    if sem_indice.is_some_and(|valor| !valor.is_empty() && valor != "0") {
        return None;
    }
    if let Some(arquivo) = arquivo.filter(|valor| !valor.is_empty()) {
        return Some(PathBuf::from(arquivo));
    }
    let pasta = url_controle.parent().unwrap_or(Path::new(""));
    Some(pasta.join(NOME_DO_ARQUIVO))
}

impl IndiceLocal {
    /// Lê `IES_SEM_INDICE` e `IES_INDICE_FILE` do ambiente.
    pub(crate) fn da_configuracao(arquivos: &ArquivosDeAcesso) -> Self {
        match caminho_do_indice(
            std::env::var_os("IES_SEM_INDICE").as_deref(),
            std::env::var_os("IES_INDICE_FILE").as_deref(),
            &arquivos.url_controle,
        ) {
            Some(caminho) => Self::em(caminho),
            None => Self::desligado(),
        }
    }

    /// Índice no caminho dado; nada é aberto até a primeira chamada.
    pub(crate) fn em(caminho: PathBuf) -> Self {
        Self {
            disponibilidade: RefCell::new(DisponibilidadeDoIndice::AguardandoAbertura(caminho)),
            relogio: Box::new(agora_do_sistema),
            falhas: Cell::default(),
        }
    }

    pub(crate) fn desligado() -> Self {
        Self {
            disponibilidade: RefCell::new(DisponibilidadeDoIndice::DesligadoPorConfiguracao),
            relogio: Box::new(agora_do_sistema),
            falhas: Cell::default(),
        }
    }

    /// Relógio injetado (segundos desde a época), para testes.
    #[cfg(test)]
    pub(crate) fn com_relogio(mut self, relogio: impl Fn() -> f64 + Send + 'static) -> Self {
        self.relogio = Box::new(relogio);
        self
    }

    /// Conteúdo inteiro, ordenado, para os testes conferirem exatamente o
    /// que foi gravado: `(origem, nup, id)` e
    /// `(origem, geracao, unidade, acao, objeto, url)`.
    #[cfg(test)]
    pub(crate) fn conteudo(&self) -> (Vec<[String; 3]>, Vec<[String; 6]>) {
        self.executar((Vec::new(), Vec::new()), |banco, _| {
            let mut consulta = banco.prepare(
                "SELECT origem, nup, id_procedimento FROM processo ORDER BY origem, nup",
            )?;
            let processos = consulta
                .query_map([], |l| Ok([l.get(0)?, l.get(1)?, l.get(2)?]))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            let mut consulta = banco.prepare(
                "SELECT origem, geracao_sessao, unidade, acao, objeto, url FROM link_assinado \
                 ORDER BY origem, geracao_sessao, unidade, acao, objeto",
            )?;
            let links = consulta
                .query_map([], |l| {
                    Ok([
                        l.get(0)?,
                        l.get(1)?,
                        l.get(2)?,
                        l.get(3)?,
                        l.get(4)?,
                        l.get(5)?,
                    ])
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok((processos, links))
        })
    }

    /// A tabela `documento` inteira, ordenada: `(origem, número, processo,
    /// documento)`.
    #[cfg(test)]
    pub(crate) fn documentos(&self) -> Vec<[String; 4]> {
        self.executar(Vec::new(), |banco, _| {
            let mut consulta = banco.prepare(
                "SELECT origem, numero_sei, id_procedimento, id_documento FROM documento \
                 ORDER BY origem, numero_sei",
            )?;
            consulta
                .query_map([], |l| Ok([l.get(0)?, l.get(1)?, l.get(2)?, l.get(3)?]))?
                .collect()
        })
    }

    /// `false` depois da primeira falha do banco (ou se nasceu desligado).
    pub(crate) fn ligado(&self) -> bool {
        matches!(
            &*self.disponibilidade.borrow(),
            DisponibilidadeDoIndice::AguardandoAbertura(_) | DisponibilidadeDoIndice::Pronto(_)
        )
    }

    /// Roda `operacao` numa transação minúscula; qualquer falha do banco
    /// desliga o índice, guarda a causa em `falhas` e devolve `padrao`. Nunca
    /// atravessa HTTP: o chamador consulta, faz a requisição e só depois
    /// registra.
    fn executar<T>(
        &self,
        padrao: T,
        operacao: impl FnOnce(&rusqlite::Transaction<'_>, f64) -> rusqlite::Result<T>,
    ) -> T {
        self.em_transacao(padrao, rusqlite::TransactionBehavior::Immediate, operacao)
    }

    /// Lê um estado consistente do WAL sem pedir a reserva de um escritor.
    fn consultar<T>(
        &self,
        padrao: T,
        consulta: impl FnOnce(&rusqlite::Transaction<'_>, f64) -> rusqlite::Result<T>,
    ) -> T {
        self.em_transacao(padrao, rusqlite::TransactionBehavior::Deferred, consulta)
    }

    fn em_transacao<T>(
        &self,
        padrao: T,
        modo: rusqlite::TransactionBehavior,
        operacao: impl FnOnce(&rusqlite::Transaction<'_>, f64) -> rusqlite::Result<T>,
    ) -> T {
        let (conexao, caminho_preparado) = {
            let disponibilidade = self.disponibilidade.borrow();
            match &*disponibilidade {
                DisponibilidadeDoIndice::DesligadoPorConfiguracao
                | DisponibilidadeDoIndice::FalhaTerminal => return padrao,
                DisponibilidadeDoIndice::AguardandoAbertura(caminho) => {
                    (abertura::conectar(caminho, true), Some(caminho.clone()))
                }
                DisponibilidadeDoIndice::Pronto(caminho) => {
                    (abertura::conectar(caminho, false), None)
                }
            }
        };
        let resultado = conexao.and_then(|mut conexao| {
            if let Some(caminho) = caminho_preparado {
                *self.disponibilidade.borrow_mut() = DisponibilidadeDoIndice::Pronto(caminho);
            }
            let transacao = conexao
                .transaction_with_behavior(modo)
                .map_err(EtapaSqlite::IniciarTransacao.falha())?;
            let valor = operacao(&transacao, (self.relogio)())
                .map_err(EtapaSqlite::ExecutarOperacao.falha())?;
            transacao
                .commit()
                .map_err(EtapaSqlite::ConfirmarTransacao.falha())?;
            Ok(valor)
        });
        // O índice é cache: a falha desliga-o e o comando segue com `padrao`;
        // a causa vai para os avisos da saída.
        resultado.unwrap_or_else(|erro| {
            *self.disponibilidade.borrow_mut() = DisponibilidadeDoIndice::FalhaTerminal;
            self.anotar(FalhaDoIndice::Banco(erro));
            padrao
        })
    }
}

fn agora_do_sistema() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}
