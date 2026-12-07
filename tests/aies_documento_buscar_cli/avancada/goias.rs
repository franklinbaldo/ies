//! Oráculo dos POSTs de pesquisa avançada observados no SEI 5.0.3 de Goiás.
//! Controles e valores publicados pelo formulário. Resultados preservam só faixas e contagens.

pub(super) const UNIDADE: &str = "CGE/GETEC-18153";
pub(super) const UNIDADE_ID: &str = "18153";
pub(super) const UNIDADE_ROTULO: &str = "CGE/GETEC-18153 - GIRÊNCUO DI TICNALAGUO";
pub(super) const ASSUNTO: &str = "03.07.01.03";
pub(super) const ASSUNTO_ID: &str = "465";
pub(super) const ASSUNTO_ROTULO: &str = "03.07.01.03 - Responsabilidade  pelo controle patrimonial";
pub(super) const DE: &str = "01/12/2026";
pub(super) const ATE: &str = "06/12/2026";
pub(super) const ORGAO_ABC: &str = "28";

// As opções marcadas de Goiás, na ordem enviada pelo navegador.
pub(super) const ORGAOS: [&str; 62] = [
    "28", "31", "29", "66", "63", "16070", "13", "11", "57", "44", "56", "10269", "11867", "10216",
    "25", "16448", "7", "10892", "4", "12404", "10267", "27", "59", "60", "10902", "11129",
    "10901", "36", "1", "22", "55", "24", "19973", "53", "40", "58", "3", "2", "15844", "52", "5",
    "17647", "15", "17697", "17645", "14304", "10319", "6", "17576", "42", "17", "19222", "10",
    "16893", "18037", "17604", "16", "47", "48", "41", "20", "12",
];

// O invólucro XML é sintético e projeta os itens selecionados na sessão observada.
pub(super) const XML_UNIDADE: &str =
    "<itens><item id='18153' descricao='CGE/GETEC-18153 - GIR&#202;NCUO DI TICNALAGUO'/></itens>";
pub(super) const XML_ASSUNTO: &str = "<itens><item id='465' descricao='03.07.01.03 - Responsabilidade  pelo controle patrimonial'/></itens>";

// Página 2: sem barra na resposta. A faixa 11–11 vem da página inicial e da linha seguinte.
pub(super) const FAIXA_UNIDADE_PAGINA_1: (u64, u64, u64) = (1, 10, 11);
pub(super) const FAIXA_UNIDADE_PAGINA_2: (u64, u64, u64) = (11, 11, 11);
pub(super) const LINHAS_ASSUNTO: usize = 6;

pub(super) const POST_UNIDADE_AUTOCOMPLETE: &str = concat!(
    "palavras_pesquisa=CGE%2FGETEC-18153",
    "&id_orgao=28%2C31%2C29%2C66%2C63%2C16070%2C13%2C11%2C57%2C44%2C56%2C10269%2C11867%2C10216%2C25%2C16448%2C7%2C10892%2C4%2C12404%2C10267%2C27%2C59%2C60%2C10902%2C11129%2C10901%2C36%2C1%2C22%2C55%2C24%2C19973%2C53%2C40%2C58%2C3%2C2%2C15844%2C52%2C5%2C17647%2C15%2C17697%2C17645%2C14304%2C10319%2C6%2C17576%2C42%2C17%2C19222%2C10%2C16893%2C18037%2C17604%2C16%2C47%2C48%2C41%2C20%2C12",
);

