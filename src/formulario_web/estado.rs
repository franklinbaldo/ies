//! Estados de sessão e de processo alterados por formulários Web.
//! Evidência e política permanecem declaradas em cada operação.

/// Estado de sessão que uma operação pode alterar, mesmo quando consulta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EstadoDeSessao {
    PaginaOuFiltroLembrado,
    UnidadeAtual,
    PreferenciaDeVisualizacao,
    /// O login cria a sessão autenticada (cookies) no servidor.
    SessaoAutenticada,
    /// Acesso revalidado na sessao para um processo determinado.
    AcessoAoProcessoRevalidado,
}

/// Preferência persistente do usuário, que sobrevive à sessão.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PreferenciaDoUsuario {
    /// Colunas da visão detalhada (Nível de detalhe).
    ColunasDaVisaoDetalhada,
}

/// Estado do processo no SEI que uma escrita altera.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EstadoDoProcesso {
    /// O andamento aberto na unidade da sessão (concluir fecha).
    AndamentoAbertoNaUnidade,
    /// Ponto de controle selecionado e publicado no histórico do processo.
    PontoDeControleDoProcesso,
    /// A assinatura do usuário no documento (não se desfaz).
    AssinaturaDoDocumento,
    /// Inclusão de documento em bloco de assinatura, provada por releitura do detalhe.
    DocumentoIncluidoNoBloco,
    /// Texto de anotação de um documento em bloco de assinatura.
    AnotacaoDeDocumentoNoBloco,
    DocumentoRetiradoDoBloco,
    /// Associação processual ao bloco interno ou de reunião.
    ProcessoIncluidoNoBloco,
    /// Inclusão de documento interno, provada por releitura da árvore.
    DocumentoCriadoNoProcesso,
    /// O conteúdo de um documento foi editado e publicado em nova versão.
    DocumentoEditado,
    DocumentoEnviadoPorEmail,
    /// Cancelar documento altera o estado permanentemente.
    CancelamentoDoDocumento,
    AgendamentoDePublicacao,
    CancelamentoDoAgendamentoDePublicacao,
    /// Cancelamento de uma disponibilização externa, confirmado pela linha de acesso.
    CancelamentoDoAcessoExterno,
    LiberacaoDeAcessoExterno,
    LiberacaoDeAssinaturaExterna,
    /// Cancelamento de uma liberação de assinatura externa conferido na lista.
    CancelamentoDaAssinaturaExterna,
    /// Movimentação de um documento entre processos, conferida em ambas as árvores.
    DocumentoMovido,
    /// As unidades com o processo aberto (enviar abre no destino e, sem
    /// "manter aberto", fecha na da sessão).
    UnidadesComOProcessoAberto,
    /// Registro de uma linha nova no histórico do processo.
    AndamentoNoHistorico,
    /// Comentário associado à identidade do processo.
    ComentarioNoProcesso,
    /// Comentário publicado na lista do documento pela relação protocolar.
    ComentarioNoDocumento,
    /// Inclusão ou remoção de Acompanhamento Especial na unidade.
    AcompanhamentoEspecial,
    /// Cadastro de novo processo na unidade ativa, com identidade conferida.
    ProcessoCriadoNaUnidade,
    /// Especificação cadastral do processo, confirmada por releitura.
    CadastroAlterado,
    /// Cadastro de bloco de assinatura na unidade, confirmado na lista.
    BlocoCriadoNaUnidade,
    /// Destino acrescentado a bloco, com cadastro e membros conferidos.
    DestinoAcrescentadoAoBloco,
    /// Transição sintética de Gerado para Disponibilizado.
    BlocoDisponibilizado,
    /// Transição sintética de Disponibilizado para Gerado.
    DisponibilizacaoDoBlocoCancelada,
    /// Retirada de bloco recebido no cenário sintético.
    BlocoDevolvido,
    /// Transição de Gerado para Concluído na bancada sintética.
    BlocoConcluido,
    /// Exclusão de bloco de assinatura vazio na bancada sintética.
    BlocoExcluido,
    /// Cadastro de grupo de envio na unidade, conferido pela releitura.
    GrupoEnvioCriadoNaUnidade,
    /// Cadastro de grupo de blocos, conferido na unidade ativa.
    GrupoBlocoCriadoNaUnidade,
    /// Nome do mesmo grupo de blocos conferido na unidade ativa.
    GrupoBlocoAlteradoNaUnidade,
    /// Exclusão do grupo de blocos E releitura integral da unidade ativa.
    GrupoBlocoExcluidoNaUnidade,
    /// Exclusão singular do grupo de contatos, conferida no catálogo da unidade.
    GrupoContatoExcluidoNaUnidade,
    /// Cadastro de grupo de contatos, com o ID e os membros relidos.
    GrupoContatoCriadoNaUnidade,
    /// Alteração da descrição e do membro do mesmo grupo de contatos.
    GrupoContatoAlteradoNaUnidade,
    /// Alteração de grupo de envio, ainda sem confirmação nesta fatia WIP.
    GrupoEnvioAlteradoNaUnidade,
    /// Exclusão sintética confirmada por ausência em catálogo integral.
    GrupoEnvioExcluidoNaUnidade,
    /// Sobrestar ou remover o sobrestamento de um processo.
    Sobrestamento,
    /// Atribuição de um processo a usuário da unidade, ou sua remoção.
    AtribuicaoNaUnidade,
    /// Associações de marcadores observadas no processo e na unidade.
    MarcadoresNoProcesso,
    /// Texto e prioridade da anotação registrada na unidade do processo.
    AnotacaoNaUnidade,
    /// Anexação de um processo a outro, potencialmente irreversível.
    AnexacaoDeProcesso,
    /// Vínculo entre processos, incluindo sua remoção.
    RelacionamentosDoProcesso,
    /// Data de vencimento do controle de prazo.
    ControleDePrazo,
}
