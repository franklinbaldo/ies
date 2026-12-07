//! Pesquisa comparada por número próprio e nome na árvore no PEN3 5.0.4.
//! A busca por número próprio retornou dois documentos em dois processos.
//! A busca pelo mesmo texto em nome na árvore retornou zero explícito.

pub(super) const TERMO: &str = "2";
pub(super) const TOTAL_NUMERO: u64 = 2;
pub(super) const FAIXA_NUMERO: (u64, u64) = (1, 2);
pub(super) const PROCESSOS_NUMERO: &[u64] = &[1, 2];

// Os POSTs têm a ordem original e diferem somente pela posição do critério.
// O navegador mantém q, protocolo e os demais critérios vazios.
pub(super) const POST_NUMERO: &str = concat!(
    "hdnInfraTipoPagina=1&sbmPesquisar=Pesquisar&rdoPesquisarEm=D",
    "&chkSinDocumentosGerados=S&q=&selOrgaoPesquisa%5B%5D=0",
    "&txtUnidade=&hdnIdUnidade=&txtAssunto=",
    "&hdnIdAssunto=&txtAssinante=&hdnIdAssinante=",
    "&txtContato=&hdnIdContato=&chkSinInteressado=S",
    "&chkSinRemetente=S&chkSinDestinatario=S&txtDescricaoPesquisa=",
    "&txtObservacaoPesquisa=&txtProtocoloPesquisa=&selTipoProcedimentoPesquisa=",
    "&selSeriePesquisa=&txtNumeroDocumentoPesquisa=2&txtNomeArvoreDocumentoPesquisa=",
    "&txtDinValorInicio=&txtDinValorFim=&txtUsuarioGerador1=",
    "&hdnIdUsuarioGerador1=&txtUsuarioGerador2=&hdnIdUsuarioGerador2=",
    "&txtUsuarioGerador3=&hdnIdUsuarioGerador3=&txtDataInicio=",
    "&txtDataFim=&selData=I&hdnInicio=0",
);

pub(super) const POST_NOME: &str = concat!(
    "hdnInfraTipoPagina=1&sbmPesquisar=Pesquisar&rdoPesquisarEm=D",
    "&chkSinDocumentosGerados=S&q=&selOrgaoPesquisa%5B%5D=0",
    "&txtUnidade=&hdnIdUnidade=&txtAssunto=",
    "&hdnIdAssunto=&txtAssinante=&hdnIdAssinante=",
    "&txtContato=&hdnIdContato=&chkSinInteressado=S",
    "&chkSinRemetente=S&chkSinDestinatario=S&txtDescricaoPesquisa=",
    "&txtObservacaoPesquisa=&txtProtocoloPesquisa=&selTipoProcedimentoPesquisa=",
    "&selSeriePesquisa=&txtNumeroDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=2",
    "&txtDinValorInicio=&txtDinValorFim=&txtUsuarioGerador1=",
    "&hdnIdUsuarioGerador1=&txtUsuarioGerador2=&hdnIdUsuarioGerador2=",
    "&txtUsuarioGerador3=&hdnIdUsuarioGerador3=&txtDataInicio=",
    "&txtDataFim=&selData=I&hdnInicio=0",
);
