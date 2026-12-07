mod acao_do_sei;
mod anexo_documento;
mod arquivo_caixa;
mod arquivo_copia;
mod arquivo_privado;
mod arquivo_texto_documento;
mod arvore_processo;
mod bloco;
mod bloco_cli;
mod bloco_detalhe;
mod bloco_estado;
mod bloco_incluir;
mod bloco_incluir_cli;
mod cache_documento;
mod cadastro_cli;
mod caixa;
mod caixa_detalhada;
#[cfg(test)]
mod cassette;
mod catalogo_buscar_cli;
mod ciencia;
mod ciencia_cli;
mod ciencia_documento_cli;
mod classe_link_processo;
mod cli_bloco;
mod cli_documento;
mod cli_marcador;
mod cli_processo;
mod cli_unidade_aux;
mod cli_unidade_tipos;
mod cofre;
mod colheita_do_controle;
mod configuracao;
mod consulta_do_controlador;
mod controle_contexto;
mod controle_reconhecido;
mod copia_documento;
mod copia_listagem;
mod credenciais_cli;
mod documento;
mod documento_assinar;
mod documento_assinar_cli;
mod documento_assinaturas_externas;
mod documento_buscar_cli;
mod documento_cancelar;
mod documento_cancelar_cli;
mod documento_comentarios;
mod documento_criar;
mod documento_criar_cli;
mod documento_email;
mod documento_externo_incluir;
mod documento_externo_incluir_cli;
mod documento_html_privado_cli;
mod documento_mover;
mod documento_mover_cli;
mod documento_obter_cli;
mod documento_publicacoes;
mod documento_referencias;
mod documento_salvar_cli;
mod documento_versao_cli;
mod documento_versoes;
mod documento_web;
mod dominio;
mod erro_publico;
mod erro_web;
mod esquema_cli;
mod formulario_web;
mod foto_documento;
mod grupo_envio_cli;
mod grupos_bloco_cli;
mod historico;
mod historico_processo;
mod indice_caminho_cli;
mod indice_local;
mod instalacao;
mod legenda;
mod marcadores_processo;
mod marcadores_unidade;
mod marcadores_unidade_cli;
mod mime_web;
mod nivel_de_detalhe;
mod origem_de_treinamento;
mod pagina_do_controle;
mod paginacao_controle;
mod paginas;
mod pesquisa_web;
mod pesquisas_salvas;
mod processo;
mod processo_acessos_externos;
mod processo_acompanhar;
mod processo_acompanhar_cli;
mod processo_andamento_registrar;
mod processo_andamento_registrar_cli;
mod processo_anexar;
mod processo_anexar_cli;
mod processo_anotar;
mod processo_anotar_cli;
mod processo_atribuir;
mod processo_atribuir_cli;
mod processo_buscar_cli;
pub mod processo_comentar;
mod processo_comentar_cli;
mod processo_comentar_web;
pub mod processo_comentarios;
mod processo_comentarios_cli;
mod processo_comentarios_web;
mod processo_concluir;
mod processo_concluir_cli;
#[path = "processo_criar/cadastro.rs"]
mod processo_criar_cadastro;
mod processo_criar_cli;
#[path = "processo_criar/fluxo.rs"]
mod processo_criar_fluxo;
#[path = "processo_criar/hipotese.rs"]
mod processo_criar_hipotese;
#[path = "processo_criar/interessados.rs"]
mod processo_criar_interessados;
#[path = "processo_criar/lista.rs"]
mod processo_criar_lista;
#[path = "processo_criar/menu.rs"]
mod processo_criar_menu;
mod processo_duplicar;
mod processo_email;
mod processo_enviar;
mod processo_enviar_cli;
mod processo_exportar;
mod processo_marcar;
mod processo_marcar_cli;
mod processo_obter;
mod processo_obter_cli;
mod processo_pontos_de_controle;
mod processo_prazo;
mod processo_prazo_cli;
mod processo_reabrir;
mod processo_reabrir_cli;
mod processo_relacionar;
mod processo_relacionar_cli;
mod processo_sobrestar;
mod processo_sobrestar_cli;
mod propriedades_documento;
mod propriedades_processo;
mod relogin_cli;
mod resposta_ajax;
mod rodape_do_documento;
mod saida;
mod sessao_login;
mod sessao_login_cli;
mod setup_cli;
mod status_cli;
mod status_web;
mod tela_html;
mod tela_login;
mod transporte;
mod unidade_acervo;
mod unidade_atual_cli;
mod unidade_categoria;
mod unidade_colunas_cli;
mod unidade_colunas_definir_cli;
mod unidade_grupos_contatos;
mod unidade_indice_cli;
mod unidade_lista_cli;
mod unidade_lixeira;
mod unidade_lupa;
mod unidade_painel;
mod unidade_pesquisar_cli;
mod unidade_retornos;
mod unidade_retornos_cli;
mod unidade_retornos_web;
mod unidade_sobrestados;
mod unidade_textos_padrao;
mod unidade_trocar;
mod unidade_trocar_cli;
mod url_observada;
mod uso_invalido;
mod usuario_cli;
mod visao_do_controle;
mod wizard_cli;

