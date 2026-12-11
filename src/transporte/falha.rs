//! Falhas tipadas do transporte Web: um erro por fato
//! (docs/erros-tipados.md). Contrato: contracts/cli.md.
use crate::arquivo_privado::ErroArquivoPrivado;

/// Status de uma recusa HTTP e o texto que o SEI enviou junto, já saneado
/// (`corpo_de_recusa`).
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("HTTP {status}")]
pub struct StatusHttpRecusado {
    pub status: u16,
    /// `None` em 3xx (corpo não lido) ou quando o corpo não rendeu texto.
    pub mensagem_do_servidor: Option<String>,
}

impl StatusHttpRecusado {
    pub(crate) fn sem_mensagem(status: u16) -> Self {
        Self {
            status,
            mensagem_do_servidor: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{self:?}")]
pub enum FalhaTransporte {
    OrigemNaoAutorizada,
    /// URL assinada inválida: falha da validação do transporte.
    UrlInvalida,
    /// Cookie local fora do formato permitido.
    CookieInvalido,
    /// A resposta não declarou o Content-Type HTML esperado.
    TipoDeConteudoNaoHtml,
    /// A consulta AJAX não declarou `application/xml` nem `text/xml`.
    TipoDeConteudoNaoXml,
    /// O arquivo da URL assinada do Controle não foi lido.
    UrlDoControleIlegivel(#[source] ErroArquivoPrivado),
    /// O arquivo da origem autorizada não foi lido.
    OrigemIlegivel(#[source] ErroArquivoPrivado),
    /// O arquivo do cookie da sessão não foi lido.
    CookieDaSessaoIlegivel(#[source] ErroArquivoPrivado),
    /// O marcador `.geracao` existe e não foi lido.
    MarcadorDaSessaoIlegivel(#[source] ErroArquivoPrivado),
    /// O marcador `.geracao` mudou (ou não confere com URL e cookie) nas
    /// duas leituras locais da sessão: outro processo gravou no meio.
    SessaoTrocadaDuranteALeitura,
    /// Login ou troca mantém a trava exclusiva da sessão local.
    #[error("AtualizacaoDaSessaoEmAndamento. Aguarde o outro comando e tente novamente.")]
    AtualizacaoDaSessaoEmAndamento,
    /// Outro comando mantém a trava necessária para mudar o estado do Controle.
    #[error("ControleEmUsoPorOutroComando. Aguarde o outro comando e tente novamente.")]
    ControleEmUsoPorOutroComando,
    /// Não foi possível conferir a trava existente da sessão.
    TravaDaSessaoIlegivel(#[source] ErroArquivoPrivado),
    /// O retrato já não comprova a continuidade da conta da primeira leitura.
    ContinuidadeDaContaNaoConfirmada,
    /// Status HTTP diferente de 200, com o número e o texto do SEI.
    Status(#[source] StatusHttpRecusado),
    /// 403 com a página de bloqueio de segurança da instalação (WAF): a
    /// sessão não venceu; não há relogin nem nova tentativa.
    BloqueioDeSegurancaDaInstalacao(#[source] StatusHttpRecusado),
    /// 302 do GET do Controle cujo `Location` é a entrada do login da
    /// própria instalação: a sessão foi encerrada. Mesmo erro dos
    /// fluxos que veem o 302 para o login (entrada por id, link guardado).
    ControleRedirecionadoParaOLogin(#[source] StatusHttpRecusado),
    /// Corpo que não decodifica no charset declarado (ou UTF-8).
    CorpoNaoDecodificavelNoCharsetDeclarado(#[source] super::corpo::ErroCorpoHttp),
    PaginaDeLoginRecebidaNoControle,
    RespostaExcessiva,
    Rede,
    /// O proxy do ambiente (`HTTPS_PROXY`) é inválido ou recusou o túnel.
    Proxy,
}

impl FalhaTransporte {
    /// A sessão do SEI acabou (decide o relogin único): por `match` no tipo, sem
    /// percorrer a cadeia `source()`.
    pub(crate) fn sessao_encerrada(&self) -> bool {
        match self {
            Self::ControleRedirecionadoParaOLogin(_) | Self::PaginaDeLoginRecebidaNoControle => {
                true
            }
            Self::OrigemNaoAutorizada
            | Self::UrlInvalida
            | Self::CookieInvalido
            | Self::TipoDeConteudoNaoHtml
            | Self::TipoDeConteudoNaoXml
            | Self::UrlDoControleIlegivel(_)
            | Self::OrigemIlegivel(_)
            | Self::CookieDaSessaoIlegivel(_)
            | Self::MarcadorDaSessaoIlegivel(_)
            | Self::SessaoTrocadaDuranteALeitura
            | Self::AtualizacaoDaSessaoEmAndamento
            | Self::ControleEmUsoPorOutroComando
            | Self::TravaDaSessaoIlegivel(_)
            | Self::ContinuidadeDaContaNaoConfirmada
            | Self::Status(_)
            | Self::BloqueioDeSegurancaDaInstalacao(_)
            | Self::CorpoNaoDecodificavelNoCharsetDeclarado(_)
            | Self::RespostaExcessiva
            | Self::Rede
            | Self::Proxy => false,
        }
    }
}

impl FalhaTransporte {
    /// Status e mensagem do SEI, só nas recusas por status HTTP.
    pub fn status_http(&self) -> Option<&StatusHttpRecusado> {
        match self {
            Self::Status(recusa)
            | Self::BloqueioDeSegurancaDaInstalacao(recusa)
            | Self::ControleRedirecionadoParaOLogin(recusa) => Some(recusa),
            Self::OrigemNaoAutorizada
            | Self::UrlInvalida
            | Self::CookieInvalido
            | Self::TipoDeConteudoNaoHtml
            | Self::TipoDeConteudoNaoXml
            | Self::UrlDoControleIlegivel(_)
            | Self::OrigemIlegivel(_)
            | Self::CookieDaSessaoIlegivel(_)
            | Self::MarcadorDaSessaoIlegivel(_)
            | Self::SessaoTrocadaDuranteALeitura
            | Self::AtualizacaoDaSessaoEmAndamento
            | Self::ControleEmUsoPorOutroComando
            | Self::TravaDaSessaoIlegivel(_)
            | Self::ContinuidadeDaContaNaoConfirmada
            | Self::CorpoNaoDecodificavelNoCharsetDeclarado(_)
            | Self::PaginaDeLoginRecebidaNoControle
            | Self::RespostaExcessiva
            | Self::Rede
            | Self::Proxy => None,
        }
    }
}

/// O fato de domínio que uma falha estabelece sobre a resposta lida, para
/// quem a traduz no erro da própria operação.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FatoDaResposta {
    /// O corpo passou do limite de leitura.
    CorpoAcimaDoLimite,
    /// A tela de login veio no lugar da resposta pedida.
    TelaDeLoginNoLugarDaResposta,
    /// A falha não estabelece fato sobre a resposta: segue como transporte.
    NenhumAlemDoTransporte,
}

impl FalhaTransporte {
    /// O único `match` sobre todas as falhas para quem lê uma resposta.
    pub(crate) fn fato_da_resposta(&self) -> FatoDaResposta {
        match self {
            Self::RespostaExcessiva => FatoDaResposta::CorpoAcimaDoLimite,
            Self::PaginaDeLoginRecebidaNoControle => FatoDaResposta::TelaDeLoginNoLugarDaResposta,
            Self::OrigemNaoAutorizada
            | Self::UrlInvalida
            | Self::CookieInvalido
            | Self::TipoDeConteudoNaoHtml
            | Self::TipoDeConteudoNaoXml
            | Self::UrlDoControleIlegivel(_)
            | Self::OrigemIlegivel(_)
            | Self::CookieDaSessaoIlegivel(_)
            | Self::MarcadorDaSessaoIlegivel(_)
            | Self::SessaoTrocadaDuranteALeitura
            | Self::AtualizacaoDaSessaoEmAndamento
            | Self::ControleEmUsoPorOutroComando
            | Self::TravaDaSessaoIlegivel(_)
            | Self::ContinuidadeDaContaNaoConfirmada
            | Self::Status(_)
            | Self::BloqueioDeSegurancaDaInstalacao(_)
            | Self::ControleRedirecionadoParaOLogin(_)
            | Self::CorpoNaoDecodificavelNoCharsetDeclarado(_)
            | Self::Rede
            | Self::Proxy => FatoDaResposta::NenhumAlemDoTransporte,
        }
    }
}
