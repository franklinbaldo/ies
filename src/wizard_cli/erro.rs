//! Erros tipados do `ies wizard` com mensagens explicativas em português.
//! Nenhuma variante carrega a senha.
use crate::arquivo_privado::FalhaDaGravacao;
use crate::cofre::{self, ErroCofre};
use crate::configuracao::ErroGravacaoDaConfiguracao;
use crate::credenciais_cli::ErroCredenciais;
use std::io;

/// Por que o assistente parou. Nenhuma variante carrega a senha.
#[derive(Debug, thiserror::Error)]
pub(crate) enum ErroWizard {
    /// Sem pasta pessoal absoluta (`HOME`; `USERPROFILE` no Windows).
    #[error("pasta pessoal do usuário não encontrada (HOME / USERPROFILE ausente)")]
    PastaPessoalDesconhecida,
    /// A entrada padrão acabou antes da resposta.
    #[error("entrada encerrada antes de concluir as perguntas do assistente")]
    EntradaEncerrada,
    #[error("não foi possível ler a resposta do terminal: {0}")]
    EntradaIlegivel(#[source] io::Error),
    /// A opção não é um número da lista nem uma URL válida.
    #[error("opção inválida; escolha um número da lista ou cole a URL HTTPS da instalação")]
    OpcaoInvalida,
    /// A URL não é a base HTTPS de uma instalação (como no arquivo de origem).
    #[error(
        "URL da instalação não reconhecida; informe um endereço HTTPS válido (ex.: https://sei.exemplo.gov.br/sei)"
    )]
    OrigemNaoReconhecida,
    #[error("o usuário não pode ser vazio")]
    UsuarioVazio,
    #[error("o órgão não pode ser vazio")]
    OrgaoVazio,
    /// O perfil não é um único nome de pasta (sem `/`, `\`, `.`, `..` ou
    /// caminho absoluto).
    #[error("nome de perfil inválido; use apenas um nome de pasta, sem '/', '\\', '.' ou '..'")]
    PerfilInvalido,
    /// `~/.ies/<perfil>` já existe: o assistente não sobrescreve.
    #[error("o perfil já existe em ~/.ies; informe outro nome com --perfil")]
    PerfilJaExiste,
    /// A chave (instalação, usuário) já é usada com outra senha.
    #[error(
        "já existe outra senha salva no cofre para este host e usuário; confirme a substituição no assistente ou gerencie com `ies credenciais`"
    )]
    CredencialCompartilhada,
    /// A gravação falhou e a compensação do cofre ou da pasta também falhou.
    #[error("falha ao gravar o perfil ({original}) e a recuperação automática ficou incompleta")]
    RecuperacaoIncompleta {
        original: Box<ErroWizard>,
        cofre: Option<ErroCofre>,
        pasta: Option<io::ErrorKind>,
    },
    /// A pasta do perfil não pôde ser consultada (o motivo do sistema).
    #[error("não foi possível consultar a pasta do perfil ({0:?})")]
    PerfilNaoConsultado(io::ErrorKind),
    #[error("erro ao ler a senha: {0}")]
    Senha(#[from] ErroCredenciais),
    #[error("erro ao acessar o cofre do sistema: {0}")]
    Cofre(#[from] ErroCofre),
    #[error("erro ao travar a edição do cofre: {0}")]
    EdicaoDoCofre(#[from] cofre::ErroEdicaoDoCofre),
    #[error("erro ao gravar os arquivos do perfil: {0}")]
    Gravacao(#[from] FalhaDaGravacao),
    #[error("erro ao gravar o arquivo de configuração: {0}")]
    Configuracao(#[from] ErroGravacaoDaConfiguracao),
}