use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;

pub(crate) use cli_bloco::{Bloco, BlocoAcao};
pub(crate) use cli_documento::DocumentoAcao;
use cli_marcador::{MarcadorAcao, MarcadorArgs};
pub(crate) use cli_processo::{Processo, ProcessoAcao};
pub(crate) use cli_unidade_tipos::{ListaDaUnidade, Unidade, UnidadeAcao};

pub(crate) const MAX_HTML_BYTES: usize = 8_000_000;

#[derive(Debug, Parser)]
#[command(name = "ies", version, about = "CLI Rust de domínio para o SEI")]
struct Cli {
    #[arg(long, global = true, help = "Devolve modelos em JSON")]
    json: bool,
    #[arg(long, global = true, help = "Unidade de trabalho do SEI")]
    unidade: Option<String>,
    #[command(subcommand)]
    command: Domain,
}

#[derive(Debug, Subcommand)]
enum Domain {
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
    /// Leitura de blocos de assinatura, internos e de reunião
    Bloco(Bloco),
    /// Consulta grupos de envio da unidade ativa
    GrupoEnvio(grupo_envio_cli::GrupoEnvio),
    /// Cadastra grupos de blocos na bancada sintética
    GrupoBloco(grupos_bloco_cli::GrupoBloco),
    /// Consulta um grupo de e-mail da unidade ativa
    GrupoEmail(cli_unidade_aux::GrupoEmail),
    /// Consulta um grupo de contatos da unidade ativa
    GrupoContato(unidade_grupos_contatos::GrupoContato),
    /// Opera o catálogo de grupos de Acompanhamento Especial
    GrupoAcompanhamento(cli_unidade_aux::GrupoAcompanhamento),
    /// Consulta o catálogo de marcadores da unidade
    Marcador(MarcadorArgs),
    /// Diagnóstico da conexão (ainda não implementado)
    Status(StatusArgs),
    /// Configura a conexão (ainda não implementado)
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
    /// Mostra o contrato de saída (ainda não implementado)
    Esquema,
}

#[derive(Debug, Args)]
struct Documento {
    /// Números dos documentos SEI
    #[arg(num_args = 0.., value_parser = crate::documento::NumeroDocumento::novo)]
    numeros: Vec<crate::documento::NumeroDocumento>,
    /// Contexto de processo, quando conhecido
    #[arg(long, value_parser = crate::processo::NumeroProcesso::novo)]
    processo: Option<crate::processo::NumeroProcesso>,
    /// Solicita exatamente esta versão histórica (requer transporte autorizado)
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
    versao: Option<u32>,
    /// Interpreta HTML privado já capturado, sem rede ou confirmação de sessão
    #[arg(long = "html-privado", value_name = "ARQUIVO")]
    html_privado: Option<PathBuf>,
    /// Diretório onde os conteúdos serão salvos
    #[arg(long)]
    saida: Option<String>,
    /// Desativa a gravação automática do cache local de documentos
    #[arg(long)]
    sem_cache: bool,
    /// Oculta documentos não acessíveis
    #[arg(long)]
    ocultar_inacessiveis: bool,
    /// Inclui propriedades do cadastro
    #[arg(long)]
    com_propriedades: bool,
    #[command(subcommand)]
    acao: Option<DocumentoAcao>,
}

