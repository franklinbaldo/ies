//! Pesquisa de processos por órgãos geradores no SEI 5.0.3 de Goiás.
//! Os POSTs conservam a ordem do formulário e omitem a caixa de restrição.

pub(super) const CGE: &str = "CGE";
pub(super) const CGE_ID: &str = "11867";
pub(super) const ABC: &str = "ABC";
pub(super) const ABC_ID: &str = "28";
pub(super) const DE: &str = "01/12/2026";
pub(super) const ATE: &str = "06/12/2026";
pub(super) const TIPO_DATA: &str = "I";

// Na última página, a faixa é deduzida do POST e das linhas observadas.
pub(super) const FAIXAS_CGE: [(u64, u64); 2] = [(1, 10), (11, 11)];
pub(super) const FAIXAS_CONJUNTO: [(u64, u64); 2] = [(1, 10), (11, 11)];

pub(super) const TOTAL_CGE: u64 = 11;
pub(super) const PROCESSOS_CGE: [&[u64]; 2] = [&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10], &[11]];

pub(super) const POST_CGE_P1: &str = concat!(
    "hdnInfraTipoPagina=1&sbmPesquisar=Pesquisar&rdoPesquisarEm=P&chkSinDocumentosGerados=S",
    "&chkSinDocumentosRecebidos=S&q=&selOrgaoPesquisa%5B%5D=11867&txtUnidade=&hdnIdUnidade=",
    "&txtAssunto=&hdnIdAssunto=&txtAssinante=&hdnIdAssinante=&txtContato=&hdnIdContato=",
    "&chkSinInteressado=S&chkSinRemetente=S&chkSinDestinatario=S&txtDescricaoPesquisa=",
    "&txtObservacaoPesquisa=&txtProtocoloPesquisa=&selTipoProcedimentoPesquisa=",
    "&selSeriePesquisa=&txtNumeroDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=",
    "&txtDinValorInicio=&txtDinValorFim=&txtUsuarioGerador1=&hdnIdUsuarioGerador1=",
    "&txtUsuarioGerador2=&hdnIdUsuarioGerador2=&txtUsuarioGerador3=&hdnIdUsuarioGerador3=",
    "&txtDataInicio=01%2F12%2F2026&txtDataFim=06%2F12%2F2026&selData=I&hdnInicio=0",
);

pub(super) const POST_CGE_P2: &str = concat!(
    "hdnInfraTipoPagina=1&rdoPesquisarEm=P&chkSinDocumentosGerados=S",
    "&chkSinDocumentosRecebidos=S&q=&selOrgaoPesquisa%5B%5D=11867&txtUnidade=&hdnIdUnidade=",
    "&txtAssunto=&hdnIdAssunto=&txtAssinante=&hdnIdAssinante=&txtContato=&hdnIdContato=",
    "&chkSinInteressado=S&chkSinRemetente=S&chkSinDestinatario=S&txtDescricaoPesquisa=",
    "&txtObservacaoPesquisa=&txtProtocoloPesquisa=&selTipoProcedimentoPesquisa=",
    "&selSeriePesquisa=&txtNumeroDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=",
    "&txtDinValorInicio=&txtDinValorFim=&txtUsuarioGerador1=&hdnIdUsuarioGerador1=",
    "&txtUsuarioGerador2=&hdnIdUsuarioGerador2=&txtUsuarioGerador3=&hdnIdUsuarioGerador3=",
    "&txtDataInicio=01%2F12%2F2026&txtDataFim=06%2F12%2F2026&selData=I&hdnInicio=10",
);

pub(super) const TOTAL_ABC: u64 = 0;