pub(super) const POST_UNIDADE_PAGINA_1: &str = concat!(
    "hdnInfraTipoPagina=1&sbmPesquisar=Pesquisar&rdoPesquisarEm=P&chkSinDocumentosGerados=S",
    "&chkSinDocumentosRecebidos=S&q=&selOrgaoPesquisa%5B%5D=28&selOrgaoPesquisa%5B%5D=31",
    "&selOrgaoPesquisa%5B%5D=29&selOrgaoPesquisa%5B%5D=66&selOrgaoPesquisa%5B%5D=63",
    "&selOrgaoPesquisa%5B%5D=16070&selOrgaoPesquisa%5B%5D=13&selOrgaoPesquisa%5B%5D=11",
    "&selOrgaoPesquisa%5B%5D=57&selOrgaoPesquisa%5B%5D=44&selOrgaoPesquisa%5B%5D=56",
    "&selOrgaoPesquisa%5B%5D=10269&selOrgaoPesquisa%5B%5D=11867&selOrgaoPesquisa%5B%5D=10216",
    "&selOrgaoPesquisa%5B%5D=25&selOrgaoPesquisa%5B%5D=16448&selOrgaoPesquisa%5B%5D=7",
    "&selOrgaoPesquisa%5B%5D=10892&selOrgaoPesquisa%5B%5D=4&selOrgaoPesquisa%5B%5D=12404",
    "&selOrgaoPesquisa%5B%5D=10267&selOrgaoPesquisa%5B%5D=27&selOrgaoPesquisa%5B%5D=59",
    "&selOrgaoPesquisa%5B%5D=60&selOrgaoPesquisa%5B%5D=10902&selOrgaoPesquisa%5B%5D=11129",
    "&selOrgaoPesquisa%5B%5D=10901&selOrgaoPesquisa%5B%5D=36&selOrgaoPesquisa%5B%5D=1",
    "&selOrgaoPesquisa%5B%5D=22&selOrgaoPesquisa%5B%5D=55&selOrgaoPesquisa%5B%5D=24",
    "&selOrgaoPesquisa%5B%5D=19973&selOrgaoPesquisa%5B%5D=53&selOrgaoPesquisa%5B%5D=40",
    "&selOrgaoPesquisa%5B%5D=58&selOrgaoPesquisa%5B%5D=3&selOrgaoPesquisa%5B%5D=2",
    "&selOrgaoPesquisa%5B%5D=15844&selOrgaoPesquisa%5B%5D=52&selOrgaoPesquisa%5B%5D=5",
    "&selOrgaoPesquisa%5B%5D=17647&selOrgaoPesquisa%5B%5D=15&selOrgaoPesquisa%5B%5D=17697",
    "&selOrgaoPesquisa%5B%5D=17645&selOrgaoPesquisa%5B%5D=14304&selOrgaoPesquisa%5B%5D=10319",
    "&selOrgaoPesquisa%5B%5D=6&selOrgaoPesquisa%5B%5D=17576&selOrgaoPesquisa%5B%5D=42",
    "&selOrgaoPesquisa%5B%5D=17&selOrgaoPesquisa%5B%5D=19222&selOrgaoPesquisa%5B%5D=10",
    "&selOrgaoPesquisa%5B%5D=16893&selOrgaoPesquisa%5B%5D=18037&selOrgaoPesquisa%5B%5D=17604",
    "&selOrgaoPesquisa%5B%5D=16&selOrgaoPesquisa%5B%5D=47&selOrgaoPesquisa%5B%5D=48",
    "&selOrgaoPesquisa%5B%5D=41&selOrgaoPesquisa%5B%5D=20&selOrgaoPesquisa%5B%5D=12",
    "&txtUnidade=CGE%2FGETEC-18153+-+GIR%CANCUO+DI+TICNALAGUO&hdnIdUnidade=18153&txtAssunto=",
    "&hdnIdAssunto=&txtAssinante=&hdnIdAssinante=&txtContato=&hdnIdContato=",
    "&chkSinInteressado=S&chkSinRemetente=S&chkSinDestinatario=S&txtDescricaoPesquisa=",
    "&txtObservacaoPesquisa=&txtProtocoloPesquisa=&selTipoProcedimentoPesquisa=",
    "&selSeriePesquisa=&txtNumeroDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=",
    "&txtDinValorInicio=&txtDinValorFim=&txtUsuarioGerador1=&hdnIdUsuarioGerador1=",
    "&txtUsuarioGerador2=&hdnIdUsuarioGerador2=&txtUsuarioGerador3=&hdnIdUsuarioGerador3=",
    "&txtDataInicio=01%2F12%2F2026&txtDataFim=06%2F12%2F2026&selData=I&hdnInicio=0",
);

