//! Pesquisa documental por descrição e observação no PEN3 5.0.4.
//! Só a consulta por descrição publicou quatro linhas e nenhum paginador.
//! Os processos são numerados pela ordem da primeira aparição no resultado.

pub(super) const DESCRICAO: &str = "teste";
pub(super) const OBSERVACAO: &str = "teste";
pub(super) const TOTAL_DESCRICAO: u64 = 4;
pub(super) const FAIXAS_DESCRICAO: &[(u64, u64)] = &[(1, 4)];
pub(super) const PROCESSOS_DESCRICAO: &[&[u64]] = &[&[1, 2, 3, 4]];

// Os pares retêm a ordem original. O navegador preenche os controles
// vazios e os papéis de contato marcados, sem selecionar contato.
pub(super) const POST_DESCRICAO_P1: &str = concat!(
    "hdnInfraTipoPagina=1&sbmPesquisar=Pesquisar&rdoPesquisarEm=D",
    "&chkSinDocumentosGerados=S&q=&selOrgaoPesquisa%5B%5D=0",
    "&txtUnidade=&hdnIdUnidade=&txtAssunto=",
    "&hdnIdAssunto=&txtAssinante=&hdnIdAssinante=",
    "&txtContato=&hdnIdContato=&chkSinInteressado=S",
    "&chkSinRemetente=S&chkSinDestinatario=S&txtDescricaoPesquisa=teste",
    "&txtObservacaoPesquisa=&txtProtocoloPesquisa=&selTipoProcedimentoPesquisa=",
    "&selSeriePesquisa=&txtNumeroDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=",
    "&txtDinValorInicio=&txtDinValorFim=&txtUsuarioGerador1=",
    "&hdnIdUsuarioGerador1=&txtUsuarioGerador2=&hdnIdUsuarioGerador2=",
    "&txtUsuarioGerador3=&hdnIdUsuarioGerador3=&txtDataInicio=",
    "&txtDataFim=&selData=I&hdnInicio=0",
);

pub(super) const POST_OBSERVACAO_ZERO: &str = concat!(
    "hdnInfraTipoPagina=1&sbmPesquisar=Pesquisar&rdoPesquisarEm=D",
    "&chkSinDocumentosGerados=S&q=&selOrgaoPesquisa%5B%5D=0",
    "&txtUnidade=&hdnIdUnidade=&txtAssunto=",
    "&hdnIdAssunto=&txtAssinante=&hdnIdAssinante=",
    "&txtContato=&hdnIdContato=&chkSinInteressado=S",
    "&chkSinRemetente=S&chkSinDestinatario=S&txtDescricaoPesquisa=",
    "&txtObservacaoPesquisa=teste&txtProtocoloPesquisa=&selTipoProcedimentoPesquisa=",
    "&selSeriePesquisa=&txtNumeroDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=",
    "&txtDinValorInicio=&txtDinValorFim=&txtUsuarioGerador1=",
    "&hdnIdUsuarioGerador1=&txtUsuarioGerador2=&hdnIdUsuarioGerador2=",
    "&txtUsuarioGerador3=&hdnIdUsuarioGerador3=&txtDataInicio=",
    "&txtDataFim=&selData=I&hdnInicio=0",
);

pub(super) const POST_DESCRICAO_OBSERVACAO_ZERO: &str = concat!(
    "hdnInfraTipoPagina=1&sbmPesquisar=Pesquisar&rdoPesquisarEm=D",
    "&chkSinDocumentosGerados=S&q=&selOrgaoPesquisa%5B%5D=0",
    "&txtUnidade=&hdnIdUnidade=&txtAssunto=",
    "&hdnIdAssunto=&txtAssinante=&hdnIdAssinante=",
    "&txtContato=&hdnIdContato=&chkSinInteressado=S",
    "&chkSinRemetente=S&chkSinDestinatario=S&txtDescricaoPesquisa=teste",
    "&txtObservacaoPesquisa=teste&txtProtocoloPesquisa=&selTipoProcedimentoPesquisa=",
    "&selSeriePesquisa=&txtNumeroDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=",
    "&txtDinValorInicio=&txtDinValorFim=&txtUsuarioGerador1=",
    "&hdnIdUsuarioGerador1=&txtUsuarioGerador2=&hdnIdUsuarioGerador2=",
    "&txtUsuarioGerador3=&hdnIdUsuarioGerador3=&txtDataInicio=",
    "&txtDataFim=&selData=I&hdnInicio=0",
);