pub(super) const POST_ABC_P1: &str = concat!(
    "hdnInfraTipoPagina=1&sbmPesquisar=Pesquisar&rdoPesquisarEm=P&chkSinDocumentosGerados=S",
    "&chkSinDocumentosRecebidos=S&q=&selOrgaoPesquisa%5B%5D=28&txtUnidade=&hdnIdUnidade=",
    "&txtAssunto=&hdnIdAssunto=&txtAssinante=&hdnIdAssinante=&txtContato=&hdnIdContato=",
    "&chkSinInteressado=S&chkSinRemetente=S&chkSinDestinatario=S&txtDescricaoPesquisa=",
    "&txtObservacaoPesquisa=&txtProtocoloPesquisa=&selTipoProcedimentoPesquisa=",
    "&selSeriePesquisa=&txtNumeroDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=",
    "&txtDinValorInicio=&txtDinValorFim=&txtUsuarioGerador1=&hdnIdUsuarioGerador1=",
    "&txtUsuarioGerador2=&hdnIdUsuarioGerador2=&txtUsuarioGerador3=&hdnIdUsuarioGerador3=",
    "&txtDataInicio=01%2F12%2F2026&txtDataFim=06%2F12%2F2026&selData=I&hdnInicio=0",
);

pub(super) const TOTAL_CONJUNTO: u64 = 11;
pub(super) const PROCESSOS_CONJUNTO: [&[u64]; 2] = [&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10], &[11]];

pub(super) const POST_CONJUNTO_P1: &str = concat!(
    "hdnInfraTipoPagina=1&sbmPesquisar=Pesquisar&rdoPesquisarEm=P&chkSinDocumentosGerados=S",
    "&chkSinDocumentosRecebidos=S&q=&selOrgaoPesquisa%5B%5D=28&selOrgaoPesquisa%5B%5D=11867",
    "&txtUnidade=&hdnIdUnidade=&txtAssunto=&hdnIdAssunto=&txtAssinante=&hdnIdAssinante=",
    "&txtContato=&hdnIdContato=&chkSinInteressado=S&chkSinRemetente=S&chkSinDestinatario=S",
    "&txtDescricaoPesquisa=&txtObservacaoPesquisa=&txtProtocoloPesquisa=",
    "&selTipoProcedimentoPesquisa=&selSeriePesquisa=&txtNumeroDocumentoPesquisa=",
    "&txtNomeArvoreDocumentoPesquisa=&txtDinValorInicio=&txtDinValorFim=&txtUsuarioGerador1=",
    "&hdnIdUsuarioGerador1=&txtUsuarioGerador2=&hdnIdUsuarioGerador2=&txtUsuarioGerador3=",
    "&hdnIdUsuarioGerador3=&txtDataInicio=01%2F12%2F2026&txtDataFim=06%2F12%2F2026&selData=I",
    "&hdnInicio=0",
);

pub(super) const POST_CONJUNTO_P2: &str = concat!(
    "hdnInfraTipoPagina=1&rdoPesquisarEm=P&chkSinDocumentosGerados=S",
    "&chkSinDocumentosRecebidos=S&q=&selOrgaoPesquisa%5B%5D=28&selOrgaoPesquisa%5B%5D=11867",
    "&txtUnidade=&hdnIdUnidade=&txtAssunto=&hdnIdAssunto=&txtAssinante=&hdnIdAssinante=",
    "&txtContato=&hdnIdContato=&chkSinInteressado=S&chkSinRemetente=S&chkSinDestinatario=S",
    "&txtDescricaoPesquisa=&txtObservacaoPesquisa=&txtProtocoloPesquisa=",
    "&selTipoProcedimentoPesquisa=&selSeriePesquisa=&txtNumeroDocumentoPesquisa=",
    "&txtNomeArvoreDocumentoPesquisa=&txtDinValorInicio=&txtDinValorFim=&txtUsuarioGerador1=",
    "&hdnIdUsuarioGerador1=&txtUsuarioGerador2=&hdnIdUsuarioGerador2=&txtUsuarioGerador3=",
    "&hdnIdUsuarioGerador3=&txtDataInicio=01%2F12%2F2026&txtDataFim=06%2F12%2F2026&selData=I",
    "&hdnInicio=10",
);
