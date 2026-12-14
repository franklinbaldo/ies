//! As ações do SEI que o IES lê, confere ou envia (#731): `acao=` do
//! `controlador.php` e `acao_ajax=` do `controlador_ajax.php`. O valor na URL
//! é do SEI; aqui cada parâmetro é um conjunto fechado, para que cada
//! comparação e cada `match` sobre a ação passe pelo compilador. Uma ação
//! fora do conjunto não é lida: `ler` devolve `None`, que é "não é a ação
//! procurada".

macro_rules! acoes_do_sei {
    ($(#[$doc:meta])* $nome:ident { $($variante:ident => $na_url:literal,)* }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub(crate) enum $nome {
            $($variante,)*
        }

        impl $nome {
            /// O valor na URL como o SEI o publica.
            pub(crate) const fn como_na_url(self) -> &'static str {
                match self {
                    $(Self::$variante => $na_url,)*
                }
            }

            /// A ação cujo valor na URL é exatamente `valor`.
            pub(crate) fn ler(valor: &str) -> Option<Self> {
                match valor {
                    $($na_url => Some(Self::$variante),)*
                    _ => None,
                }
            }
        }

        /// Na saída JSON, a ação aparece como o SEI a publica.
        impl serde::Serialize for $nome {
            fn serialize<S: serde::Serializer>(&self, serializador: S) -> Result<S::Ok, S::Error> {
                serializador.serialize_str(self.como_na_url())
            }
        }
    };
}

