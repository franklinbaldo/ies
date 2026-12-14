//! Despacho exaustivo da CLI por domínio e ação, rejeitando combinações inválidas
//! de opções de leitura do comando pai com subcomandos antes de ler sessão ou rede.
use crate::cli_entrada::{Cli, Documento, Domain, Indice, IndiceAcao, LoginArgs};
use crate::cli_marcador::{MarcadorAcao, MarcadorArgs};
use crate::cli_processo::{Processo, ProcessoAcao};
use crate::uso_invalido::{UsoInvalido, recusar};
use crate::{
    DocumentoAcao, Unidade, base_conhecimento_cli, cadastro_cli, catalogo_buscar_cli, ciencia_cli,
    ciencia_documento_cli, cli_unidade_aux, credenciais_cli, documento_assinar_cli,
    documento_assinaturas_externas, documento_buscar_cli, documento_cancelar_cli,
    documento_comentarios, documento_criar, documento_criar_cli, documento_email,
    documento_excluir, documento_externo_incluir_cli, documento_html_privado_cli,
    documento_incluir, documento_listar_versoes, documento_mover_cli, documento_obter_cli,
    documento_publicacoes, documento_referencias, documento_salvar_cli, esquema_cli,
    grupo_envio_cli, grupos_bloco_cli, indice_caminho_cli, marcadores_unidade_cli,
    processo_acessos_externos, processo_acompanhar_cli, processo_andamento_registrar_cli,
    processo_anexar_cli, processo_anotar_cli, processo_atribuir_cli, processo_buscar_cli,
    processo_comentar_cli, processo_comentarios_cli, processo_concluir_cli, processo_criar_cli,
    processo_duplicar, processo_email, processo_enviar_cli, processo_excluir, processo_exportar,
    processo_marcar_cli, processo_obter_cli, processo_pontos_de_controle, processo_prazo_cli,
    processo_reabrir_cli, processo_relacionar_cli, processo_sobrestar_cli, propriedades_documento,
    propriedades_processo, sessao_login_cli, setup_cli, status_cli, unidade_grupos_contatos,
    unidade_textos_padrao, usuario_cli, wizard_cli,
};

fn esperar_despacho(resultado: Option<anyhow::Result<()>>) -> anyhow::Result<()> {
    resultado.unwrap_or_else(|| unreachable!("variante já correspondida no despacho exaustivo"))
}

fn processo_tem_opcoes_de_leitura(processo: &Processo) -> bool {
    processo.numero.is_some()
        || processo.sem_documentos
        || processo.sem_marcadores
        || processo.sem_andamentos
        || processo.sem_propriedades
        || processo.ids_propriedades
        || processo.andamentos_completos
}

fn documento_tem_opcoes_de_leitura(documento: &Documento, proibir_processo: bool) -> bool {
    !documento.numeros.is_empty()
        || (proibir_processo && documento.processo.is_some())
        || documento.versao.is_some()
        || documento.html_privado.is_some()
        || documento.saida.is_some()
        || documento.sem_cache
        || documento.ocultar_inacessiveis
        || documento.com_propriedades
}