pub(super) const POST_UNIDADE_PAGINA_2: &str = concat!(
    "hdnInfraTipoPagina=1&rdoPesquisarEm=P&chkSinDocumentosGerados=S",
    "&chkSinDocumentosRecebidos=S&q=&selOrgaoPesquisa%5B%5D=28&selOrgaoPesquisa%5B%5D=31",
    "&selOrgaoPesquisa%5B%5D=29&selOrgaoPesquisa%5B%5D=66&selOrgaoPesquisa%5B%5D=63",
    "&selOrgaoPesquisa%5B%5D=16070&selOrgaoPesquisa%5B%5D=13&selOrgaoPesquisa%5B%5D=11",
    "&selOrgaoPesquisa%5B%5D=57&selOrgaoPesquisa%5B%5D=44&selOrgaoPesquisa%5B%5D=56",
    "&selOrgaoPesquisa%5B%5D=10269&selOrgaoPesquisa%5B%5D=11867&selOrgaoPesquisa%5B%5D=10216",
    "&selOrgaoPesquisa%5B%5D=25&selOrgaoPesquisa%5B%5D=16448&selOrgaoPesquisa%5B%5D=7",
    "&selOrgaoPesquisa%5B%5D=10892&selOrgaoPesquisa%5B%5D=4&selOrgaoPesquisa%5B%5D=12404",
    "&selOrgaoPesquisa%5B%5D=10267&selOrgaoPesquisa%5B%5D=27&selOrgaoPesquisa%5B%5D=59",
    "&selOrgaoPesquisa%5B%5D=60&selOrgaoPesquisa%5B%5D=10902&selOrgaoPesquisa%5B%5D=11129",
    "&selOrgaoPesquisa%5B%5D=10901&selOrgaoPesquisa%5B%5D=36&selOrgaoPesquisa%5B%5D=1",
    "&selOrgaoPesquisa%5B%5D=22&selOrgaoPesquisa%5B%5D=55&selOrgaoPesquisa%5B%5D=24",
    "&selOrgaoPesquisa%5B%5D=19973&selOrgaoPesquisa%5B%5D=53&selOrgaoPesquisa%5B%5D=40",
    "&selOrgaoPesquisa%5B%5D=58&selOrgaoPesquisa%5B%5D=3&selOrgaoPesquisa%5B%5D=2",
    "&selOrgaoPesquisa%5B%5D=15844&selOrgaoPesquisa%5B%5D=52&selOrgaoPesquisa%5B%5D=5",
    "&selOrgaoPesquisa%5B%5D=17647&selOrgaoPesquisa%5B%5D=15&selOrgaoPesquisa%5B%5D=17697",
    "&selOrgaoPesquisa%5B%5D=17645&selOrgaoPesquisa%5B%5D=14304&selOrgaoPesquisa%5B%5D=10319",
    "&selOrgaoPesquisa%5B%5D=6&selOrgaoPesquisa%5B%5D=17576&selOrgaoPesquisa%5B%5D=42",
    "&selOrgaoPesquisa%5B%5D=17&selOrgaoPesquisa%5B%5D=19222&selOrgaoPesquisa%5B%5D=10",
    "&selOrgaoPesquisa%5B%5D=16893&selOrgaoPesquisa%5B%5D=18037&selOrgaoPesquisa%5B%5D=17604",
    "&selOrgaoPesquisa%5B%5D=16&selOrgaoPesquisa%5B%5D=47&selOrgaoPesquisa%5B%5D=48",
    "&selOrgaoPesquisa%5B%5D=41&selOrgaoPesquisa%5B%5D=20&selOrgaoPesquisa%5B%5D=12",
    "&txtUnidade=CGE%2FGETEC-18153+-+GIR%CANCUO+DI+TICNALAGUO&hdnIdUnidade=18153&txtAssunto=",
    "&hdnIdAssunto=&txtAssinante=&hdnIdAssinante=&txtContato=&hdnIdContato=",
    "&chkSinInteressado=S&chkSinRemetente=S&chkSinDestinatario=S&txtDescricaoPesquisa=",
    "&txtObservacaoPesquisa=&txtProtocoloPesquisa=&selTipoProcedimentoPesquisa=",
    "&selSeriePesquisa=&txtNumeroDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=",
    "&txtDinValorInicio=&txtDinValorFim=&txtUsuarioGerador1=&hdnIdUsuarioGerador1=",
    "&txtUsuarioGerador2=&hdnIdUsuarioGerador2=&txtUsuarioGerador3=&hdnIdUsuarioGerador3=",
    "&txtDataInicio=01%2F12%2F2026&txtDataFim=06%2F12%2F2026&selData=I&hdnInicio=10",
);

pub(super) const POST_ASSUNTO_AUTOCOMPLETE: &str = "palavras_pesquisa=03.07.01.03";