#[derive(Debug, Args)]
struct Indice {
    #[command(subcommand)]
    acao: Option<IndiceAcao>,
}

#[derive(Debug, Subcommand)]
enum IndiceAcao {
    /// Mostra o caminho configurado do SQLite; não abre o banco
    Caminho,
}

#[derive(Debug, Args)]
struct StatusArgs {
    /// Confere apenas metadados dos arquivos privados, sem abrir conteúdos nem rede
    #[arg(long, conflicts_with = "verificar_sessao_local")]
    verificar_arquivos: bool,
    /// Confere URL, origem e cookie em arquivos privados, sem consultar SEI
    #[arg(long, conflicts_with = "verificar_arquivos")]
    verificar_sessao_local: bool,
    /// Consulta o Controle Web autenticado configurado: um GET com possíveis efeitos
    #[arg(long, conflicts_with_all = ["verificar_arquivos", "verificar_sessao_local"])]
    verificar_controle_web: bool,
}

/// Credenciais só por arquivo privado `0600` em `IES_CREDENCIAIS_FILE`.
#[derive(Debug, Args)]
struct LoginArgs {
    /// Faz novo login mesmo com a sessão gravada válida
    #[arg(long)]
    forcar: bool,
}

#[derive(Debug, Args)]
struct SetupArgs {
    #[arg(long = "config-file")]
    destino: PathBuf,
    #[arg(long = "url-controle-file")]
    url_controle: PathBuf,
    #[arg(long = "cookie-file")]
    cookie: PathBuf,
    #[arg(long = "origem-file")]
    origem: PathBuf,
}

/// Despacha os recortes de leitura e prévia já implementados, sem duplicar
/// verificações nem acessar serviços fora do comando explicitamente solicitado.
fn tentar_operacao_documento_ou_processo(cli: &Cli) -> Option<anyhow::Result<()>> {
    processo_criar_cli::tentar_criar(cli)
        .or_else(|| propriedades_processo::tentar_alterar(cli))
        .or_else(|| processo_comentarios_cli::tentar_ler(cli))
        .or_else(|| processo_acessos_externos::tentar_ler(cli))
        .or_else(|| processo_acessos_externos::cancelamento::tentar_cancelar(cli))
        .or_else(|| processo_pontos_de_controle::tentar_ler(cli))
        .or_else(|| processo_pontos_de_controle::alterar::tentar_alterar(cli))
        .or_else(|| processo_comentar_cli::tentar_comentar(cli))
        .or_else(|| processo_anotar_cli::tentar_anotar(cli))
        .or_else(|| processo_andamento_registrar_cli::tentar_registrar(cli))
        .or_else(|| processo_buscar_cli::tentar_buscar(cli))
        .or_else(|| documento_buscar_cli::tentar_buscar(cli))
        .or_else(|| documento_comentarios::tentar_listar(cli))
        .or_else(|| propriedades_documento::alterar::tentar_alterar(cli))
        .or_else(|| documento_comentarios::comentar::tentar_comentar(cli))
        .or_else(|| documento_html_privado_cli::tentar_ler(cli))
        .or_else(|| documento_salvar_cli::tentar_salvar_documento(cli))
        .or_else(|| documento_publicacoes::tentar_listar(cli))
        .or_else(|| documento_obter_cli::tentar_obter(cli))
        .or_else(|| processo_obter_cli::tentar_obter(cli))
        .or_else(|| processo_atribuir_cli::tentar_atribuir(cli))
        .or_else(|| processo_marcar_cli::tentar_marcar(cli))
        .or_else(|| processo_concluir_cli::tentar_concluir(cli))
        .or_else(|| processo_acompanhar_cli::tentar_acompanhar(cli))
        .or_else(|| processo_reabrir_cli::tentar_reabrir(cli))
        .or_else(|| processo_prazo_cli::tentar_prazo(cli))
        .or_else(|| ciencia_cli::tentar_ciente(cli))
        .or_else(|| ciencia_documento_cli::tentar_ciente_documento(cli))
        .or_else(|| processo_anexar_cli::tentar_anexar(cli))
        .or_else(|| processo_exportar::tentar_exportar(cli))
        .or_else(|| processo_duplicar::tentar_duplicar(cli))
        .or_else(|| processo_sobrestar_cli::tentar_operar(cli))
        .or_else(|| documento_assinar_cli::tentar_assinar(cli))
        .or_else(|| documento_assinaturas_externas::tentar_listar(cli))
        .or_else(|| documento_cancelar_cli::tentar_cancelar(cli))
        .or_else(|| documento_email::tentar_enviar(cli))
        .or_else(|| processo_email::tentar_enviar(cli))
        .or_else(|| documento_mover_cli::tentar_mover(cli))
        .or_else(|| documento_criar_cli::tentar_criar(cli))
        .or_else(|| documento_externo_incluir_cli::tentar_incluir(cli))
        .or_else(|| processo_enviar_cli::tentar_enviar(cli))
        .or_else(|| processo_relacionar_cli::tentar_relacionar(cli))
}

