//! Argumentos e domínios de entrada da CLI. A execução fica no ponto de entrada.
use crate::{
    Bloco, DocumentoAcao, MarcadorArgs, Processo, Unidade, base_conhecimento_cli, cadastro_cli,
    catalogo_buscar_cli, cli_unidade_aux, credenciais_cli, grupo_envio_cli, grupos_bloco_cli,
    unidade_grupos_contatos, unidade_textos_padrao, usuario_cli, wizard_cli,
};
use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(name = "ies", version, about = "CLI Rust de domínio para o SEI")]
pub(crate) struct Cli {
    #[arg(long, global = true, help = "Devolve modelos em JSON")]
    pub(crate) json: bool,
    #[arg(long, global = true, help = "Unidade de trabalho do SEI")]
    pub(crate) unidade: Option<String>,
    #[command(subcommand)]
    pub(crate) command: Domain,
}

#[derive(Debug, Subcommand)]
pub(crate) enum Domain {
    /// Pesquisa e lê artigos da Base de Conhecimento
    BaseConhecimento(base_conhecimento_cli::Args),
    /// Consulta um texto padrão cadastrado na unidade ativa
    TextoPadrao(unidade_textos_padrao::TextoPadraoArgs),
    /// Lista opções de cadastro oferecidas pelo SEI.
    Cadastro(cadastro_cli::Cadastro),
    /// Consulta sugestões de assunto da pesquisa do SEI
    Assunto(catalogo_buscar_cli::ArgsDoCatalogo),
    /// Consulta sugestões de contato da pesquisa do SEI
    Contato(catalogo_buscar_cli::ArgsDoCatalogo),
    /// Mostra um processo pelo NUP ou executa uma operação nele
    Processo(Processo),
    /// Mostra documentos pelo número SEI ou executa uma operação
    Documento(Documento),
    /// Consulta coleções da unidade
    Unidade(Unidade),
    /// Consulta dados publicados para o usuário da sessão
    Usuario(usuario_cli::UsuarioArgs),
    /// Inspeciona a localização do índice SQLite local, sem rede
    Indice(Indice),
    /// Opera blocos de assinatura, internos e de reunião
    Bloco(Bloco),
    /// Consulta grupos de envio da unidade ativa
    GrupoEnvio(grupo_envio_cli::GrupoEnvio),
    /// Consulta e gerencia grupos de blocos da unidade
    GrupoBloco(grupos_bloco_cli::GrupoBloco),
    /// Consulta um grupo de e-mail da unidade ativa
    GrupoEmail(cli_unidade_aux::GrupoEmail),
    /// Consulta um grupo de contatos da unidade ativa
    GrupoContato(unidade_grupos_contatos::GrupoContato),
    /// Opera o catálogo de grupos de Acompanhamento Especial
    GrupoAcompanhamento(cli_unidade_aux::GrupoAcompanhamento),
    /// Opera o catálogo de grupos de favoritos da unidade ativa
    GrupoFavorito(crate::favoritos::cli::GrupoFavorito),
    /// Gerencia os favoritos da unidade ativa
    Favorito(crate::favoritos::cli::Favorito),
    /// Consulta o catálogo de marcadores da unidade
    Marcador(MarcadorArgs),
    /// Diagnostica os arquivos locais ou consulta o Controle do SEI
    Status(StatusArgs),
    /// Grava os caminhos de acesso ao SEI no perfil local
    Setup(SetupArgs),
    /// Autentica na instalação configurada e grava a sessão nos arquivos privados
    ///
    /// Credenciais só no arquivo privado 0600 de `IES_CREDENCIAIS_FILE`, com as
    /// linhas usuario=, senha= e orgao= (a sigla mostrada no selOrgao); sem a
    /// linha senha=, a senha vem do cofre do sistema (`ies credenciais`). Sem
    /// --forcar, confere antes a sessão gravada com um GET e não loga se ela
    /// valer.
    Login(LoginArgs),
    /// Guarda, confere ou apaga a senha do login no cofre do sistema operacional
    ///
    /// Uma entrada por instalação e usuário (serviço `ies:<host>`). A senha é
    /// digitada sem eco, nunca por argumento.
    Credenciais(credenciais_cli::CredenciaisArgs),
    /// Assistente interativo que cria um perfil local em ~/.ies/<perfil>, sem rede
    ///
    /// Grava origem, sessão vazia, credenciais sem senha e a configuração do
    /// `ies setup`; a senha vai para o cofre do sistema operacional.
    Wizard(wizard_cli::WizardArgs),
    /// Lista os comandos disponíveis e a versão da CLI
    Esquema,
}

