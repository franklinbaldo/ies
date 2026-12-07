//! Pesquisa documental por nome na árvore em documentos externos no PEN3 5.0.4.
//! O único resultado veio por redirecionamento, com corpo vazio.

pub(super) const TERMO: &str = "teste";
pub(super) const STATUS: u16 = 302;
pub(super) const TIPO_RESPOSTA: &str = "text/html; charset=iso-8859-1";
pub(super) const CORPO: &[u8] = b"";
pub(super) const ID_PROCESSO: &str = "730001";
pub(super) const ID_DOCUMENTO: &str = "730002";

// O caminho relativo e a ordem dos parâmetros vêm do Location observado.
// As identidades, o contexto e o hash são sintéticos.
pub(super) const LOCATION: &str = concat!(
    "controlador.php?acao=procedimento_trabalhar&acao_origem=protocolo_pesquisar",
    "&id_procedimento=730001&id_documento=730002&infra_sistema=1&infra_unidade_atual=5",
    "&infra_hash=dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd",
);

pub(super) const POST: &str = concat!(
    "hdnInfraTipoPagina=1&sbmPesquisar=Pesquisar&rdoPesquisarEm=D",
    "&chkSinDocumentosRecebidos=S&q=&selOrgaoPesquisa%5B%5D=0&txtUnidade=&hdnIdUnidade=",
    "&txtAssunto=&hdnIdAssunto=&txtAssinante=&hdnIdAssinante=&txtContato=&hdnIdContato=",
    "&chkSinInteressado=S&chkSinRemetente=S&chkSinDestinatario=S&txtDescricaoPesquisa=",
    "&txtObservacaoPesquisa=&txtProtocoloPesquisa=&selTipoProcedimentoPesquisa=",
    "&selSeriePesquisa=&txtNumeroDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=teste",
    "&txtDinValorInicio=&txtDinValorFim=&txtUsuarioGerador1=&hdnIdUsuarioGerador1=",
    "&txtUsuarioGerador2=&hdnIdUsuarioGerador2=&txtUsuarioGerador3=&hdnIdUsuarioGerador3=",
    "&txtDataInicio=&txtDataFim=&selData=I&hdnInicio=0",
);
