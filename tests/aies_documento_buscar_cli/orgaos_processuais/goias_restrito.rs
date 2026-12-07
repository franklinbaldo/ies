//! POSTs da pesquisa processual de Goiás com a caixa de restrição marcada.

pub(super) const POST_CGE_P1: &str = concat!(
    "hdnInfraTipoPagina=1&sbmPesquisar=Pesquisar&rdoPesquisarEm=P",
    "&chkSinDocumentosGerados=S&chkSinDocumentosRecebidos=S&q=",
    "&selOrgaoPesquisa%5B%5D=11867&chkSinRestringirOrgao=S&txtUnidade=&hdnIdUnidade=",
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
    "&chkSinDocumentosRecebidos=S&q=&selOrgaoPesquisa%5B%5D=11867&chkSinRestringirOrgao=S",
    "&txtUnidade=&hdnIdUnidade=&txtAssunto=&hdnIdAssunto=&txtAssinante=&hdnIdAssinante=",
    "&txtContato=&hdnIdContato=&chkSinInteressado=S&chkSinRemetente=S",
    "&chkSinDestinatario=S&txtDescricaoPesquisa=&txtObservacaoPesquisa=",
    "&txtProtocoloPesquisa=&selTipoProcedimentoPesquisa=&selSeriePesquisa=",
    "&txtNumeroDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=&txtDinValorInicio=",
    "&txtDinValorFim=&txtUsuarioGerador1=&hdnIdUsuarioGerador1=&txtUsuarioGerador2=",
    "&hdnIdUsuarioGerador2=&txtUsuarioGerador3=&hdnIdUsuarioGerador3=",
    "&txtDataInicio=01%2F12%2F2026&txtDataFim=06%2F12%2F2026&selData=I&hdnInicio=10",
);

pub(super) const POST_ABC_P1: &str = concat!(
    "hdnInfraTipoPagina=1&sbmPesquisar=Pesquisar&rdoPesquisarEm=P",
    "&chkSinDocumentosGerados=S&chkSinDocumentosRecebidos=S&q=&selOrgaoPesquisa%5B%5D=28",
    "&chkSinRestringirOrgao=S&txtUnidade=&hdnIdUnidade=&txtAssunto=&hdnIdAssunto=",
    "&txtAssinante=&hdnIdAssinante=&txtContato=&hdnIdContato=&chkSinInteressado=S",
    "&chkSinRemetente=S&chkSinDestinatario=S&txtDescricaoPesquisa=&txtObservacaoPesquisa=",
    "&txtProtocoloPesquisa=&selTipoProcedimentoPesquisa=&selSeriePesquisa=",
    "&txtNumeroDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=&txtDinValorInicio=",
    "&txtDinValorFim=&txtUsuarioGerador1=&hdnIdUsuarioGerador1=&txtUsuarioGerador2=",
    "&hdnIdUsuarioGerador2=&txtUsuarioGerador3=&hdnIdUsuarioGerador3=",
    "&txtDataInicio=01%2F12%2F2026&txtDataFim=06%2F12%2F2026&selData=I&hdnInicio=0",
);
