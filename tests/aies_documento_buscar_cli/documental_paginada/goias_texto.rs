//! Pesquisa documental por descrição e observação no SEI 5.0.3 de Goiás.
//! As expectativas vêm de POSTs e HTMLs do treinamento.

pub(super) const DESCRICAO: &str = "teste";
pub(super) const OBSERVACAO: &str = "teste";
pub(super) const DE: &str = "01/01/2026";
pub(super) const ATE: &str = "07/12/2026";
pub(super) const TOTAL_DESCRICAO: u64 = 68;
pub(super) const FAIXAS_DESCRICAO: [(u64, u64); 2] = [(1, 10), (11, 20)];

// Ordinais dos processos pela primeira ocorrência. A segunda faixa vem sem linhas.
pub(super) const PROCESSOS_DESCRICAO: [&[u64]; 2] = [&[1, 1, 2, 3], &[]];
pub(super) const OFFSETS_DESCRICAO_P2: [u64; 8] = [0, 0, 20, 30, 40, 50, 60, 20];

pub(super) const POST_DESCRICAO_P1: &str = concat!(
    "hdnInfraTipoPagina=1&sbmPesquisar=Pesquisar&rdoPesquisarEm=D&chkSinDocumentosGerados=S&q=",
    "&selOrgaoPesquisa%5B%5D=28&selOrgaoPesquisa%5B%5D=31&selOrgaoPesquisa%5B%5D=29",
    "&selOrgaoPesquisa%5B%5D=66&selOrgaoPesquisa%5B%5D=63&selOrgaoPesquisa%5B%5D=16070",
    "&selOrgaoPesquisa%5B%5D=13&selOrgaoPesquisa%5B%5D=11&selOrgaoPesquisa%5B%5D=57",
    "&selOrgaoPesquisa%5B%5D=44&selOrgaoPesquisa%5B%5D=56&selOrgaoPesquisa%5B%5D=10269",
    "&selOrgaoPesquisa%5B%5D=11867&selOrgaoPesquisa%5B%5D=10216&selOrgaoPesquisa%5B%5D=25",
    "&selOrgaoPesquisa%5B%5D=16448&selOrgaoPesquisa%5B%5D=7&selOrgaoPesquisa%5B%5D=10892",
    "&selOrgaoPesquisa%5B%5D=4&selOrgaoPesquisa%5B%5D=12404&selOrgaoPesquisa%5B%5D=10267",
    "&selOrgaoPesquisa%5B%5D=27&selOrgaoPesquisa%5B%5D=59&selOrgaoPesquisa%5B%5D=60",
    "&selOrgaoPesquisa%5B%5D=10902&selOrgaoPesquisa%5B%5D=11129&selOrgaoPesquisa%5B%5D=10901",
    "&selOrgaoPesquisa%5B%5D=36&selOrgaoPesquisa%5B%5D=1&selOrgaoPesquisa%5B%5D=22",
    "&selOrgaoPesquisa%5B%5D=55&selOrgaoPesquisa%5B%5D=24&selOrgaoPesquisa%5B%5D=19973",
    "&selOrgaoPesquisa%5B%5D=53&selOrgaoPesquisa%5B%5D=40&selOrgaoPesquisa%5B%5D=58",
    "&selOrgaoPesquisa%5B%5D=3&selOrgaoPesquisa%5B%5D=2&selOrgaoPesquisa%5B%5D=15844",
    "&selOrgaoPesquisa%5B%5D=52&selOrgaoPesquisa%5B%5D=5&selOrgaoPesquisa%5B%5D=17647",
    "&selOrgaoPesquisa%5B%5D=15&selOrgaoPesquisa%5B%5D=17697&selOrgaoPesquisa%5B%5D=17645",
    "&selOrgaoPesquisa%5B%5D=14304&selOrgaoPesquisa%5B%5D=10319&selOrgaoPesquisa%5B%5D=6",
    "&selOrgaoPesquisa%5B%5D=17576&selOrgaoPesquisa%5B%5D=42&selOrgaoPesquisa%5B%5D=17",
    "&selOrgaoPesquisa%5B%5D=19222&selOrgaoPesquisa%5B%5D=10&selOrgaoPesquisa%5B%5D=16893",
    "&selOrgaoPesquisa%5B%5D=18037&selOrgaoPesquisa%5B%5D=17604&selOrgaoPesquisa%5B%5D=16",
    "&selOrgaoPesquisa%5B%5D=47&selOrgaoPesquisa%5B%5D=48&selOrgaoPesquisa%5B%5D=41",
    "&selOrgaoPesquisa%5B%5D=20&selOrgaoPesquisa%5B%5D=12&txtUnidade=&hdnIdUnidade=",
    "&txtAssunto=&hdnIdAssunto=&txtAssinante=&hdnIdAssinante=&txtContato=&hdnIdContato=",
    "&chkSinInteressado=S&chkSinRemetente=S&chkSinDestinatario=S&txtDescricaoPesquisa=teste",
    "&txtObservacaoPesquisa=&txtProtocoloPesquisa=&selTipoProcedimentoPesquisa=",
    "&selSeriePesquisa=&txtNumeroDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=",
    "&txtDinValorInicio=&txtDinValorFim=&txtUsuarioGerador1=&hdnIdUsuarioGerador1=",
    "&txtUsuarioGerador2=&hdnIdUsuarioGerador2=&txtUsuarioGerador3=&hdnIdUsuarioGerador3=",
    "&txtDataInicio=01%2F01%2F2026&txtDataFim=07%2F12%2F2026&selData=G&hdnInicio=0",
);

