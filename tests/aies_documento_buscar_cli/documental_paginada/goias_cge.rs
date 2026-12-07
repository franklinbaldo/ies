//! Coorte documental gerada pelo órgão CGE no SEI 5.0.3 de Goiás.

pub(super) const ORGAO: &str = "CGE";
pub(super) const ORGAO_ID: &str = "11867";
pub(super) const FAIXAS: [(u64, u64); 2] = [(1, 10), (11, 20)];
pub(super) const TOTAL: u64 = 60;

// Cada processo recebe um número na primeira aparição nas duas páginas.
pub(super) const PROCESSOS_POR_LINHA: [[u64; 10]; 2] = [
    [1, 2, 3, 4, 5, 6, 5, 7, 5, 4],
    [8, 5, 9, 10, 11, 11, 12, 13, 14, 15],
];

pub(super) const POST_P1: &str = concat!(
    "hdnInfraTipoPagina=1&sbmPesquisar=Pesquisar&rdoPesquisarEm=D&chkSinDocumentosGerados=S",
    "&q=oficio&selOrgaoPesquisa%5B%5D=11867&chkSinRestringirOrgao=S&txtUnidade=&hdnIdUnidade=",
    "&txtAssunto=&hdnIdAssunto=&txtAssinante=&hdnIdAssinante=&txtContato=&hdnIdContato=",
    "&chkSinInteressado=S&chkSinRemetente=S&chkSinDestinatario=S&txtDescricaoPesquisa=",
    "&txtObservacaoPesquisa=&txtProtocoloPesquisa=&selTipoProcedimentoPesquisa=",
    "&selSeriePesquisa=&txtNumeroDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=",
    "&txtDinValorInicio=&txtDinValorFim=&txtUsuarioGerador1=&hdnIdUsuarioGerador1=",
    "&txtUsuarioGerador2=&hdnIdUsuarioGerador2=&txtUsuarioGerador3=&hdnIdUsuarioGerador3=",
    "&txtDataInicio=01%2F01%2F2026&txtDataFim=07%2F12%2F2026&selData=G&hdnInicio=0",
);

pub(super) const POST_P2: &str = concat!(
    "hdnInfraTipoPagina=1&rdoPesquisarEm=D&chkSinDocumentosGerados=S&q=oficio",
    "&selOrgaoPesquisa%5B%5D=11867&chkSinRestringirOrgao=S&txtUnidade=&hdnIdUnidade=",
    "&txtAssunto=&hdnIdAssunto=&txtAssinante=&hdnIdAssinante=&txtContato=&hdnIdContato=",
    "&chkSinInteressado=S&chkSinRemetente=S&chkSinDestinatario=S&txtDescricaoPesquisa=",
    "&txtObservacaoPesquisa=&txtProtocoloPesquisa=&selTipoProcedimentoPesquisa=",
    "&selSeriePesquisa=&txtNumeroDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=",
    "&txtDinValorInicio=&txtDinValorFim=&txtUsuarioGerador1=&hdnIdUsuarioGerador1=",
    "&txtUsuarioGerador2=&hdnIdUsuarioGerador2=&txtUsuarioGerador3=&hdnIdUsuarioGerador3=",
    "&txtDataInicio=01%2F01%2F2026&txtDataFim=07%2F12%2F2026&selData=G&hdnInicio=10",
);