pub(super) const POST_ASSUNTO: &str = concat!(
    "hdnInfraTipoPagina=1&sbmPesquisar=Pesquisar&rdoPesquisarEm=P&chkSinDocumentosGerados=S",
    "&chkSinDocumentosRecebidos=S&q=&selOrgaoPesquisa%5B%5D=28&selOrgaoPesquisa%5B%5D=31",
    "&selOrgaoPesquisa%5B%5D=29&selOrgaoPesquisa%5B%5D=66&selOrgaoPesquisa%5B%5D=63",
    "&selOrgaoPesquisa%5B%5D=16070&selOrgaoPesquisa%5B%5D=13&selOrgaoPesquisa%5B%5D=11",
    "&selOrgaoPesquisa%5B%5D=57&selOrgaoPesquisa%5B%5D=44&selOrgaoPesquisa%5B%5D=56",
    "&selOrgaoPesquisa%5B%5D=10269&selOrgaoPesquisa%5B%5D=11867&selOrgaoPesquisa%5B%5D=10216",
    "&selOrgaoPesquisa%5B%5D=25&selOrgaoPesquisa%5B%5D=16448&selOrgaoPesquisa%5B%5D=7",
    "&selOrgaoPesquisa%5B%5D=10892&selOrgaoPesquisa%5B%5D=4&selOrgaoPesquisa%5B%5D=12404",
    "&selOrgaoPesquisa%5B%5D=10267&selOrgaoPesquisa%5B%5D=27&selOrgaoPesquisa%5B%5D=59",
    "&selOrgaoPesquisa%5B%5D=60&selOrgaoPesquisa%5B%5D=10902&selOrgaoPesquisa%5B%5D=11129",
    "&selOrgaoPesquisa%5B%5D=10901&selOrgaoPesquisa%5B%5D=36&selOrgaoPesquisa%5B%5D=1",
    "&selOrgaoPesquisa%5B%5D=22&selOrgaoPesquisa%5B%5D=55&selOrgaoPesquisa%5B%5D=24",
    "&selOrgaoPesquisa%5B%5D=19973&selOrgaoPesquisa%5B%5D=53&selOrgaoPesquisa%5B%5D=40",
    "&selOrgaoPesquisa%5B%5D=58&selOrgaoPesquisa%5B%5D=3&selOrgaoPesquisa%5B%5D=2",
    "&selOrgaoPesquisa%5B%5D=15844&selOrgaoPesquisa%5B%5D=52&selOrgaoPesquisa%5B%5D=5",
    "&selOrgaoPesquisa%5B%5D=17647&selOrgaoPesquisa%5B%5D=15&selOrgaoPesquisa%5B%5D=17697",
    "&selOrgaoPesquisa%5B%5D=17645&selOrgaoPesquisa%5B%5D=14304&selOrgaoPesquisa%5B%5D=10319",
    "&selOrgaoPesquisa%5B%5D=6&selOrgaoPesquisa%5B%5D=17576&selOrgaoPesquisa%5B%5D=42",
    "&selOrgaoPesquisa%5B%5D=17&selOrgaoPesquisa%5B%5D=19222&selOrgaoPesquisa%5B%5D=10",
    "&selOrgaoPesquisa%5B%5D=16893&selOrgaoPesquisa%5B%5D=18037&selOrgaoPesquisa%5B%5D=17604",
    "&selOrgaoPesquisa%5B%5D=16&selOrgaoPesquisa%5B%5D=47&selOrgaoPesquisa%5B%5D=48",
    "&selOrgaoPesquisa%5B%5D=41&selOrgaoPesquisa%5B%5D=20&selOrgaoPesquisa%5B%5D=12",
    "&txtUnidade=&hdnIdUnidade=",
    "&txtAssunto=03.07.01.03+-+Responsabilidade++pelo+controle+patrimonial&hdnIdAssunto=465",
    "&txtAssinante=&hdnIdAssinante=&txtContato=&hdnIdContato=&chkSinInteressado=S",
    "&chkSinRemetente=S&chkSinDestinatario=S&txtDescricaoPesquisa=&txtObservacaoPesquisa=",
    "&txtProtocoloPesquisa=&selTipoProcedimentoPesquisa=&selSeriePesquisa=",
    "&txtNumeroDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=&txtDinValorInicio=",
    "&txtDinValorFim=&txtUsuarioGerador1=&hdnIdUsuarioGerador1=&txtUsuarioGerador2=",
    "&hdnIdUsuarioGerador2=&txtUsuarioGerador3=&hdnIdUsuarioGerador3=",
    "&txtDataInicio=01%2F12%2F2026&txtDataFim=06%2F12%2F2026&selData=I&hdnInicio=0",
);
