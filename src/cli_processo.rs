//! Argumentos de `ies processo` (subcomandos e flags), separados de `main.rs`.
use clap::{Args, Subcommand};

#[expect(
    clippy::struct_excessive_bools,
    reason = "Flags de exclusão independentes correspondem diretamente às opções da CLI"
)]
#[derive(Debug, Args)]
pub(crate) struct Processo {
    #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
    pub(crate) numero: Option<crate::processo::NumeroProcesso>,
    /// Omite documentos da leitura
    #[arg(long)]
    pub(crate) sem_documentos: bool,
    /// Omite marcadores da leitura
    #[arg(long)]
    pub(crate) sem_marcadores: bool,
    /// Omite andamentos da leitura
    #[arg(long, conflicts_with = "andamentos_completos")]
    pub(crate) sem_andamentos: bool,
    /// Omite propriedades adicionais da leitura
    #[arg(long)]
    pub(crate) sem_propriedades: bool,
    /// Inclui IDs lexicais de interessados e assuntos nas propriedades lidas.
    #[arg(long, conflicts_with = "sem_propriedades")]
    pub(crate) ids_propriedades: bool,
    /// Solicita histórico completo do processo
    #[arg(long)]
    pub(crate) andamentos_completos: bool,
    #[command(subcommand)]
    pub(crate) acao: Option<ProcessoAcao>,
}

