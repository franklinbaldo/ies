//! Observações da pesquisa avançada no PEN3 5.0.4, em 2026-12-06.
//! IDs do catálogo substituídos em todos os lugares. As linhas da resposta
//! entram somente pelas quantidades observadas.

pub(super) const ORIGEM: &str = "https://sei.orgao3.tramita.processoeletronico.gov.br/sei";
pub(super) const UNIDADE: &str = "TESTE";
pub(super) const UNIDADE_ID: &str = "030";
pub(super) const UNIDADE_ROTULO: &str = "TESTE - Unidade de Teste 1";
pub(super) const ASSUNTO: &str = "930.a";
pub(super) const ASSUNTO_ID: &str = "054";
pub(super) const ASSUNTO_ROTULO: &str =
    "930.a - FEIRAS. SALÕES. EXPOSIÇÕES. MOSTRAS. CONCURSOS. FESTAS";

pub(super) const XML_ASSUNTO: &str = "<itens><item id=\"054\" descricao=\"930.a - FEIRAS. SALÕES. EXPOSIÇÕES. MOSTRAS. CONCURSOS. FESTAS\"/></itens>";
pub(super) const XML_UNIDADE: &str = "<itens><item id=\"030\" descricao=\"TESTE - Unidade de Teste 1\"/><item id=\"041\" descricao=\"TESTE2 - Unidade de ensaio\"/><item id=\"042\" descricao=\"TESTE3 - Unidade de ensaio\"/></itens>";

pub(super) const ASSUNTO_TOTAL: u64 = 0;
pub(super) const UNIDADE_TOTAL: u64 = 89;
pub(super) const UNIDADE_FAIXAS: [(u64, u64); 2] = [(1, 10), (11, 20)];
pub(super) const UNIDADE_LINHAS: [usize; 2] = [10, 10];

pub(super) const POST_AUTOCOMPLETAR_ASSUNTO: &str = "palavras_pesquisa=930.a";

pub(super) const POST_BUSCA_ASSUNTO: &str = concat!(
    "hdnInfraTipoPagina=1&sbmPesquisar=Pesquisar&rdoPesquisarEm=P",
    "&chkSinDocumentosGerados=S&chkSinDocumentosRecebidos=S&q=",
    "&selOrgaoPesquisa%5B%5D=0&txtUnidade=&hdnIdUnidade=",
    "&txtAssunto=930.a+-+FEIRAS.+SAL%D5ES.+EXPOSI%C7%D5ES.+MOSTRAS.+CONCURSOS.+FESTAS&hdnIdAssunto=054&txtAssinante=",
    "&hdnIdAssinante=&txtContato=&hdnIdContato=",
    "&chkSinInteressado=S&chkSinRemetente=S&chkSinDestinatario=S",
    "&txtDescricaoPesquisa=&txtObservacaoPesquisa=&txtProtocoloPesquisa=",
    "&selTipoProcedimentoPesquisa=&selSeriePesquisa=&txtNumeroDocumentoPesquisa=",
    "&txtNomeArvoreDocumentoPesquisa=&txtDinValorInicio=&txtDinValorFim=",
    "&txtUsuarioGerador1=&hdnIdUsuarioGerador1=&txtUsuarioGerador2=",
    "&hdnIdUsuarioGerador2=&txtUsuarioGerador3=&hdnIdUsuarioGerador3=",
    "&txtDataInicio=&txtDataFim=&selData=I",
    "&hdnInicio=0",
);

pub(super) const POST_AUTOCOMPLETAR_UNIDADE: &str = "palavras_pesquisa=TESTE&id_orgao=0";

pub(super) const POST_BUSCA_UNIDADE: &str = concat!(
    "hdnInfraTipoPagina=1&sbmPesquisar=Pesquisar&rdoPesquisarEm=P",
    "&chkSinDocumentosGerados=S&chkSinDocumentosRecebidos=S&q=",
    "&selOrgaoPesquisa%5B%5D=0&txtUnidade=TESTE+-+Unidade+de+Teste+1&hdnIdUnidade=030",
    "&txtAssunto=&hdnIdAssunto=&txtAssinante=",
    "&hdnIdAssinante=&txtContato=&hdnIdContato=",
    "&chkSinInteressado=S&chkSinRemetente=S&chkSinDestinatario=S",
    "&txtDescricaoPesquisa=&txtObservacaoPesquisa=&txtProtocoloPesquisa=",
    "&selTipoProcedimentoPesquisa=&selSeriePesquisa=&txtNumeroDocumentoPesquisa=",
    "&txtNomeArvoreDocumentoPesquisa=&txtDinValorInicio=&txtDinValorFim=",
    "&txtUsuarioGerador1=&hdnIdUsuarioGerador1=&txtUsuarioGerador2=",
    "&hdnIdUsuarioGerador2=&txtUsuarioGerador3=&hdnIdUsuarioGerador3=",
    "&txtDataInicio=&txtDataFim=&selData=I",
    "&hdnInicio=0",
);

pub(super) const POST_PAGINA_2_UNIDADE: &str = concat!(
    "hdnInfraTipoPagina=1&rdoPesquisarEm=P&chkSinDocumentosGerados=S",
    "&chkSinDocumentosRecebidos=S&q=&selOrgaoPesquisa%5B%5D=0",
    "&txtUnidade=TESTE+-+Unidade+de+Teste+1&hdnIdUnidade=030&txtAssunto=",
    "&hdnIdAssunto=&txtAssinante=&hdnIdAssinante=",
    "&txtContato=&hdnIdContato=&chkSinInteressado=S",
    "&chkSinRemetente=S&chkSinDestinatario=S&txtDescricaoPesquisa=",
    "&txtObservacaoPesquisa=&txtProtocoloPesquisa=&selTipoProcedimentoPesquisa=",
    "&selSeriePesquisa=&txtNumeroDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=",
    "&txtDinValorInicio=&txtDinValorFim=&txtUsuarioGerador1=",
    "&hdnIdUsuarioGerador1=&txtUsuarioGerador2=&hdnIdUsuarioGerador2=",
    "&txtUsuarioGerador3=&hdnIdUsuarioGerador3=&txtDataInicio=",
    "&txtDataFim=&selData=I&hdnInicio=10",
);
