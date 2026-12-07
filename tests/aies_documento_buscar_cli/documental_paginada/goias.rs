//! Pesquisa documental por texto e data observada em Goiás 5.0.3.
//! A segunda página declara a faixa de dez posições, com a tabela de resultados ausente.

pub(super) const TEXTO: &str = "oficio";
pub(super) const DE: &str = "01/01/2026";
pub(super) const ATE: &str = "07/12/2026";
pub(super) const TIPO_DATA: &str = "G";
pub(super) const TIPO_DOCUMENTAL: &str = "gerados";
pub(super) const RESTRINGIR_ORGAO: bool = false;
pub(super) const ORGAOS: [&str; 62] = [
    "28", "31", "29", "66", "63", "16070", "13", "11", "57", "44", "56", "10269", "11867", "10216",
    "25", "16448", "7", "10892", "4", "12404", "10267", "27", "59", "60", "10902", "11129",
    "10901", "36", "1", "22", "55", "24", "19973", "53", "40", "58", "3", "2", "15844", "52", "5",
    "17647", "15", "17697", "17645", "14304", "10319", "6", "17576", "42", "17", "19222", "10",
    "16893", "18037", "17604", "16", "47", "48", "41", "20", "12",
];
pub(super) const FAIXA_P1: (u64, u64, u64) = (1, 10, 352);
pub(super) const FAIXA_P2: (u64, u64, u64) = (11, 20, 352);
pub(super) const LINKS_DOCUMENTOS: (usize, usize) = (10, 0);
pub(super) const OFFSETS_P2: [u64; 10] = [0, 0, 20, 30, 40, 50, 60, 70, 80, 90];

pub(super) const POST_P1: &str = concat!(
    "hdnInfraTipoPagina=1&sbmPesquisar=Pesquisar&rdoPesquisarEm=D&chkSinDocumentosGerados=S",
    "&q=oficio&selOrgaoPesquisa%5B%5D=28&selOrgaoPesquisa%5B%5D=31&selOrgaoPesquisa%5B%5D=29",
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
    "&txtObservacaoPesquisa=&txtProtocoloPesquisa=&selTipoProcedimentoPesquisa=",
    "&selSeriePesquisa=&txtNumeroDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=",
    "&txtDinValorInicio=&txtDinValorFim=&txtUsuarioGerador1=&hdnIdUsuarioGerador1=",
    "&txtUsuarioGerador2=&hdnIdUsuarioGerador2=&txtUsuarioGerador3=&hdnIdUsuarioGerador3=",
    "&txtDataInicio=01%2F01%2F2026&txtDataFim=07%2F12%2F2026&selData=G&hdnInicio=0",
);

pub(super) const POST_P2: &str = concat!(
    "hdnInfraTipoPagina=1&rdoPesquisarEm=D&chkSinDocumentosGerados=S&q=oficio",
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
    "&txtObservacaoPesquisa=&txtProtocoloPesquisa=&selTipoProcedimentoPesquisa=",
    "&selSeriePesquisa=&txtNumeroDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=",
    "&txtDinValorInicio=&txtDinValorFim=&txtUsuarioGerador1=&hdnIdUsuarioGerador1=",
    "&txtUsuarioGerador2=&hdnIdUsuarioGerador2=&txtUsuarioGerador3=&hdnIdUsuarioGerador3=",
    "&txtDataInicio=01%2F01%2F2026&txtDataFim=07%2F12%2F2026&selData=G&hdnInicio=10",
);