fn despachar_processo(cli: &Cli, processo: &Processo) -> anyhow::Result<()> {
    let Some(acao) = &processo.acao else {
        if processo.numero.is_some() {
            return esperar_despacho(processo_obter_cli::tentar_obter(cli));
        }
        esquema_cli::show_noun_help("processo");
        return Ok(());
    };
    if matches!(acao, ProcessoAcao::Buscar { .. }) {
        return esperar_despacho(processo_buscar_cli::tentar_buscar(cli));
    }
    if processo_tem_opcoes_de_leitura(processo) {
        recusar(UsoInvalido::OpcoesDeLeituraComSubcomando);
    }
    let resultado = match acao {
        ProcessoAcao::Juntar(_) => documento_externo_incluir_cli::tentar_incluir(cli),
        ProcessoAcao::Excluir { .. } => processo_excluir::tentar_excluir(cli),
        ProcessoAcao::EnviarEmail { .. } => processo_email::tentar_enviar(cli),
        ProcessoAcao::Duplicar(_) => processo_duplicar::tentar_duplicar(cli),
        ProcessoAcao::Alterar { .. } => propriedades_processo::tentar_alterar(cli),
        ProcessoAcao::Exportar { .. } => processo_exportar::tentar_exportar(cli),
        ProcessoAcao::AcessosExternos { .. } => processo_acessos_externos::tentar_ler(cli),
        ProcessoAcao::LiberarAcessoExterno { .. } => {
            processo_acessos_externos::liberacao::tentar_liberar(cli)
        }
        ProcessoAcao::CancelarAcessoExterno { .. } => {
            processo_acessos_externos::cancelamento::tentar_cancelar(cli)
        }
        ProcessoAcao::Comentarios { .. } => processo_comentarios_cli::tentar_ler(cli),
        ProcessoAcao::PontosDeControle { .. } => processo_pontos_de_controle::tentar_ler(cli),
        ProcessoAcao::PontoDeControle { .. } => {
            processo_pontos_de_controle::alterar::tentar_alterar(cli)
        }
        ProcessoAcao::Comentar { .. } => processo_comentar_cli::tentar_comentar(cli),
        ProcessoAcao::Anotar { .. } => processo_anotar_cli::tentar_anotar(cli),
        ProcessoAcao::Andamento { .. } => processo_andamento_registrar_cli::tentar_registrar(cli),
        ProcessoAcao::Criar(_) => processo_criar_cli::tentar_criar(cli),
        ProcessoAcao::Buscar { .. } => unreachable!("tratado antes da verificação de leitura"),
        ProcessoAcao::Enviar { .. } => processo_enviar_cli::tentar_enviar(cli),
        ProcessoAcao::Acompanhar { .. } => processo_acompanhar_cli::tentar_acompanhar(cli),
        ProcessoAcao::Marcar { .. } => processo_marcar_cli::tentar_marcar(cli),
        ProcessoAcao::Atribuir { .. } => processo_atribuir_cli::tentar_atribuir(cli),
        ProcessoAcao::Concluir { .. } => processo_concluir_cli::tentar_concluir(cli),
        ProcessoAcao::Reabrir { .. } => processo_reabrir_cli::tentar_reabrir(cli),
        ProcessoAcao::Prazo { .. } => processo_prazo_cli::tentar_prazo(cli),
        ProcessoAcao::CancelarReabertura { .. } => {
            crate::processo_cancelar_reabertura::tentar_cancelar(cli)
        }
        ProcessoAcao::Ciente { .. } => ciencia_cli::tentar_ciente(cli),
        ProcessoAcao::Sobrestar { .. } | ProcessoAcao::Retomar { .. } => {
            processo_sobrestar_cli::tentar_operar(cli)
        }
        ProcessoAcao::Relacionar { .. } => processo_relacionar_cli::tentar_relacionar(cli),
        ProcessoAcao::Anexar { .. } => processo_anexar_cli::tentar_anexar(cli),
        ProcessoAcao::Favoritar(_) => crate::favoritos::protocolo::tentar_favoritar_processo(cli),
    };
    esperar_despacho(resultado)
}