fn executar_marcador(cli: &Cli, args: &MarcadorArgs) -> anyhow::Result<()> {
    match &args.acao {
        Some(MarcadorAcao::Criar {
            nome,
            cor,
            descricao,
            confirmar,
        }) => marcadores_unidade_cli::criar(
            cli.unidade.as_deref(),
            cli.json,
            nome,
            cor,
            descricao,
            *confirmar,
        ),
        Some(MarcadorAcao::Alterar {
            id,
            nome,
            cor,
            descricao,
            confirmar,
        }) => marcadores_unidade_cli::alterar_confirmado::executar(
            &marcadores_unidade_cli::alterar_confirmado::Pedido {
                unidade: cli.unidade.as_deref(),
                id,
                nome: nome.as_deref(),
                cor: cor.as_deref(),
                descricao: descricao.as_deref(),
                confirmar: *confirmar,
            },
            cli.json,
        ),
        Some(MarcadorAcao::Desativar { id, confirmar }) => {
            marcadores_unidade_cli::estado_confirmado::executar(
                cli.unidade.as_deref(),
                cli.json,
                id,
                false,
                *confirmar,
            )
        }
        Some(MarcadorAcao::Reativar { id, confirmar }) => {
            marcadores_unidade_cli::estado_confirmado::executar(
                cli.unidade.as_deref(),
                cli.json,
                id,
                true,
                *confirmar,
            )
        }
        Some(MarcadorAcao::Excluir { id, confirmar }) => {
            marcadores_unidade_cli::excluir_confirmado::executar(
                cli.unidade.as_deref(),
                cli.json,
                id,
                *confirmar,
            )
        }
        Some(MarcadorAcao::ListarProcessos {
            id,
            categoria,
            pagina,
        }) => marcadores_unidade_cli::listar_processos::executar(
            cli.unidade.as_deref(),
            cli.json,
            id,
            categoria.zip(*pagina).map(|(c, p)| (c.into(), p as usize)),
        ),
        Some(MarcadorAcao::Listar { inativos }) => {
            marcadores_unidade_cli::listar(cli.unidade.as_deref(), cli.json, *inativos)
        }
        None => {
            esquema_cli::show_noun_help("marcador");
            Ok(())
        }
    }
}