acoes_do_sei! {
    /// Uma ação do `controlador.php`, com o valor exato de `acao=`.
    AcaoDoSei {
        AcessoExternoCancelar => "acesso_externo_cancelar",
        AcessoExternoDisponibilizar => "acesso_externo_disponibilizar",
        AcessoExternoGerenciar => "acesso_externo_gerenciar",
        AcessoExternoProtocoloSelecionar => "acesso_externo_protocolo_selecionar",
        AcompanhamentoAlterar => "acompanhamento_alterar",
        AcompanhamentoCadastrar => "acompanhamento_cadastrar",
        AcompanhamentoExcluir => "acompanhamento_excluir",
        AcompanhamentoGerenciar => "acompanhamento_gerenciar",
        AcompanhamentoListar => "acompanhamento_listar",
        AndamentoMarcadorCadastrar => "andamento_marcador_cadastrar",
        AndamentoMarcadorGerenciar => "andamento_marcador_gerenciar",
        AndamentoSituacaoGerenciar => "andamento_situacao_gerenciar",
        AndamentoMarcadorRemover => "andamento_marcador_remover",
        AnotacaoRegistrar => "anotacao_registrar",
        ArvoreVisualizar => "arvore_visualizar",
        BlocoAssinaturaAlterar => "bloco_assinatura_alterar",
        BlocoAssinaturaDisponibilizarSintetico => "bloco_assinatura_disponibilizar_sintetico",
        BlocoAssinaturaCancelarDisponibilizacaoSintetico => "bloco_assinatura_cancelar_disponibilizacao_sintetico",
        BlocoAssinaturaDevolverSintetico => "bloco_assinatura_devolver_sintetico",
        BlocoAssinaturaConcluirSintetico => "bloco_assinatura_concluir_sintetico",
        BlocoAssinaturaExcluirSintetico => "bloco_assinatura_excluir_sintetico",
        BlocoAssinaturaReabrirSintetico => "bloco_assinatura_reabrir_sintetico",
        BlocoAssinaturaCadastrar => "bloco_assinatura_cadastrar",
        BlocoAssinaturaListar => "bloco_assinatura_listar",
        BlocoCancelarDisponibilizacao => "bloco_cancelar_disponibilizacao",
        BlocoConcluir => "bloco_concluir",
        BlocoDisponibilizar => "bloco_disponibilizar",
        BlocoEscolher => "bloco_escolher",
        BlocoExcluir => "bloco_excluir",
        BlocoInternoAlterar => "bloco_interno_alterar",
        BlocoInternoCadastrar => "bloco_interno_cadastrar",
        BlocoInternoListar => "bloco_interno_listar",
        BlocoReabrir => "bloco_reabrir",
        BlocoRetornar => "bloco_retornar",
        BlocoReuniaoAlterar => "bloco_reuniao_alterar",
        BlocoReuniaoCadastrar => "bloco_reuniao_cadastrar",
        BlocoReuniaoListar => "bloco_reuniao_listar",
        BlocoSelecionarProcesso => "bloco_selecionar_processo",
        ComentarioCadastrar => "comentario_cadastrar",
        ComentarioListar => "comentario_listar",
        ControlePrazoDefinir => "controle_prazo_definir",
        ControlePrazoExcluir => "controle_prazo_excluir",
        ControlePrazoListar => "controle_prazo_listar",
        DocumentoAlterar => "documento_alterar",
        DocumentoAlterarRecebido => "documento_alterar_recebido",
        DocumentoAssinar => "documento_assinar",
        DocumentoCancelar => "documento_cancelar",
        DocumentoCiencia => "documento_ciencia",
        DocumentoConsultar => "documento_consultar",
        AssinaturaExternaGerenciar => "assinatura_externa_gerenciar",
        AssinaturaExternaLiberar => "assinatura_externa_liberar",
        AssinaturaExternaCancelar => "assinatura_externa_cancelar",
        PublicacaoAgendar => "publicacao_agendar",
        PublicacaoCancelarAgendamento => "publicacao_cancelar_agendamento",
        PublicacaoGerarRelacionada => "publicacao_gerar_relacionada",
        PublicacaoListar => "publicacao_listar",
        PainelControleVisualizar => "painel_controle_visualizar",
        DocumentoConsultarRecebido => "documento_consultar_recebido",
        DocumentoDownloadAnexo => "documento_download_anexo",
        DocumentoEnviarEmail => "documento_enviar_email",
        DocumentoExcluir => "documento_excluir",
        DocumentoEscolherTipo => "documento_escolher_tipo",
        DocumentoGerarMultiplo => "documento_gerar_multiplo",
        DocumentoGerar => "documento_gerar",
        DocumentoMover => "documento_mover",
        DocumentoReceber => "documento_receber",
        DocumentoSelecionar => "documento_selecionar",
        DocumentoUploadAnexo => "documento_upload_anexo",
        DocumentoVersaoListar => "documento_versao_listar",
        DocumentoVisualizar => "documento_visualizar",
        EditorMontar => "editor_montar",
        EditorSalvar => "editor_salvar",
        EstatisticasDetalharDesempenho => "estatisticas_detalhar_desempenho",
        EstatisticasDetalharUnidade => "estatisticas_detalhar_unidade",
        GerarEstatisticasDesempenho => "gerar_estatisticas_desempenho_processos",
        GerarEstatisticasUnidade => "gerar_estatisticas_unidade",
        GrupoUnidadeAlterar => "grupo_unidade_alterar",
        GrupoUnidadeCadastrar => "grupo_unidade_cadastrar",
        GrupoUnidadeConsultar => "grupo_unidade_consultar",
        GrupoUnidadeExcluir => "grupo_unidade_excluir",
        GrupoUnidadeListar => "grupo_unidade_listar",
        GrupoAcompanhamentoAlterar => "grupo_acompanhamento_alterar",
        GrupoAcompanhamentoCadastrar => "grupo_acompanhamento_cadastrar",
        GrupoAcompanhamentoExcluir => "grupo_acompanhamento_excluir",
        GrupoAcompanhamentoListar => "grupo_acompanhamento_listar",
        GrupoBlocoAlterar => "grupo_bloco_alterar",
        GrupoBlocoCadastrar => "grupo_bloco_cadastrar",
        GrupoBlocoExcluir => "grupo_bloco_excluir",
        GrupoBlocoListar => "grupo_bloco_listar",
        GrupoEmailAlterar => "grupo_email_alterar",
        GrupoEmailCadastrar => "grupo_email_cadastrar",
        GrupoEmailConsultar => "grupo_email_consultar",
        GrupoEmailExcluir => "grupo_email_excluir",
        GrupoEmailListar => "grupo_email_listar",
        InfraAcessoUsuarioListar => "infra_acesso_usuario_listar",
        InfraTrocarUnidade => "infra_trocar_unidade",
        LixeiraListar => "lixeira_listar",
        GrupoContatoAlterar => "grupo_contato_alterar",
        GrupoContatoCadastrar => "grupo_contato_cadastrar",
        GrupoContatoConsultar => "grupo_contato_consultar",
        GrupoContatoExcluir => "grupo_contato_excluir",
        GrupoContatoListar => "grupo_contato_listar",
        GrupoProtocoloModeloAlterar => "grupo_protocolo_modelo_alterar",
        GrupoProtocoloModeloCadastrar => "grupo_protocolo_modelo_cadastrar",
        GrupoProtocoloModeloExcluir => "grupo_protocolo_modelo_excluir",
        GrupoProtocoloModeloListar => "grupo_protocolo_modelo_listar",
        Login => "login",
        MarcadorAlterar => "marcador_alterar",
        MarcadorCadastrar => "marcador_cadastrar",
        MarcadorDesativar => "marcador_desativar",
        MarcadorExcluir => "marcador_excluir",
        MarcadorListar => "marcador_listar",
        MarcadorReativar => "marcador_reativar",
        PesquisaSelecionar => "pesquisa_selecionar",
        Principal => "principal",
        ProcedimentoAlterar => "procedimento_alterar",
        ProcedimentoAnexar => "procedimento_anexar",
        ProcedimentoDuplicar => "procedimento_duplicar",
        ProcedimentoAtribuicaoCadastrar => "procedimento_atribuicao_cadastrar",
        ProcedimentoAtribuicaoListar => "procedimento_atribuicao_listar",
        ProcedimentoAtualizarAndamento => "procedimento_atualizar_andamento",
        ProcedimentoCiencia => "procedimento_ciencia",
        ProcedimentoConcluir => "procedimento_concluir",
        ProcedimentoConfigurarDetalhe => "procedimento_configurar_detalhe",
        ProcedimentoConsultar => "procedimento_consultar",
        ProcedimentoConsultarHistorico => "procedimento_consultar_historico",
        ProcedimentoControlar => "procedimento_controlar",
        ProcedimentoEnviarEmail => "procedimento_enviar_email",
        ProcedimentoEnviar => "procedimento_enviar",
        ProcedimentoEscolherTipo => "procedimento_escolher_tipo",
        ProcedimentoExcluir => "procedimento_excluir",
        ProcedimentoExcluirRelacionamento => "procedimento_excluir_relacionamento",
        ProcedimentoGerar => "procedimento_gerar",
        ProcedimentoGerarPdf => "procedimento_gerar_pdf",
        ProcedimentoGerarZip => "procedimento_gerar_zip",
        ExibirArquivo => "exibir_arquivo",
        ProcedimentoReabrir => "procedimento_reabrir",
        ProcedimentoRelacionar => "procedimento_relacionar",
        ProcedimentoRemoverSobrestamento => "procedimento_remover_sobrestamento",
        ProcedimentoSobrestadoListar => "procedimento_sobrestado_listar",
        ProcedimentoSobrestar => "procedimento_sobrestar",
        ProcedimentoTrabalhar => "procedimento_trabalhar",
        ProcedimentoVisualizar => "procedimento_visualizar",
        ProtocoloCienciaListar => "protocolo_ciencia_listar",
        ProtocoloModeloAlterar => "protocolo_modelo_alterar",
        ProtocoloModeloCadastrar => "protocolo_modelo_cadastrar",
        ProtocoloModeloExcluir => "protocolo_modelo_excluir",
        ProtocoloModeloGerenciar => "protocolo_modelo_gerenciar",
        ProtocoloModeloListar => "protocolo_modelo_listar",
        ProtocoloPesquisaRapida => "protocolo_pesquisa_rapida",
        ProtocoloPesquisar => "protocolo_pesquisar",
        BaseConhecimentoPesquisar => "base_conhecimento_pesquisar",
        BaseConhecimentoVisualizar => "base_conhecimento_visualizar",
        ReaberturaProgramadaExcluir => "reabertura_programada_excluir",
        ReaberturaProgramadaListar => "reabertura_programada_listar",
        RelBlocoProtocoloAlterar => "rel_bloco_protocolo_alterar",
        RelBlocoProtocoloExcluir => "rel_bloco_protocolo_excluir",
        RelBlocoProtocoloCadastrar => "rel_bloco_protocolo_cadastrar",
        RelBlocoProtocoloListar => "rel_bloco_protocolo_listar",
        RetornoProgramadoListar => "retorno_programado_listar",
        TextoPadraoInternoAlterar => "texto_padrao_interno_alterar",
        TextoPadraoInternoCadastrar => "texto_padrao_interno_cadastrar",
        TextoPadraoInternoConsultar => "texto_padrao_interno_consultar",
        TextoPadraoInternoExcluir => "texto_padrao_interno_excluir",
        TextoPadraoInternoListar => "texto_padrao_interno_listar",
        UnidadeSelecionarEnvioProcesso => "unidade_selecionar_envio_processo",
        UnidadeSelecionarOutras => "unidade_selecionar_outras",
        UsuarioValidarAcesso => "usuario_validar_acesso",
    }
}