fn despachar_documento(cli: &Cli, documento: &Documento) -> anyhow::Result<()> {
    let Some(acao) = &documento.acao else {
        if documento.html_privado.is_some() {
            return esperar_despacho(documento_html_privado_cli::tentar_ler(cli));
        }
        if !documento.numeros.is_empty() {
            return esperar_despacho(documento_obter_cli::tentar_obter(cli));
        }
        esquema_cli::show_noun_help("documento");
        return Ok(());
    };
    match acao {
        DocumentoAcao::Referencias { .. } => {
            return esperar_despacho(documento_referencias::tentar_inventariar(cli));
        }
        _ if documento.html_privado.is_some() => {
            recusar(UsoInvalido::OpcoesDeDocumentoSemEvidencia);
        }
        DocumentoAcao::Buscar { .. } => {
            return esperar_despacho(documento_buscar_cli::tentar_buscar(cli));
        }
        DocumentoAcao::Incluir(_)
        | DocumentoAcao::Criar { .. }
        | DocumentoAcao::CriarRelacionada { .. }
        | DocumentoAcao::IncluirExterno { .. } => {
            if documento_tem_opcoes_de_leitura(documento, true) {
                recusar(UsoInvalido::OpcoesDeLeituraComSubcomando);
            }
        }
        DocumentoAcao::Excluir { .. }
        | DocumentoAcao::EnviarEmail { .. }
        | DocumentoAcao::Comentarios { .. }
        | DocumentoAcao::Comentar { .. }
        | DocumentoAcao::Alterar { .. }
        | DocumentoAcao::AssinaturasExternas { .. }
        | DocumentoAcao::LiberarAssinaturaExterna { .. }
        | DocumentoAcao::CancelarAssinaturaExterna { .. }
        | DocumentoAcao::ListarPublicacoes { .. }
        | DocumentoAcao::AgendarPublicacao { .. }
        | DocumentoAcao::CancelarPublicacao { .. }
        | DocumentoAcao::ListarVersoes { .. }
        | DocumentoAcao::Ciente { .. }
        | DocumentoAcao::Salvar { .. }
        | DocumentoAcao::Mover { .. }
        | DocumentoAcao::Cancelar { .. }
        | DocumentoAcao::Assinar { .. }
        | DocumentoAcao::Favoritar(_) => {
            if documento_tem_opcoes_de_leitura(documento, false) {
                recusar(UsoInvalido::OpcoesDeLeituraComSubcomando);
            }
        }
    }
    let resultado = match acao {
        DocumentoAcao::Incluir(_) => documento_incluir::tentar_incluir(cli),
        DocumentoAcao::Excluir { .. } => documento_excluir::tentar_excluir(cli),
        DocumentoAcao::EnviarEmail { .. } => documento_email::tentar_enviar(cli),
        DocumentoAcao::Comentarios { .. } => documento_comentarios::tentar_listar(cli),
        DocumentoAcao::Comentar { .. } => documento_comentarios::comentar::tentar_comentar(cli),
        DocumentoAcao::Alterar { .. } => propriedades_documento::alterar::tentar_alterar(cli),
        DocumentoAcao::AssinaturasExternas { .. } => {
            documento_assinaturas_externas::tentar_listar(cli)
        }
        DocumentoAcao::LiberarAssinaturaExterna { .. } => {
            documento_assinaturas_externas::liberacao::tentar_liberar(cli)
        }
        DocumentoAcao::CancelarAssinaturaExterna { .. } => {
            documento_assinaturas_externas::tentar_cancelar(cli)
        }
        DocumentoAcao::ListarPublicacoes { .. } => documento_publicacoes::tentar_listar(cli),
        DocumentoAcao::ListarVersoes { .. } => documento_listar_versoes::tentar_listar(cli),
        DocumentoAcao::CriarRelacionada { .. } => documento_criar::tentar_criar_relacionada(cli),
        DocumentoAcao::AgendarPublicacao { .. } => documento_publicacoes::tentar_agendar(cli),
        DocumentoAcao::CancelarPublicacao { .. } => documento_publicacoes::tentar_cancelar(cli),
        DocumentoAcao::Referencias { .. } | DocumentoAcao::Buscar { .. } => {
            unreachable!("tratado antes da verificação de leitura")
        }
        DocumentoAcao::IncluirExterno { .. } => documento_externo_incluir_cli::tentar_incluir(cli),
        DocumentoAcao::Ciente { .. } => ciencia_documento_cli::tentar_ciente_documento(cli),
        DocumentoAcao::Criar { .. } => documento_criar_cli::tentar_criar(cli),
        DocumentoAcao::Salvar { .. } => documento_salvar_cli::tentar_salvar_documento(cli),
        DocumentoAcao::Mover { .. } => documento_mover_cli::tentar_mover(cli),
        DocumentoAcao::Cancelar { .. } => documento_cancelar_cli::tentar_cancelar(cli),
        DocumentoAcao::Assinar { .. } => documento_assinar_cli::tentar_assinar(cli),
        DocumentoAcao::Favoritar(_) => crate::favoritos::protocolo::tentar_favoritar_documento(cli),
    };
    esperar_despacho(resultado)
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
            todas,
        }) => marcadores_unidade_cli::listar_processos::executar(
            cli.unidade.as_deref(),
            cli.json,
            id,
            categoria.zip(*pagina).map(|(c, p)| (c.into(), p as usize)),
            (*todas).then_some(categoria.map(Into::into)),
        ),
        Some(MarcadorAcao::Listar {
            inativos,
            pagina,
            todas,
        }) => marcadores_unidade_cli::listar(
            cli.unidade.as_deref(),
            cli.json,
            *inativos,
            *pagina,
            *todas,
        ),
        None => {
            esquema_cli::show_noun_help("marcador");
            Ok(())
        }
    }
}