/// `ies unidade colunas`: leitura; com `--definir`, prévia ou escrita.
fn run(cli: &Cli) -> anyhow::Result<()> {
    if let Some(saida) = documento_referencias::tentar_inventariar(cli) {
        return saida;
    }
    if let Some(saida) = unidade_indice_cli::tentar_consulta_local(cli) {
        return saida;
    }
    if let Some(saida) = tentar_operacao_documento_ou_processo(cli) {
        return saida;
    }
    match &cli.command {
        Domain::Cadastro(args) => return cadastro_cli::executar(cli, args),
        Domain::Assunto(args) => {
            return catalogo_buscar_cli::executar(
                cli,
                args,
                pesquisa_web::fluxo::CatalogoDaPesquisa::Assunto,
            );
        }
        Domain::Contato(args) => {
            return catalogo_buscar_cli::executar(
                cli,
                args,
                pesquisa_web::fluxo::CatalogoDaPesquisa::Contato,
            );
        }
        Domain::Usuario(args) => return usuario_cli::executar(cli, args),
        Domain::Bloco(bloco) => return bloco_cli::executar(cli, bloco),
        Domain::GrupoAcompanhamento(grupo) => {
            return cli_unidade_aux::criar_grupo_acompanhamento(cli, grupo);
        }
        Domain::GrupoContato(grupo) => return unidade_grupos_contatos::obter(cli, grupo),
        Domain::GrupoEmail(grupo) => return cli_unidade_aux::obter_grupo_email(cli, grupo),
        Domain::GrupoEnvio(grupo) => return grupo_envio_cli::executar(cli, grupo),
        Domain::GrupoBloco(grupo) => return grupos_bloco_cli::criar(cli, grupo),
        Domain::TextoPadrao(args) => return unidade_textos_padrao::executar_texto(cli, args),
        Domain::Marcador(args) => return executar_marcador(cli, args),
        Domain::Credenciais(args) => return credenciais_cli::executar(args, cli.json),
        Domain::Wizard(args) => return wizard_cli::executar(args, cli.json),
        Domain::Esquema => {
            esquema_cli::mostrar_esquema(cli.json);
            return Ok(());
        }
        Domain::Setup(setup) => return setup_cli::executar_setup(setup, cli.json),
        Domain::Login(LoginArgs { forcar }) => {
            return sessao_login_cli::executar_login(cli.json, *forcar, cli.unidade.as_deref());
        }
        Domain::Status(args) => {
            return status_cli::mostrar_status(cli.json, args, cli.unidade.as_deref());
        }
        Domain::Unidade(Unidade { acao: Some(acao) }) => {
            return cli_unidade_aux::executar(cli, acao);
        }
        Domain::Processo(_) | Domain::Documento(_) | Domain::Unidade(_) | Domain::Indice(_) => {}
    }
    match &cli.command {
        Domain::Processo(Processo {
            numero: None,
            acao: None,
            ..
        }) => {
            esquema_cli::show_noun_help("processo");
            return Ok(());
        }
        Domain::Documento(Documento {
            numeros,
            acao: None,
            ..
        }) if numeros.is_empty() => {
            esquema_cli::show_noun_help("documento");
            return Ok(());
        }
        Domain::Indice(Indice { acao: None }) => {
            println!("ies indice caminho");
            return Ok(());
        }
        Domain::Unidade(Unidade { acao: None }) => {
            esquema_cli::show_noun_help("unidade");
            return Ok(());
        }
        Domain::Processo(_)
        | Domain::Documento(_)
        | Domain::Unidade(_)
        | Domain::Indice(_)
        | Domain::Cadastro(_)
        | Domain::Assunto(_)
        | Domain::Contato(_)
        | Domain::Usuario(_)
        | Domain::Bloco(_)
        | Domain::GrupoAcompanhamento(_)
        | Domain::GrupoContato(_)
        | Domain::GrupoEmail(_)
        | Domain::GrupoEnvio(_)
        | Domain::GrupoBloco(_)
        | Domain::TextoPadrao(_)
        | Domain::Marcador(_)
        | Domain::Status(_)
        | Domain::Setup(_)
        | Domain::Login(_)
        | Domain::Credenciais(_)
        | Domain::Wizard(_)
        | Domain::Esquema => {}
    }
    Err(ComandoSemImplementacaoNoSei(format!("{:?}", cli.command)).into())
}

/// O comando existe na superfície Clap, mas ainda não tem fluxo SEI.
#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
struct ComandoSemImplementacaoNoSei(String);

/// O erro que sobe é impresso pelo próprio Rust (`Error: …`, com o `Debug`
/// e a cadeia de causas) e sai com 1; uso inválido é do clap (saída 2).
fn main() -> anyhow::Result<()> {
    run(&Cli::parse())
}