pub(super) const POST_DESCRICAO_P2: &str = concat!(
    "hdnInfraTipoPagina=1&rdoPesquisarEm=D&chkSinDocumentosGerados=S&q=",
    "&selOrgaoPesquisa%5B%5D=28&selOrgaoPesquisa%5B%5D=31&selOrgaoPesquisa%5B%5D=29",
    "&selOrgaoPesquisa%5B%5D=66&selOrgaoPesquisa%5B%5D=63&selOrgaoPesquisa%5B%5D=16070",
    "&selOrgaoPesquisa%5B%5D=13&selOrgaoPesquisa%5B%5D=11&selOrgaoPesquisa%5B%5D=57",
    "&selOrgaoPesquisa%5B%5D=44&selOrgaoPesquisa%5B%5D=56&selOrgaoPesquisa%5B%5D=10269",
    "&selOrgaoPesquisa%5B%5D=11867&selOrgaoPesquisa%5B%5D=10216&selOrgaoPesquisa%5B%5D=25",
    "&selOrgaoPesquisa%5B%5D=16448&selOrgaoPesquisa%5B%5D=7&selOrgaoPesquisa%5B%5D=10892",
    "&selOrgaoPesquisa%5B%5D=4&selOrgaoPesquisa%5B%5D=12404&selOrgaoPesquisa%5B%5D=10267",
    "&selOrgaoPesquisa%5B%5D=27&selOrgaoPesquisa%5B%5D=59&selOrgaoPesquisa%5B%5D=60",
    "&selOrgaoPesquisa%5B%5D=10902&selOrgaoPesquisa%5B%5D=11129&selOrgaoPesquisa%5B%5D=10901",
    "&selOrgaoPesquisa%5B%5D=36&selOrgaoPesquisa%5B%5D=1&selOrgaoPesquisa%5B%5D=22",
    "&selOrgaoPesquisa%5B%5D=55&selOrgaoPesquisa%5B%5D=24&selOrgaoPesquisa%5B%5D=19973",
    "&selOrgaoPesquisa%5B%5D=53&selOrgaoPesquisa%5B%5D=40&selOrgaoPesquisa%5B%5D=58",
    "&selOrgaoPesquisa%5B%5D=3&selOrgaoPesquisa%5B%5D=2&selOrgaoPesquisa%5B%5D=15844",
    "&selOrgaoPesquisa%5B%5D=52&selOrgaoPesquisa%5B%5D=5&selOrgaoPesquisa%5B%5D=17647",
    "&selOrgaoPesquisa%5B%5D=15&selOrgaoPesquisa%5B%5D=17697&selOrgaoPesquisa%5B%5D=17645",
    "&selOrgaoPesquisa%5B%5D=14304&selOrgaoPesquisa%5B%5D=10319&selOrgaoPesquisa%5B%5D=6",
    "&selOrgaoPesquisa%5B%5D=17576&selOrgaoPesquisa%5B%5D=42&selOrgaoPesquisa%5B%5D=17",
    "&selOrgaoPesquisa%5B%5D=19222&selOrgaoPesquisa%5B%5D=10&selOrgaoPesquisa%5B%5D=16893",
    "&selOrgaoPesquisa%5B%5D=18037&selOrgaoPesquisa%5B%5D=17604&selOrgaoPesquisa%5B%5D=16",
    "&selOrgaoPesquisa%5B%5D=47&selOrgaoPesquisa%5B%5D=48&selOrgaoPesquisa%5B%5D=41",
    "&selOrgaoPesquisa%5B%5D=20&selOrgaoPesquisa%5B%5D=12&txtUnidade=&hdnIdUnidade=",
    "&txtAssunto=&hdnIdAssunto=&txtAssinante=&hdnIdAssinante=&txtContato=&hdnIdContato=",
    "&chkSinInteressado=S&chkSinRemetente=S&chkSinDestinatario=S&txtDescricaoPesquisa=teste",
    "&txtObservacaoPesquisa=&txtProtocoloPesquisa=&selTipoProcedimentoPesquisa=",
    "&selSeriePesquisa=&txtNumeroDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=",
    "&txtDinValorInicio=&txtDinValorFim=&txtUsuarioGerador1=&hdnIdUsuarioGerador1=",
    "&txtUsuarioGerador2=&hdnIdUsuarioGerador2=&txtUsuarioGerador3=&hdnIdUsuarioGerador3=",
    "&txtDataInicio=01%2F01%2F2026&txtDataFim=07%2F12%2F2026&selData=G&hdnInicio=10",
);