#[derive(Debug, Args)]
pub(crate) struct Documento {
    /// Números dos documentos SEI
    #[arg(num_args = 0.., value_parser = crate::documento::NumeroDocumento::novo)]
    pub(crate) numeros: Vec<crate::documento::NumeroDocumento>,
    /// Contexto de processo, quando conhecido
    #[arg(long, value_parser = crate::processo::NumeroProcesso::novo)]
    pub(crate) processo: Option<crate::processo::NumeroProcesso>,
    /// Solicita exatamente esta versão histórica (requer transporte autorizado)
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
    pub(crate) versao: Option<u32>,
    /// Interpreta HTML privado já capturado, sem rede ou confirmação de sessão
    #[arg(long = "html-privado", value_name = "ARQUIVO")]
    pub(crate) html_privado: Option<PathBuf>,
    /// Diretório onde os conteúdos serão salvos
    #[arg(long)]
    pub(crate) saida: Option<String>,
    /// Desativa a gravação automática do cache local de documentos
    #[arg(long)]
    pub(crate) sem_cache: bool,
    /// Oculta documentos não acessíveis
    #[arg(long)]
    pub(crate) ocultar_inacessiveis: bool,
    /// Inclui propriedades do cadastro
    #[arg(long)]
    pub(crate) com_propriedades: bool,
    #[command(subcommand)]
    pub(crate) acao: Option<DocumentoAcao>,
}

#[derive(Debug, Args)]
pub(crate) struct Indice {
    #[command(subcommand)]
    pub(crate) acao: Option<IndiceAcao>,
}

#[derive(Debug, Subcommand)]
pub(crate) enum IndiceAcao {
    /// Mostra o caminho configurado do SQLite; não abre o banco
    Caminho,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ModoStatus {
    ResumoLocal,
    VerificarArquivos,
    VerificarSessaoLocal,
    VerificarControleWeb,
}

#[derive(Debug, Args)]
pub(crate) struct StatusArgs {
    /// Confere apenas metadados dos arquivos privados, sem abrir conteúdos nem rede
    #[arg(long, conflicts_with = "verificar_sessao_local")]
    pub(crate) verificar_arquivos: bool,
    /// Confere URL, origem e cookie em arquivos privados, sem consultar SEI
    #[arg(long, conflicts_with = "verificar_arquivos")]
    pub(crate) verificar_sessao_local: bool,
    /// Consulta o Controle Web autenticado configurado: um GET com possíveis efeitos
    #[arg(long, conflicts_with_all = ["verificar_arquivos", "verificar_sessao_local"])]
    pub(crate) verificar_controle_web: bool,
}

impl StatusArgs {
    pub(crate) fn modo(&self) -> ModoStatus {
        if self.verificar_controle_web {
            ModoStatus::VerificarControleWeb
        } else if self.verificar_sessao_local {
            ModoStatus::VerificarSessaoLocal
        } else if self.verificar_arquivos {
            ModoStatus::VerificarArquivos
        } else {
            ModoStatus::ResumoLocal
        }
    }
}

/// Credenciais só por arquivo privado `0600` em `IES_CREDENCIAIS_FILE`.
#[derive(Debug, Args)]
pub(crate) struct LoginArgs {
    /// Faz novo login mesmo com a sessão gravada válida
    #[arg(long)]
    pub(crate) forcar: bool,
}

#[derive(Debug, Args)]
pub(crate) struct SetupArgs {
    #[arg(long = "config-file")]
    pub(crate) destino: PathBuf,
    #[arg(long = "url-controle-file")]
    pub(crate) url_controle: PathBuf,
    #[arg(long = "cookie-file")]
    pub(crate) cookie: PathBuf,
    #[arg(long = "origem-file")]
    pub(crate) origem: PathBuf,
}
