//! Argumentos do subcomando de documento separados de main.rs para respeitar 20 KB.
use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub(crate) enum DocumentoAcao {
    /// Inclui um documento interno em cada processo selecionado na caixa.
    Incluir(crate::documento_incluir::ArgsIncluirDocumento),

    /// Prévia da exclusão irreversível de documento quando oferecida pelo SEI.
    Excluir {
        #[arg(value_parser = crate::documento::NumeroDocumento::novo)]
        numero: crate::documento::NumeroDocumento,
        #[arg(long)]
        confirmar: bool,
    },
    /// Prepara o envio do documento por e-mail e, quando confirmado, relê o histórico.
    EnviarEmail(crate::documento_email::DocumentoEnviarEmailArgs),
    /// Lista os comentários publicados para o documento.
    Comentarios {
        #[arg(value_parser = crate::documento::NumeroDocumento::novo)]
        numero: crate::documento::NumeroDocumento,
        /// Número da página (1-based) quando a lista estiver paginada
        #[arg(long, value_name = "N", value_parser = clap::value_parser!(u32).range(1..))]
        pagina: Option<u32>,
        /// Lê todas as páginas publicadas até o fim e restaura a página inicial
        #[arg(long, conflicts_with = "pagina")]
        todas: bool,
    },
    /// Adiciona um comentário ao documento e confere a lista relida.
    Comentar {
        #[arg(value_parser = crate::documento::NumeroDocumento::novo)]
        numero: crate::documento::NumeroDocumento,
        #[arg(long, value_parser = crate::processo_comentar_web::texto_do_comentario)]
        texto: String,
        #[arg(long)]
        confirmar: bool,
    },
    /// Altera propriedades cadastrais do documento.
    #[command(group(
        clap::ArgGroup::new("alteracao")
            .required(true)
            .multiple(true)
            .args([
                "descricao",
                "observacao",
                "nome_arvore",
                "numero_documento",
                "data",
                "nivel",
                "interessado",
                "retirar_interessado",
                "destinatario",
                "retirar_destinatario",
                "assunto",
                "retirar_assunto",
                "remetente",
            ])
    ))]
    Alterar {
        #[arg(value_parser = crate::documento::NumeroDocumento::novo)]
        numero: crate::documento::NumeroDocumento,
        /// Descrição cadastrada para o documento.
        #[arg(long)]
        descricao: Option<String>,
        /// Observação do cadastro; texto vazio limpa o campo.
        #[arg(long)]
        observacao: Option<String>,
        /// Nome exibido na árvore do processo; texto vazio limpa o campo.
        #[arg(long)]
        nome_arvore: Option<String>,
        /// Número próprio do documento (`txtNumero`); texto vazio limpa o campo.
        #[arg(long = "numero", value_name = "TEXTO")]
        numero_documento: Option<String>,
        /// Data de elaboração (`txtDataElaboracao`) em DD/MM/AAAA.
        #[arg(long, value_name = "DD/MM/AAAA", value_parser = crate::pesquisa_web::filtros::data_da_cli)]
        data: Option<crate::unidade_retornos::DataCivil>,
        /// Nível de acesso (público ou restrito; confirmação com --confirmar).
        #[arg(long, value_enum)]
        nivel: Option<crate::dominio::NivelDeCriacao>,
        /// Hipótese exata ID#NOME, obrigatória para nível restrito.
        #[arg(long, requires = "nivel")]
        hipotese_legal: Option<String>,
        #[command(flatten)]
        participantes: crate::propriedades_documento::alterar::AlterarParticipantesArgs,
        #[arg(long)]
        confirmar: bool,
    },
    /// Lista liberações de assinatura externa do documento.
    AssinaturasExternas {
        #[arg(value_parser = crate::documento::NumeroDocumento::novo)]
        numero: crate::documento::NumeroDocumento,
    },
    /// Libera o documento para assinatura por um usuário externo cadastrado.
    LiberarAssinaturaExterna {
        #[arg(value_parser = crate::documento::NumeroDocumento::novo)]
        numero: crate::documento::NumeroDocumento,
        /// E-mail exato do usuário externo cadastrado.
        #[arg(long)]
        usuario: String,
        /// Prazo de validade em dias.
        #[arg(long, value_parser = clap::value_parser!(u16).range(1..=9999))]
        dias: u16,
        /// Remetente da unidade, quando a tela oferece mais de uma opção.
        #[arg(long)]
        de: Option<String>,
        /// Envia uma liberação e confere a lista relida.
        #[arg(long)]
        confirmar: bool,
    },
    /// Prepara o cancelamento de uma liberação e confere o resultado na lista.
    CancelarAssinaturaExterna {
        #[arg(value_parser = crate::documento::NumeroDocumento::novo)]
        numero: crate::documento::NumeroDocumento,
        /// ID exibido por assinaturas-externas.
        #[arg(long)]
        acesso: String,
        #[arg(long)]
        motivo: String,
        #[arg(long)]
        confirmar: bool,
    },
    /// Lista as publicações que o SEI oferece na barra do documento.
    ListarPublicacoes {
        #[arg(value_parser = crate::documento::NumeroDocumento::novo)]
        numero: crate::documento::NumeroDocumento,
    },
    /// Lista as versões que o SEI publica na barra do documento.
    ListarVersoes {
        #[arg(value_parser = crate::documento::NumeroDocumento::novo)]
        numero: crate::documento::NumeroDocumento,
    },
    /// Cria documento interno relacionado a uma publicação na árvore.
    CriarRelacionada {
        #[arg(value_parser = crate::documento::NumeroDocumento::novo)]
        numero: crate::documento::NumeroDocumento,
        #[arg(long, required = true, value_name = "NUP", value_parser = crate::processo::NumeroProcesso::novo)]
        processo: crate::processo::NumeroProcesso,
        #[arg(long)]
        descricao: Option<String>,
        /// Número ou código de identificação do documento (`txtNumero`).
        #[arg(long = "numero", value_name = "TEXTO", value_parser = crate::documento_criar_cli::texto_campo_livre)]
        numero_documento: Option<String>,
        /// Complemento de exibição na árvore do processo (`txtNomeArvore`).
        #[arg(long, value_name = "TEXTO", value_parser = crate::documento_criar_cli::texto_campo_livre)]
        nome_arvore: Option<String>,
        /// Observações internas da unidade no cadastro (`txaObservacoes`).
        #[arg(long, value_name = "TEXTO", value_parser = crate::documento_criar_cli::texto_observacao)]
        observacao: Option<String>,
        #[arg(long, value_enum)]
        nivel: Option<crate::dominio::NivelDeAcesso>,
        /// Hipótese legal exatamente como publicada pelo SEI (`ID#NOME`), apenas com `--nivel restrito`.
        #[arg(long, requires = "nivel", value_name = "ID#NOME", value_parser = crate::processo_criar_cli::hipotese_legal)]
        hipotese_legal: Option<String>,
        /// Resolve o nome exato de um texto padrão e aplica na criação.
        #[arg(long, value_name = "NOME")]
        texto_padrao: Option<String>,
        /// Confere a oferta de modelo manual e aplica o número-base na criação.
        #[arg(
            long,
            conflicts_with = "texto_padrao",
            value_name = "NUMERO",
            value_parser = crate::documento::NumeroDocumento::novo
        )]
        modelo: Option<crate::documento::NumeroDocumento>,
        /// Prepara a cópia editável HTML no diretório informado após `--confirmar`.
        #[arg(long, value_name = "PASTA")]
        copia_editavel: Option<std::path::PathBuf>,
        /// Cria e confere o documento na árvore relida.
        #[arg(long)]
        confirmar: bool,
    },
    /// Agenda uma publicação no veículo ofertado, com prévia por padrão.
    AgendarPublicacao {
        #[arg(value_parser = crate::documento::NumeroDocumento::novo)]
        numero: crate::documento::NumeroDocumento,
        #[arg(long, value_parser = crate::documento_publicacoes::data_da_publicacao)]
        data: crate::unidade_retornos::DataCivil,
        #[arg(long)]
        resumo: String,
        #[arg(long)]
        veiculo: Option<String>,
        #[arg(long, default_value = "Publicação")]
        motivo: String,
        #[arg(long)]
        confirmar: bool,
    },
    /// Cancela o último agendamento do documento, com prévia por padrão.
    CancelarPublicacao {
        #[arg(value_parser = crate::documento::NumeroDocumento::novo)]
        numero: crate::documento::NumeroDocumento,
        /// ID do agendamento publicado na linha
        #[arg(long, value_parser = crate::documento_publicacoes::id_da_publicacao)]
        publicacao: String,
        /// Envia um POST e confere pela árvore relida
        #[arg(long)]
        confirmar: bool,
    },
    /// Inventaria candidatos no HTML editorial local, sem sessão, vínculos ou escrita.
    Referencias {
        #[arg(long, value_name = "HTML")]
        arquivo: std::path::PathBuf,
        /// Exclui a grafia literal do próprio documento.
        #[arg(long)]
        proprio: Option<String>,
        /// Exclui a grafia literal do processo corrente.
        #[arg(long)]
        nup: Option<String>,
    },
    /// Inclui documento externo: inspeção local, prévia Web (--consultar-sei) ou gravação (--confirmar).
    IncluirExterno {
        #[arg(long, required = true, value_name = "NUP", value_parser = crate::processo::NumeroProcesso::novo)]
        processo: crate::processo::NumeroProcesso,
        #[arg(long, required = true, value_name = "ARQUIVO")]
        arquivo: Vec<std::path::PathBuf>,
        #[arg(long, required = true, value_name = "TIPO", value_parser = crate::documento_externo_incluir_cli::tipo_externo)]
        tipo: String,
        #[arg(long, value_enum, default_value = "nato-digital")]
        formato: crate::documento_externo_incluir::cadastro_envio::FormatoExterno,
        /// Tipo de conferência para `--formato digitalizado` (ID ou nome exato servido pelo SEI).
        #[arg(long, value_name = "CONFERENCIA", value_parser = crate::documento_externo_incluir_cli::tipo_externo)]
        tipo_conferencia: Option<String>,
        /// Data do documento (DD/MM/AAAA); sem ela usa a data do recibo de upload.
        #[arg(long, value_name = "DATA", value_parser = crate::processo_prazo::data_do_prazo)]
        data: Option<crate::unidade_retornos::DataCivil>,
        #[arg(long, value_name = "NUMERO", value_parser = crate::documento_externo_incluir_cli::tipo_externo)]
        numero_documento: Option<String>,
        #[arg(long, value_name = "TEXTO", value_parser = crate::documento_externo_incluir_cli::tipo_externo)]
        nome_na_arvore: Option<String>,
        #[arg(long, value_name = "TEXTO", value_parser = crate::documento_externo_incluir_cli::tipo_externo)]
        observacao: Option<String>,
        #[arg(long, value_enum, default_value = "publico")]
        nivel: crate::dominio::NivelDeCriacao,
        /// Hipótese legal exatamente como publicada pelo SEI (`ID#NOME`), apenas com `--nivel restrito`.
        #[arg(long, value_name = "ID#NOME", value_parser = crate::processo_criar_cli::hipotese_legal)]
        hipotese_legal: Option<String>,
        /// Consulta a lista e o cadastro externo no SEI (sem upload nem escrita).
        #[arg(long, conflicts_with = "confirmar")]
        consultar_sei: bool,
        /// Envia o arquivo e cadastra o documento, uma única vez, com releitura independente
        #[arg(long)]
        confirmar: bool,
    },
    /// Prévia e ciência do usuário da sessão no documento (GET único, releitura).
    Ciente {
        #[arg(value_parser = crate::documento::NumeroDocumento::novo)]
        numero: crate::documento::NumeroDocumento,
        #[arg(long)]
        confirmar: bool,
    },
    /// Inclui documento interno: confirma por releitura e prepara a cópia editável.
    Criar {
        #[arg(long, required = true, value_parser = crate::processo::NumeroProcesso::novo)]
        processo: crate::processo::NumeroProcesso,
        #[arg(long, required = true, value_parser = crate::documento_criar_cli::tipo_de_documento)]
        tipo: String,
        #[arg(long)]
        descricao: Option<String>,
        /// Número ou código de identificação do documento (`txtNumero`).
        #[arg(long, value_name = "TEXTO", value_parser = crate::documento_criar_cli::texto_campo_livre)]
        numero: Option<String>,
        /// Complemento de exibição na árvore do processo (`txtNomeArvore`).
        #[arg(long, value_name = "TEXTO", value_parser = crate::documento_criar_cli::texto_campo_livre)]
        nome_arvore: Option<String>,
        /// Observações internas da unidade no cadastro (`txaObservacoes`).
        #[arg(long, value_name = "TEXTO", value_parser = crate::documento_criar_cli::texto_observacao)]
        observacao: Option<String>,
        #[arg(long, value_enum)]
        nivel: Option<crate::dominio::NivelDeAcesso>,
        /// Hipótese legal exatamente como publicada pelo SEI (`ID#NOME`), apenas com `--nivel restrito`.
        #[arg(long, requires = "nivel", value_name = "ID#NOME", value_parser = crate::processo_criar_cli::hipotese_legal)]
        hipotese_legal: Option<String>,
        /// Resolve o nome exato de um texto padrão e aplica na criação.
        #[arg(long, value_name = "NOME")]
        texto_padrao: Option<String>,
        /// Confere a oferta de modelo manual e aplica o número-base na criação.
        #[arg(
            long,
            conflicts_with = "texto_padrao",
            value_name = "NUMERO",
            value_parser = crate::documento::NumeroDocumento::novo
        )]
        modelo: Option<crate::documento::NumeroDocumento>,
        /// Prepara a cópia editável HTML no diretório informado após `--confirmar`.
        #[arg(long, value_name = "PASTA")]
        copia_editavel: Option<std::path::PathBuf>,
        /// Cria uma vez no SEI e prepara os arquivos HTML no diretório escolhido.
        #[arg(long)]
        confirmar: bool,
    },
    /// Prévia de cópia local; confirma pelo editor publicado no SEI.
    Salvar {
        #[arg(value_parser = crate::documento::NumeroDocumento::novo)]
        numero: crate::documento::NumeroDocumento,
        #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
        versao: Option<u32>,
        #[arg(long)]
        confirmar: bool,
        /// Consulta as referências citadas e insere vínculos no corpo ao confirmar
        #[arg(long)]
        vincular_referencias: bool,
        /// Lista as cópias locais versionadas sem consultar o SEI
        #[arg(long, conflicts_with_all = ["versao", "confirmar", "vincular_referencias"])]
        listar_copias: bool,
    },
    /// Pesquisa documento na Web (GET, GET e POST); com --pagina N, mais um POST
    Buscar {
        #[command(flatten)]
        continuacao: crate::pesquisa_web::continuacao::Opcoes,
        /// Número SEI exato ou parcial, como digitado no campo Protocolo
        #[arg(value_parser = crate::documento_buscar_cli::termo_de_documento)]
        termo: Option<String>,
        /// Texto livre no conteúdo, distinto do campo Protocolo
        #[arg(long, value_name = "TEXTO", value_parser = crate::documento_buscar_cli::termo_de_documento)]
        texto: Option<String>,
        /// Número próprio do documento, distinto do número SEI
        #[arg(long, value_name = "NUMERO", value_parser = crate::pesquisa_web::filtros::texto_da_cli)]
        numero_documento: Option<String>,
        /// Nome do documento na árvore, distinto do conteúdo e do número próprio
        #[arg(long, value_name = "TEXTO", value_parser = crate::pesquisa_web::filtros::texto_da_cli)]
        nome_na_arvore: Option<String>,
        /// Escopo de documentos, distinto da série (--tipo).
        #[arg(long, value_enum)]
        tipo_documental: Option<crate::pesquisa_web::filtros::TipoDocumental>,
        /// Pede a página N do resultado (um POST que altera a página lembrada)
        #[arg(
            long,
            value_name = "N",
            value_parser = clap::value_parser!(u32).range(1..)
        )]
        pagina: Option<u32>,
        /// Percorre sequencialmente todas as páginas do resultado na mesma sessão
        #[arg(long, conflicts_with_all = ["pagina", "continuar"])]
        todas: bool,
        /// Tipo exato da lista publicada na tela
        #[arg(long, value_name = "TIPO")]
        tipo: Option<String>,
        /// Assunto oferecido pelo autocomplete da pesquisa.
        #[arg(long, value_name = "TEXTO", value_parser = crate::pesquisa_web::filtros::texto_da_cli)]
        assunto: Option<String>,
        /// Especificação ou descrição pesquisada pelo SEI.
        #[arg(long, value_name = "TEXTO", value_parser = crate::pesquisa_web::filtros::texto_da_cli)]
        descricao: Option<String>,
        /// Observação pesquisada pelo SEI.
        #[arg(long, value_name = "TEXTO", value_parser = crate::pesquisa_web::filtros::texto_da_cli)]
        observacao: Option<String>,
        #[command(flatten)]
        avancados: Box<crate::pesquisa_web::avancados::OpcoesAvancadas>,
        /// Data inicial no formato DD/MM/AAAA
        #[arg(long, value_name = "DD/MM/AAAA", value_parser = crate::pesquisa_web::filtros::data_da_cli)]
        de: Option<crate::unidade_retornos::DataCivil>,
        /// Data final no formato DD/MM/AAAA
        #[arg(long, value_name = "DD/MM/AAAA", value_parser = crate::pesquisa_web::filtros::data_da_cli)]
        ate: Option<crate::unidade_retornos::DataCivil>,
    },
    /// Move documento para outro processo; prévia e confirmação com releitura bilateral
    Mover {
        #[arg(value_parser = crate::documento::NumeroDocumento::novo)]
        numero: crate::documento::NumeroDocumento,
        #[arg(long, value_parser = crate::processo::NumeroProcesso::novo)]
        para: crate::processo::NumeroProcesso,
        #[arg(long)]
        motivo: String,
        #[arg(long)]
        confirmar: bool,
    },
    /// Cancela um documento com motivo, prévia e confirmação irreversível
    Cancelar {
        #[arg(value_parser = crate::documento::NumeroDocumento::novo)]
        numero: crate::documento::NumeroDocumento,
        #[arg(long, required = true)]
        motivo: String,
        #[arg(long)]
        confirmar: bool,
    },
    /// Assina com a senha do login (`IES_CREDENCIAIS_FILE`); prévia sem POST
    Assinar {
        #[arg(value_parser = crate::documento::NumeroDocumento::novo)]
        numero: crate::documento::NumeroDocumento,
        /// Cargo/função exatamente como uma opção da tela de assinatura
        #[arg(long, value_name = "TEXTO")]
        cargo: Option<String>,
        /// Assina (não se desfaz); exige --cargo
        #[arg(long, requires = "cargo")]
        confirmar: bool,
    },
    /// Adiciona o documento aos Favoritos; sem --confirmar, só prévia
    Favoritar(crate::favoritos::cli::FavoritarDocumento),
}
