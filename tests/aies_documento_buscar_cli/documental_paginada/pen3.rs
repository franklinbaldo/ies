//! Pesquisa de documentos gerados por texto livre no PEN3 5.0.4.
//! Cada título corresponde a um documento, ainda que o processo se repita.
//! O documento aparece nas células esquerda e direita via documento_visualizar.
//! Cada registro traz um trecho e três metadados de Unidade, Inclusão e Usuário.

pub(super) const TEXTO: &str = "teste";
pub(super) const TOTAL: u64 = 33;
pub(super) const FAIXAS: [(u64, u64); 2] = [(1, 10), (11, 20)];
pub(super) const LINHAS: usize = 10;
pub(super) const PROCESSOS_DISTINTOS: [usize; 2] = [10, 9];
pub(super) const POSICOES_MESMO_PROCESSO_P2: [usize; 2] = [6, 7];

// O navegador envia q, a opção de documentos e a caixa de gerados.
// Órgão 0 e data I são os valores padrão. O POST também inclui campos
// vazios e os papéis do contato marcados sem contato selecionado.
pub(super) const POST_P1: &str = concat!(
    "hdnInfraTipoPagina=1&sbmPesquisar=Pesquisar&rdoPesquisarEm=D",
    "&chkSinDocumentosGerados=S&q=teste&selOrgaoPesquisa%5B%5D=0",
    "&txtUnidade=&hdnIdUnidade=&txtAssunto=",
    "&hdnIdAssunto=&txtAssinante=&hdnIdAssinante=",
    "&txtContato=&hdnIdContato=&chkSinInteressado=S",
    "&chkSinRemetente=S&chkSinDestinatario=S&txtDescricaoPesquisa=",
    "&txtObservacaoPesquisa=&txtProtocoloPesquisa=&selTipoProcedimentoPesquisa=",
    "&selSeriePesquisa=&txtNumeroDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=",
    "&txtDinValorInicio=&txtDinValorFim=&txtUsuarioGerador1=",
    "&hdnIdUsuarioGerador1=&txtUsuarioGerador2=&hdnIdUsuarioGerador2=",
    "&txtUsuarioGerador3=&hdnIdUsuarioGerador3=&txtDataInicio=",
    "&txtDataFim=&selData=I&hdnInicio=0",
);

// A paginação preserva os critérios, omite sbmPesquisar e usa hdnInicio=10.
pub(super) const POST_P2: &str = concat!(
    "hdnInfraTipoPagina=1&rdoPesquisarEm=D&chkSinDocumentosGerados=S",
    "&q=teste&selOrgaoPesquisa%5B%5D=0&txtUnidade=",
    "&hdnIdUnidade=&txtAssunto=&hdnIdAssunto=",
    "&txtAssinante=&hdnIdAssinante=&txtContato=",
    "&hdnIdContato=&chkSinInteressado=S&chkSinRemetente=S",
    "&chkSinDestinatario=S&txtDescricaoPesquisa=&txtObservacaoPesquisa=",
    "&txtProtocoloPesquisa=&selTipoProcedimentoPesquisa=&selSeriePesquisa=",
    "&txtNumeroDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=&txtDinValorInicio=",
    "&txtDinValorFim=&txtUsuarioGerador1=&hdnIdUsuarioGerador1=",
    "&txtUsuarioGerador2=&hdnIdUsuarioGerador2=&txtUsuarioGerador3=",
    "&hdnIdUsuarioGerador3=&txtDataInicio=&txtDataFim=",
    "&selData=I&hdnInicio=10",
);