pub(super) const POST_OBSERVACAO_ZERO: &str = concat!(
    "hdnInfraTipoPagina=1&sbmPesquisar=Pesquisar&rdoPesquisarEm=D&chkSinDocumentosGerados=S&q=",
    "&selOrgaoPesquisa%5B%5D=28&selOrgaoPesquisa%5B%5D=31&selOrgaoPesquisa%5B%5D=29",
    "&selOrgaoPesquisa%5B%5D=66&selOrgaoPesquisa%5B%5D=63&selOrgaoPesquisa%5B%5D=16070",
    "&selOrgaoPesquisa%5B%5D=13&selOrgaoPesquisa%5B%5D=11&selOrgaoPesquisa%5B%5D=57",
    "&selOrgaoPesquisa%5B%5D=44&selOrgaoPesquisa%5B%5D=56&selOrgaoPesquisa%5B%5D=10269",
    "&selOrgaoPesquisa%5B%5D=11867&selOrgaoPesquisa%5B%5D=10216&selOrgaoPesquisa%5B%5D=25",
    "&selOrgaoPesquisa%5B%5D=16448&selOrgaoPesquisa%5B%5D=7&selOrgaoPesquisa%5B%5D=10892",
    "&selOrgaoPesquisa%5B%5D=4&selOrgaoPesquisa%5B%5D=12404&selOrgaoPesquisa%5B%5D=10267",
    "&selOrgaoPesquisa%5B%5D=27&selOrgaoPesquisa%5B%5D=59&selOrgaoPesquisa%5B%5D=60",
    "&selOrgaoPesquisa%5B%5D=10902&selOrgaoPesquisa%5B%5D=11129&selOrgaoPesquisa%5B%5D=10901",
    "&selOrgaoPesquisa%5B%5D=36&selOrgaoPesquisa%5B%5D=1&selOrgaoPesquisa%5B%5D=22",
    "&selOrgaoPesquisa%5B%5D=55&selOrgaoPesquisa%5B%5D=24&selOrgaoPesquisa%5B%5D=19973",
    "&selOrgaoPesquisa%5B%5D=53&selOrgaoPesquisa%5B%5D=40&selOrgaoPesquisa%5B%5D=58",
    "&selOrgaoPesquisa%5B%5D=3&selOrgaoPesquisa%5B%5D=2&selOrgaoPesquisa%5B%5D=15844",
    "&selOrgaoPesquisa%5B%5D=52&selOrgaoPesquisa%5B%5D=5&selOrgaoPesquisa%5B%5D=17647",
    "&selOrgaoPesquisa%5B%5D=15&selOrgaoPesquisa%5B%5D=17697&selOrgaoPesquisa%5B%5D=17645",
    "&selOrgaoPesquisa%5B%5D=14304&selOrgaoPesquisa%5B%5D=10319&selOrgaoPesquisa%5B%5D=6",
    "&selOrgaoPesquisa%5B%5D=17576&selOrgaoPesquisa%5B%5D=42&selOrgaoPesquisa%5B%5D=17",
    "&selOrgaoPesquisa%5B%5D=19222&selOrgaoPesquisa%5B%5D=10&selOrgaoPesquisa%5B%5D=16893",
    "&selOrgaoPesquisa%5B%5D=18037&selOrgaoPesquisa%5B%5D=17604&selOrgaoPesquisa%5B%5D=16",
    "&selOrgaoPesquisa%5B%5D=47&selOrgaoPesquisa%5B%5D=48&selOrgaoPesquisa%5B%5D=41",
    "&selOrgaoPesquisa%5B%5D=20&selOrgaoPesquisa%5B%5D=12&txtUnidade=&hdnIdUnidade=",
    "&txtAssunto=&hdnIdAssunto=&txtAssinante=&hdnIdAssinante=&txtContato=&hdnIdContato=",
    "&chkSinInteressado=S&chkSinRemetente=S&chkSinDestinatario=S&txtDescricaoPesquisa=",
    "&txtObservacaoPesquisa=teste&txtProtocoloPesquisa=&selTipoProcedimentoPesquisa=",
    "&selSeriePesquisa=&txtNumeroDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=",
    "&txtDinValorInicio=&txtDinValorFim=&txtUsuarioGerador1=&hdnIdUsuarioGerador1=",
    "&txtUsuarioGerador2=&hdnIdUsuarioGerador2=&txtUsuarioGerador3=&hdnIdUsuarioGerador3=",
    "&txtDataInicio=01%2F01%2F2026&txtDataFim=07%2F12%2F2026&selData=G&hdnInicio=0",
);

