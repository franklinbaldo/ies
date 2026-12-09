mod acao_do_sei;
mod anexo_documento;
mod arquivo_caixa;
mod arquivo_copia;
mod arquivo_privado;
mod arquivo_texto_documento;
mod arvore_processo;
mod base_conhecimento_cli;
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
mod cli_entrada;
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
mod documento_excluir;
mod documento_externo_incluir;
mod documento_externo_incluir_cli;
mod documento_html_privado_cli;
mod documento_incluir;
mod documento_listar_versoes;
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
mod processo_excluir;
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
mod unidade_desempenho;
mod unidade_estatisticas;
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

use clap::Parser;

pub(crate) use cli_bloco::{Bloco, BlocoAcao};
pub(crate) use cli_documento::DocumentoAcao;
use cli_entrada::{Cli, Documento, Domain, Indice, IndiceAcao, LoginArgs, SetupArgs, StatusArgs};
use cli_marcador::{MarcadorAcao, MarcadorArgs};
pub(crate) use cli_processo::{Processo, ProcessoAcao};
pub(crate) use cli_unidade_tipos::{ListaDaUnidade, Unidade, UnidadeAcao};

pub(crate) const MAX_HTML_BYTES: usize = 8_000_000;

/// Despacha os recortes de leitura e prévia já implementados, sem duplicar
/// verificações nem acessar serviços fora do comando explicitamente solicitado.
fn tentar_operacao_documento_ou_processo(cli: &Cli) -> Option<anyhow::Result<()>> {
    processo_criar_cli::tentar_criar(cli)
        .or_else(|| propriedades_processo::tentar_alterar(cli))
        .or_else(|| processo_comentarios_cli::tentar_ler(cli))
        .or_else(|| processo_acessos_externos::tentar_ler(cli))
        .or_else(|| processo_acessos_externos::liberacao::tentar_liberar(cli))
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
        .or_else(|| documento_listar_versoes::tentar_listar(cli))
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
        .or_else(|| processo_excluir::tentar_excluir(cli))
        .or_else(|| processo_sobrestar_cli::tentar_operar(cli))
        .or_else(|| documento_assinar_cli::tentar_assinar(cli))
        .or_else(|| documento_assinaturas_externas::tentar_listar(cli))
        .or_else(|| documento_assinaturas_externas::liberacao::tentar_liberar(cli))
        .or_else(|| documento_assinaturas_externas::tentar_cancelar(cli))
        .or_else(|| documento_cancelar_cli::tentar_cancelar(cli))
        .or_else(|| documento_email::tentar_enviar(cli))
        .or_else(|| documento_incluir::tentar_incluir(cli))
        .or_else(|| processo_email::tentar_enviar(cli))
        .or_else(|| documento_excluir::tentar_excluir(cli))
        .or_else(|| documento_mover_cli::tentar_mover(cli))
        .or_else(|| documento_criar_cli::tentar_criar(cli))
        .or_else(|| documento_criar::tentar_criar_relacionada(cli))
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
        Domain::BaseConhecimento(args) => return base_conhecimento_cli::executar(cli, args),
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
        | Domain::BaseConhecimento(_)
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
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--diagnostico-continuacao")
    {
        return match pesquisa_web::diagnostico::executar() {
            Ok(()) => Ok(()),
            Err(motivo) => {
                eprintln!("diagnostico=NOT_RUN motivo={motivo}");
                std::process::exit(2);
            }
        };
    }
    run(&Cli::parse())
}