pub(crate) fn executar(cli: &Cli) -> anyhow::Result<()> {
    match &cli.command {
        Domain::BaseConhecimento(args) => base_conhecimento_cli::executar(cli, args),
        Domain::Cadastro(args) => cadastro_cli::executar(cli, args),
        Domain::Assunto(args) => catalogo_buscar_cli::executar(
            cli,
            args,
            crate::pesquisa_web::fluxo::CatalogoDaPesquisa::Assunto,
        ),
        Domain::Contato(args) => catalogo_buscar_cli::executar(
            cli,
            args,
            crate::pesquisa_web::fluxo::CatalogoDaPesquisa::Contato,
        ),
        Domain::Processo(processo) => despachar_processo(cli, processo),
        Domain::Documento(documento) => despachar_documento(cli, documento),
        Domain::Unidade(Unidade { acao: Some(acao) }) => cli_unidade_aux::executar(cli, acao),
        Domain::Unidade(Unidade { acao: None }) => {
            esquema_cli::show_noun_help("unidade");
            Ok(())
        }
        Domain::Usuario(args) => usuario_cli::executar(cli, args),
        Domain::Indice(Indice {
            acao: Some(IndiceAcao::Caminho),
        }) => indice_caminho_cli::mostrar(cli.json),
        Domain::Indice(Indice { acao: None }) => {
            println!("ies indice caminho");
            Ok(())
        }
        Domain::Bloco(bloco) => crate::bloco_cli::executar(cli, bloco),
        Domain::GrupoEnvio(grupo) => grupo_envio_cli::executar(cli, grupo),
        Domain::GrupoBloco(grupo) => grupos_bloco_cli::criar(cli, grupo),
        Domain::GrupoEmail(grupo) => cli_unidade_aux::obter_grupo_email(cli, grupo),
        Domain::GrupoContato(grupo) => unidade_grupos_contatos::obter(cli, grupo),
        Domain::GrupoAcompanhamento(grupo) => {
            cli_unidade_aux::criar_grupo_acompanhamento(cli, grupo)
        }
        Domain::GrupoFavorito(grupo) => crate::favoritos::cli::executar_grupo(cli, grupo),
        Domain::Favorito(favorito) => crate::favoritos::cli::executar_favorito(cli, favorito),
        Domain::TextoPadrao(args) => unidade_textos_padrao::executar_texto(cli, args),
        Domain::Marcador(args) => executar_marcador(cli, args),
        Domain::Status(args) => status_cli::mostrar_status(cli.json, args, cli.unidade.as_deref()),
        Domain::Setup(setup) => setup_cli::executar_setup(setup, cli.json),
        Domain::Login(LoginArgs { forcar }) => {
            sessao_login_cli::executar_login(cli.json, *forcar, cli.unidade.as_deref())
        }
        Domain::Credenciais(args) => credenciais_cli::executar(args, cli.json),
        Domain::Wizard(args) => wizard_cli::executar(args, cli.json),
        Domain::Esquema => {
            esquema_cli::mostrar_esquema(cli.json);
            Ok(())
        }
    }
}