pub(super) const POST_CGE_DESCRICAO_ZERO: &str = concat!(
    "hdnInfraTipoPagina=1&sbmPesquisar=Pesquisar&rdoPesquisarEm=D&chkSinDocumentosGerados=S",
    "&q=oficio&selOrgaoPesquisa%5B%5D=11867&chkSinRestringirOrgao=S&txtUnidade=&hdnIdUnidade=",
    "&txtAssunto=&hdnIdAssunto=&txtAssinante=&hdnIdAssinante=&txtContato=&hdnIdContato=",
    "&chkSinInteressado=S&chkSinRemetente=S&chkSinDestinatario=S&txtDescricaoPesquisa=teste",
    "&txtObservacaoPesquisa=&txtProtocoloPesquisa=&selTipoProcedimentoPesquisa=",
    "&selSeriePesquisa=&txtNumeroDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=",
    "&txtDinValorInicio=&txtDinValorFim=&txtUsuarioGerador1=&hdnIdUsuarioGerador1=",
    "&txtUsuarioGerador2=&hdnIdUsuarioGerador2=&txtUsuarioGerador3=&hdnIdUsuarioGerador3=",
    "&txtDataInicio=01%2F01%2F2026&txtDataFim=07%2F12%2F2026&selData=G&hdnInicio=0",
);

pub(super) const POST_CGE_OBSERVACAO_ZERO: &str = concat!(
    "hdnInfraTipoPagina=1&sbmPesquisar=Pesquisar&rdoPesquisarEm=D&chkSinDocumentosGerados=S",
    "&q=oficio&selOrgaoPesquisa%5B%5D=11867&chkSinRestringirOrgao=S&txtUnidade=&hdnIdUnidade=",
    "&txtAssunto=&hdnIdAssunto=&txtAssinante=&hdnIdAssinante=&txtContato=&hdnIdContato=",
    "&chkSinInteressado=S&chkSinRemetente=S&chkSinDestinatario=S&txtDescricaoPesquisa=",
    "&txtObservacaoPesquisa=teste&txtProtocoloPesquisa=&selTipoProcedimentoPesquisa=",
    "&selSeriePesquisa=&txtNumeroDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=",
    "&txtDinValorInicio=&txtDinValorFim=&txtUsuarioGerador1=&hdnIdUsuarioGerador1=",
    "&txtUsuarioGerador2=&hdnIdUsuarioGerador2=&txtUsuarioGerador3=&hdnIdUsuarioGerador3=",
    "&txtDataInicio=01%2F01%2F2026&txtDataFim=07%2F12%2F2026&selData=G&hdnInicio=0",
);