acoes_do_sei! {
    /// Uma ação do `controlador_ajax.php`, com o valor exato de `acao_ajax=`.
    AcaoAjaxDoSei {
        AcessoExternoDadosDestinatario => "acesso_externo_dados_destinatario",
        AssuntoAutoCompletarRi1223 => "assunto_auto_completar_RI1223",
        ContatoAutoCompletarAcessoExterno => "contato_auto_completar_acesso_externo",
        UsuarioExternoAutoCompletar => "usuario_externo_auto_completar",
        ContatoAutoCompletarContextoRi1225 => "contato_auto_completar_contexto_RI1225",
        ContatoAutoCompletarPesquisa => "contato_auto_completar_pesquisa",
        ContatoAutoCompletarUsuarioPesquisa => "contato_auto_completar_usuario_pesquisa",
        HipoteseLegalSelectNomeBaseLegal => "hipotese_legal_select_nome_base_legal",
        ProcedimentoAnexacaoVerificar => "procedimento_anexacao_verificar",
        ProtocoloRi1023 => "protocolo_RI1023",
        TextoPadraoAutoCompletar => "texto_padrao_auto_completar",
        TipoProcedimentoAutoCompletar => "tipo_procedimento_auto_completar",
        UnidadeAutoCompletarEnvioProcesso => "unidade_auto_completar_envio_processo",
        UnidadeAutoCompletarOutras => "unidade_auto_completar_outras",
        UnidadeAutoCompletarTodas => "unidade_auto_completar_todas",
        UsuarioAutoCompletarSigla => "usuario_auto_completar_sigla",
    }
}

/// A ação que um POST derivado envia: do `controlador.php` ou do
/// `controlador_ajax.php`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AcaoDaSubmissao {
    Controlador(AcaoDoSei),
    Ajax(AcaoAjaxDoSei),
}
