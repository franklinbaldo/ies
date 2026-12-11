//! Relogin único depois de sessão vencida, só nos comandos de leitura
//! (contracts/cli/sessao-login.md, "Relogin único nas leituras"; decisão
//! em docs/decisoes/sessao-login/relogin-de-leitura.md). Só a falha
//! tipada de sessão encerrada dispara; antes de logar, sob o lock do
//! `ies login`, o retrato gravado é comparado com o usado na primeira
//! tentativa. A releitura confere a continuidade da conta no próprio retrato.
//! No máximo um relogin e uma releitura.
//! Escrita e prévia de escrita nunca chamam este módulo.
use super::{ErroLogin, PedidoDeLogin, TransporteDeLogin, fluxo};
use crate::configuracao::ArquivosDeAcesso;
use crate::indice_local::IndiceLocal;
use crate::transporte::sessao::continuidade::{com_continuidade, observar};
use std::path::Path;
use std::time::Duration;

/// A leitura recomeçou: `relogin` diz se ESTE processo logou (com a
/// geração já trocada por outro, `false`); `antes` conta os pedidos da
/// primeira tentativa e do login; `releitura`, os da segunda tentativa.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NotaDoRelogin {
    pub(crate) relogin: bool,
    pub(crate) antes: usize,
    pub(crate) releitura: usize,
}

impl NotaDoRelogin {
    /// Todos os pedidos do comando.
    pub(crate) fn total(self) -> usize {
        self.antes.saturating_add(self.releitura)
    }
}

/// A falha da leitura (com a nota, se ela recomeçou) ou a do relogin.
#[derive(Debug)]
pub(crate) enum FalhaDaLeitura<E> {
    Leitura {
        erro: E,
        nota: Option<NotaDoRelogin>,
    },
    Relogin(ErroLogin),
}

/// O que o relogin precisa: arquivos da sessão, o caminho das credenciais
/// (`None` ou arquivo ausente: comportamento sem relogin), a unidade
/// pedida, a espera do lock e o índice para colher o Controle do login.
pub(crate) struct ContextoDoRelogin<'a> {
    pub(crate) arquivos: &'a ArquivosDeAcesso,
    pub(crate) credenciais: Option<&'a Path>,
    pub(crate) unidade_esperada: Option<&'a str>,
    pub(crate) espera_do_lock: Duration,
    pub(crate) indice: &'a IndiceLocal,
}

/// Credenciais presentes: o caminho existe (link simbólico e permissões
/// ficam com a leitura do login, que os recusa tipados).
fn credenciais_presentes(caminho: Option<&Path>) -> Option<&Path> {
    caminho.filter(|c| std::fs::symlink_metadata(c).is_ok())
}

/// Lê; se a falha é a de sessão encerrada e há credenciais, reloga (ou
/// aproveita a geração nova) e lê de novo, uma única vez. `medidor` é o
/// total de pedidos já feitos pelo processo (todos os transportes).
pub(crate) fn ler_com_relogin<T, E, L: TransporteDeLogin>(
    contexto: &ContextoDoRelogin<'_>,
    transporte: &mut L,
    medidor: &dyn Fn() -> usize,
    sessao_encerrada: impl Fn(&E) -> bool,
    ler: impl FnMut() -> Result<T, E>,
    usar_unidade_do_login: impl FnOnce(String) -> Option<T>,
) -> Result<(T, Option<NotaDoRelogin>), FalhaDaLeitura<E>> {
    ler_com_relogin_com_oferta(
        contexto,
        transporte,
        medidor,
        sessao_encerrada,
        ler,
        |resultado| match resultado {
            fluxo::Relogado::LoginRealizado { unidade, .. } => {
                usar_unidade_do_login(unidade).map(Ok)
            }
            fluxo::Relogado::GeracaoJaTrocada => None,
        },
    )
}

pub(crate) fn ler_com_relogin_com_oferta<T, E, L: TransporteDeLogin>(
    contexto: &ContextoDoRelogin<'_>,
    transporte: &mut L,
    medidor: &dyn Fn() -> usize,
    sessao_encerrada: impl Fn(&E) -> bool,
    mut ler: impl FnMut() -> Result<T, E>,
    usar_oferta_do_login: impl FnOnce(fluxo::Relogado) -> Option<Result<T, E>>,
) -> Result<(T, Option<NotaDoRelogin>), FalhaDaLeitura<E>> {
    let inicio = medidor();
    let (primeira, inicial) = observar(contexto.arquivos, &mut ler);
    let erro = match primeira {
        Ok(valor) => return Ok((valor, None)),
        Err(erro) => erro,
    };
    let credenciais = credenciais_presentes(contexto.credenciais);
    // Só o fato tipado `erro_publico::SessaoEncerrada` na cadeia `source()` dispara; nenhum outro
    // (403, WAF, 3xx, transporte, tela inesperada) reloga.
    if !sessao_encerrada(&erro) || credenciais.is_none() {
        return Err(FalhaDaLeitura::Leitura { erro, nota: None });
    }
    let Some(inicial) = inicial else {
        return Err(FalhaDaLeitura::Leitura { erro, nota: None });
    };
    let pedido = PedidoDeLogin {
        arquivos: contexto.arquivos,
        credenciais,
        forcar: true,
        unidade_esperada: contexto.unidade_esperada,
        espera_do_lock: contexto.espera_do_lock,
    };
    let (relogado, prova) = fluxo::relogar(&pedido, inicial, contexto.indice, transporte)
        .map_err(FalhaDaLeitura::Relogin)?;
    let meio = medidor();
    let mut nota = NotaDoRelogin {
        relogin: matches!(relogado, fluxo::Relogado::LoginRealizado { .. }),
        antes: meio.saturating_sub(inicio),
        releitura: 0,
    };
    let segunda = com_continuidade(contexto.arquivos, prova, || {
        usar_oferta_do_login(relogado).unwrap_or_else(ler)
    });
    nota.releitura = medidor().saturating_sub(meio);
    match segunda {
        Ok(valor) => Ok((valor, Some(nota))),
        Err(erro) => Err(FalhaDaLeitura::Leitura {
            erro,
            nota: Some(nota),
        }),
    }
}