#[derive(Debug, Subcommand)]
pub(crate) enum ProcessoAcao {
    /// Junta documentos externos ao processo conforme extensões oferecidas (`arrExt`) e confere os números relidos.
    Juntar(crate::documento_externo_incluir_cli::JuntarArgs),
    /// Prévia da exclusão irreversível quando oferecida pela barra do processo.
    Excluir {
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        numero: crate::processo::NumeroProcesso,
        #[arg(long)]
        confirmar: bool,
    },
    /// Prepara o envio do processo por e-mail e relê o histórico após confirmação.
    EnviarEmail {
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        numero: crate::processo::NumeroProcesso,
        #[arg(long)]
        de: String,
        #[arg(long)]
        para: String,
        #[arg(long)]
        assunto: String,
        #[arg(long)]
        mensagem: String,
        #[arg(long)]
        confirmar: bool,
    },
    /// Duplica o processo com um documento selecionado pelo número SEI.
    Duplicar {
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        numero: crate::processo::NumeroProcesso,
        #[arg(long, value_name = "NUMERO", value_parser = clap::builder::NonEmptyStringValueParser::new())]
        documento: String,
        #[arg(long)]
        confirmar: bool,
    },
    /// Exibe a prévia da alteração cadastral; permite combinar textos ou tipo e especificação.
    #[command(group(clap::ArgGroup::new("campo_cadastral").required(true).multiple(true).args(["especificacao", "observacao", "retirar_interessado", "incluir_interessado", "incluir_assunto", "retirar_assunto", "nivel", "tipo"])), group(clap::ArgGroup::new("campo_cadastral_singular").args(["retirar_interessado", "incluir_interessado", "incluir_assunto", "retirar_assunto", "nivel"])))]
    Alterar {
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        numero: crate::processo::NumeroProcesso,
        #[arg(long, conflicts_with = "campo_cadastral_singular")]
        especificacao: Option<String>,
        /// Observação do cadastro; texto vazio limpa o campo.
        #[arg(long, conflicts_with_all = ["campo_cadastral_singular", "tipo"])]
        observacao: Option<String>,
        /// Retira todas as ocorrências do ID exato servido no cadastro.
        #[arg(long, value_name = "ID", value_parser = clap::builder::NonEmptyStringValueParser::new())]
        retirar_interessado: Option<String>,
        /// Inclui um interessado oferecido pelo autocomplete por nome exato.
        #[arg(long, value_name = "NOME", value_parser = clap::builder::NonEmptyStringValueParser::new())]
        incluir_interessado: Option<String>,
        /// Inclui o assunto oferecido pelo código exato.
        #[arg(long, value_name = "CODIGO")]
        incluir_assunto: Option<String>,
        /// Retira o ID lexical exato do assunto, preservando ao menos um.
        #[arg(long, value_name = "ID", value_parser = clap::builder::NonEmptyStringValueParser::new())]
        retirar_assunto: Option<String>,
        /// Nome exato do tipo oferecido na tela (confirmação com --confirmar).
        #[arg(long, value_name = "TIPO", conflicts_with = "campo_cadastral_singular", value_parser = clap::builder::NonEmptyStringValueParser::new())]
        tipo: Option<String>,
        /// Nível de acesso (público ou restrito; confirmação com --confirmar).
        #[arg(long, value_enum)]
        nivel: Option<crate::dominio::NivelDeCriacao>,
        /// Hipótese exata ID#NOME, obrigatória para nível restrito.
        #[arg(long, requires = "nivel", value_parser = crate::processo_criar_cli::hipotese_legal)]
        hipotese_legal: Option<String>,
        /// Confirma a alteração cadastral por POST único e releitura.
        #[arg(long)]
        confirmar: bool,
    },
    /// Exporta documentos pelo gerador nativo do SEI.
    Exportar {
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        numero: crate::processo::NumeroProcesso,
        #[arg(long, value_enum)]
        formato: crate::processo_exportar::Formato,
        #[arg(long)]
        saida: std::path::PathBuf,
        /// Nº SEI exato, repetível; seleção explícita em PDF ou ZIP.
        #[arg(long, value_name = "DOCUMENTO")]
        documentos: Vec<String>,
    },
    /// Lista as disponibilizações de acesso externo publicadas na barra do processo.
    AcessosExternos {
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        numero: crate::processo::NumeroProcesso,
    },
    /// Libera acesso Integral ao processo para um contato do SEI.
    LiberarAcessoExterno {
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        numero: crate::processo::NumeroProcesso,
        /// Nome oferecido pelo autocomplete do SEI.
        #[arg(long)]
        destinatario: String,
        /// E-mail, quando o contato não é usuário externo cadastrado.
        #[arg(long)]
        email: Option<String>,
        /// Validade em dias.
        #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
        dias: u32,
        /// Motivo da disponibilização.
        #[arg(long)]
        motivo: String,
        /// ID ou rótulo do remetente oferecido pela unidade.
        #[arg(long)]
        de: Option<String>,
        #[arg(long)]
        confirmar: bool,
    },
    /// Prevê e confirma o cancelamento de uma disponibilização de acesso externo.
    CancelarAcessoExterno {
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        numero: crate::processo::NumeroProcesso,
        /// ID exibido por acessos-externos.
        #[arg(long)]
        acesso: String,
        #[arg(long)]
        motivo: String,
        #[arg(long)]
        confirmar: bool,
    },
    /// Lista os comentários comprovadamente publicados do processo, sem escrita.
    Comentarios {
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        numero: crate::processo::NumeroProcesso,
    },
    /// Consulta o ponto de controle atual, as opções e o histórico do processo.
    PontosDeControle {
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        numero: crate::processo::NumeroProcesso,
    },
    /// Define ou retira o ponto de controle oferecido para o processo.
    #[command(group(clap::ArgGroup::new("selecao_do_ponto_de_controle").required(true).args(["ponto", "retirar"])))]
    PontoDeControle {
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        numero: crate::processo::NumeroProcesso,
        /// ID ou rótulo completo, como publicado no formulário.
        #[arg(long)]
        ponto: Option<String>,
        #[arg(long)]
        retirar: bool,
        #[arg(long)]
        confirmar: bool,
    },
    /// Prévia de comentário; confirmação só após prova da escrita.
    Comentar {
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        numero: crate::processo::NumeroProcesso,
        #[arg(long, value_parser = crate::processo_comentar_web::texto_do_comentario)]
        texto: String,
        #[arg(long)]
        confirmar: bool,
    },
    /// Consulta, prevê e confirma anotação ou retirada.
    #[command(group(clap::ArgGroup::new("escrita_da_anotacao").args(["texto", "remover"])))]
    Anotar {
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        numero: crate::processo::NumeroProcesso,
        #[arg(long, conflicts_with = "remover", value_parser = crate::processo_anotar::texto_da_anotacao)]
        texto: Option<String>,
        #[arg(long, conflicts_with = "texto")]
        remover: bool,
        /// Exige --texto ou --remover.
        #[arg(long, requires = "escrita_da_anotacao")]
        confirmar: bool,
    },
    /// Registra andamento livre no histórico do processo (prévia antes da escrita)
    Andamento {
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        numero: crate::processo::NumeroProcesso,
        #[arg(long, value_parser = crate::processo_andamento_registrar::texto_do_andamento)]
        texto: String,
        #[arg(long)]
        confirmar: bool,
    },
    /// Inicia novo processo Web: prévia, ou confirma após validação.
    Criar {
        #[arg(long, value_parser = crate::processo_criar_cli::argumento_de_criacao)]
        tipo: String,
        #[arg(long, value_parser = crate::processo_criar_cli::argumento_de_criacao)]
        especificacao: String,
        #[arg(long, value_parser = crate::processo_criar_cli::argumento_de_criacao)]
        interessado: Vec<String>,
        /// Código de assunto adicional a associar no cadastro (repetível).
        #[arg(long, value_name = "CODIGO", value_parser = crate::processo_criar_cli::argumento_de_criacao)]
        assunto: Vec<String>,
        /// Observações iniciais gravadas em `txaObservacoes` (quebras normalizadas).
        #[arg(long, value_name = "TEXTO", value_parser = crate::documento_criar_cli::observacao_documento)]
        observacao: Option<String>,
        #[arg(long, value_enum, default_value_t)]
        nivel: crate::dominio::NivelDeCriacao,
        /// ID#NOME exatos da hipótese observada no AJAX de acesso restrito.
        #[arg(long, value_name = "ID#NOME", value_parser = crate::processo_criar_cli::hipotese_legal)]
        hipotese_legal: Option<String>,
        #[arg(long)]
        confirmar: bool,
    },
    /// Pesquisa processo na Web (GET, GET e POST); com --pagina N, mais um POST
    Buscar {
        #[command(flatten)]
        continuacao: crate::pesquisa_web::continuacao::Opcoes,
        /// NUP inteiro ou parte do número; opcional com outro critério
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        termo: Option<crate::processo::NumeroProcesso>,
        /// Pede a página N do resultado (um POST que altera a página lembrada)
        #[arg(
            long,
            value_name = "N",
            value_parser = clap::value_parser!(u32).range(1..)
        )]
        pagina: Option<u32>,
        /// Tipo exato da lista publicada na tela
        #[arg(long, value_name = "TIPO")]
        tipo: Option<String>,
        /// Descrição do processo (campo textual da pesquisa)
        #[arg(long, value_name = "TEXTO", value_parser = crate::pesquisa_web::filtros::texto_da_cli)]
        descricao: Option<String>,
        /// Observação do processo (campo textual da pesquisa)
        #[arg(long, value_name = "TEXTO", value_parser = crate::pesquisa_web::filtros::texto_da_cli)]
        observacao: Option<String>,
        /// Interessado explícito, resolvido pelo autocomplete da tela
        #[arg(long, value_name = "TEXTO", conflicts_with = "contato", value_parser = crate::pesquisa_web::filtros::texto_da_cli)]
        interessado: Option<String>,
        /// Assunto oferecido pelo autocomplete da pesquisa.
        #[arg(long, value_name = "TEXTO", value_parser = crate::pesquisa_web::filtros::texto_da_cli)]
        assunto: Option<String>,
        /// Inclui os documentos dos processos na pesquisa.
        #[arg(long)]
        considerar_documentos: bool,
        /// Texto livre nos documentos do processo.
        #[arg(long, requires = "considerar_documentos", value_name = "TEXTO", value_parser = crate::pesquisa_web::filtros::texto_da_cli)]
        texto: Option<String>,
        /// Série documental exatamente como publicada.
        #[arg(long, requires = "considerar_documentos", value_name = "SERIE", value_parser = crate::pesquisa_web::filtros::texto_da_cli)]
        serie_documento: Option<String>,
        /// Número próprio do documento, distinto do número SEI.
        #[arg(long, requires = "considerar_documentos", value_name = "NUMERO", value_parser = crate::pesquisa_web::filtros::texto_da_cli)]
        numero_documento: Option<String>,
        /// Nome do documento na árvore.
        #[arg(long, requires = "considerar_documentos", value_name = "TEXTO", value_parser = crate::pesquisa_web::filtros::texto_da_cli)]
        nome_na_arvore: Option<String>,
        #[command(flatten)]
        avancados: Box<crate::pesquisa_web::avancados::OpcoesAvancadas>,
        /// Data inicial no formato DD/MM/AAAA
        #[arg(
            long,
            value_name = "DD/MM/AAAA",
            value_parser = crate::pesquisa_web::filtros::data_da_cli
        )]
        de: Option<crate::unidade_retornos::DataCivil>,
        /// Data final no formato DD/MM/AAAA
        #[arg(
            long,
            value_name = "DD/MM/AAAA",
            value_parser = crate::pesquisa_web::filtros::data_da_cli
        )]
        ate: Option<crate::unidade_retornos::DataCivil>,
    },
    /// Envia o processo a unidades (prévia; com --confirmar, um POST e a
    /// verificação por leitura)
    Enviar {
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        numero: crate::processo::NumeroProcesso,
        /// Sigla de destino, como o SEI a oferece (repetível)
        #[arg(long, required_unless_present = "grupo", value_parser = crate::processo_enviar_cli::sigla_de_destino)]
        para: Vec<String>,
        /// ID publicado do grupo de envio
        #[arg(long, value_name = "ID", value_parser = crate::processo_enviar_cli::id_de_grupo)]
        grupo: Option<String>,
        /// Marca "Manter processo aberto na unidade atual"
        #[arg(long)]
        manter_aberto: bool,
        /// Solicita remover as anotações na prévia; confirmação exige releitura.
        #[arg(long)]
        remover_anotacoes: bool,
        /// Data programada de retorno (DD/MM/AAAA)
        #[arg(long, value_name = "DATA", conflicts_with = "retorno_dias", value_parser = crate::processo_prazo::data_do_prazo)]
        retorno_ate: Option<crate::unidade_retornos::DataCivil>,
        /// Prazo de retorno programado em dias (1..=999)
        #[arg(long, value_name = "DIAS", conflicts_with = "retorno_ate", value_parser = crate::processo_prazo::dias_do_prazo)]
        retorno_dias: Option<u16>,
        /// Conta --retorno-dias em dias úteis
        #[arg(long, requires = "retorno_dias", conflicts_with = "retorno_ate")]
        retorno_dias_uteis: bool,
        #[arg(long)]
        confirmar: bool,
    },
    /// Acompanhamento Especial: prévia e confirmação verificada por releitura
    Acompanhar {
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        numero: crate::processo::NumeroProcesso,
        /// Grupo exatamente como a tela do SEI oferece
        #[arg(long)]
        grupo: Option<String>,
        /// Texto livre da observação
        #[arg(long, conflicts_with = "deixar")]
        observacao: Option<String>,
        /// Retira acompanhamento (sem grupo, exige um único acompanhamento)
        #[arg(long)]
        deixar: bool,
        /// Confirma a escrita, inclusive retirada, com POST único e releitura
        #[arg(long)]
        confirmar: bool,
    },
    /// Atribui ou retira marcador id#nome (prévia e confirmação Web)
    Marcar {
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        numero: crate::processo::NumeroProcesso,
        #[arg(
            long,
            required_unless_present = "retirar",
            conflicts_with = "retirar",
            value_parser = crate::processo_marcar::interpretar_rotulo
        )]
        marcador: Option<crate::processo_marcar::Rotulo>,
        #[arg(long, conflicts_with = "marcador", value_parser = crate::processo_marcar::interpretar_rotulo)]
        retirar: Option<crate::processo_marcar::Rotulo>,
        #[arg(
            long,
            requires = "marcador",
            conflicts_with = "retirar",
            value_parser = crate::processo_marcar::texto_do_marcador
        )]
        texto: Option<String>,
        #[arg(long)]
        confirmar: bool,
    },
    Atribuir {
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        numero: crate::processo::NumeroProcesso,
        #[arg(long, required_unless_present = "remover", conflicts_with = "remover")]
        usuario: Option<String>,
        #[arg(long)]
        remover: bool,
        #[arg(long)]
        confirmar: bool,
    },
    Concluir {
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        numero: crate::processo::NumeroProcesso,
        #[arg(long)]
        confirmar: bool,
    },
    Reabrir {
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        numero: crate::processo::NumeroProcesso,
        #[arg(long)]
        confirmar: bool,
    },
    /// Lê, define ou exclui o controle de prazo do processo
    #[command(group(clap::ArgGroup::new("escrita_do_prazo").args(["ate", "dias", "excluir"])))]
    Prazo {
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        numero: crate::processo::NumeroProcesso,
        /// Data certa no formato DD/MM/AAAA
        #[arg(
            long,
            conflicts_with_all = ["dias", "excluir"],
            value_parser = crate::processo_prazo::data_do_prazo
        )]
        ate: Option<crate::unidade_retornos::DataCivil>,
        /// Dias corridos positivos (a contagem exata é do SEI)
        #[arg(long, conflicts_with = "excluir", value_parser = crate::processo_prazo::dias_do_prazo)]
        dias: Option<u16>,
        /// Remove o controle de prazo pela lista da unidade
        #[arg(long)]
        excluir: bool,
        /// Grava uma única vez e confere por releitura independente; exige
        /// --ate, --dias ou --excluir
        #[arg(long, requires = "escrita_do_prazo")]
        confirmar: bool,
    },
    /// Registra ciência do usuário no processo: prévia e um GET mutador conferido.
    Ciente {
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        numero: crate::processo::NumeroProcesso,
        #[arg(long)]
        confirmar: bool,
    },
    Sobrestar {
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        numero: crate::processo::NumeroProcesso,
        #[arg(long, value_parser = crate::processo_sobrestar::motivo_do_sobrestamento)]
        motivo: String,
        #[arg(long)]
        confirmar: bool,
    },
    Retomar {
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        numero: crate::processo::NumeroProcesso,
        #[arg(long)]
        confirmar: bool,
    },
    /// Relaciona ou desfaz vínculo entre processos (prévia e confirmação)
    Relacionar {
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        numero: crate::processo::NumeroProcesso,
        #[arg(long = "com", value_parser = crate::processo::NumeroProcesso::novo)]
        com: crate::processo::NumeroProcesso,
        #[arg(long)]
        remover: bool,
        #[arg(long)]
        confirmar: bool,
    },
    /// Prévia da anexação do processo NUP ao processo principal (--a).
    Anexar {
        #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
        numero: crate::processo::NumeroProcesso,
        #[arg(long, value_parser = crate::processo::NumeroProcesso::novo)]
        a: crate::processo::NumeroProcesso,
        #[arg(long)]
        confirmar: bool,
    },
}
