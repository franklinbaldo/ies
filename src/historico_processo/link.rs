//! O link assinado do histórico na árvore, nas duas formas observadas
//! (03/11/2026, capturas privadas lidas só pela estrutura):
//! - `UnB` 4.0.9: o `onclick` de `div#divConsultarAndamento a` é
//!   `consultarAndamento();` e o `script` inline define, em duas linhas,
//!   `function consultarAndamento(){` e
//!   `parent.document.getElementById('ifrVisualizacao').src = '<URL>';`;
//! - GO 5.0.3: o `onclick` é `consultarAndamento('<URL>');` (a função não
//!   é definida na página).
//!
//! Só essas formas exatas; nada de regex nem de JavaScript executado.
use super::ErroLinkDoHistorico;
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::{EnderecoRecusado, conferir_endereco_relativo};
use crate::instalacao::Instalacao;

/// URL absoluta do histórico, assinada: `Debug` redigido, sem `Display`.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct EnderecoDoHistorico(String);

impl EnderecoDoHistorico {
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for EnderecoDoHistorico {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("EnderecoDoHistorico(<redigido>)")
    }
}

const FUNCAO: &str = "function consultarAndamento(){";
const SRC: &str = "parent.document.getElementById('ifrVisualizacao').src = '";
const SEM_ARGUMENTO: &str = "consultarAndamento();";
const COM_ARGUMENTO: &str = "consultarAndamento('";

/// Lê o único link do histórico da árvore servida e o confere contra a
/// instalação e o id do processo aberto. `LinkDoHistoricoAusenteNaArvore`
/// é a árvore que não publica nenhuma das formas.
pub(crate) fn ler_link_do_historico(
    instalacao: &Instalacao,
    html: &crate::tela_html::HtmlServido,
    id: &str,
) -> Result<EnderecoDoHistorico, ErroLinkDoHistorico> {
    let mut achados = do_onclick(html)?;
    achados.extend(do_script(html)?);
    let url = match achados.as_slice() {
        [] => return Err(ErroLinkDoHistorico::LinkDoHistoricoAusenteNaArvore),
        [url] => url,
        _ => return Err(ErroLinkDoHistorico::LinksDoHistoricoRepetidosNaArvore),
    };
    conferir_endereco_relativo(
        instalacao,
        url,
        AcaoDoSei::ProcedimentoConsultarHistorico,
        id,
    )
    .map(EnderecoDoHistorico)
    .map_err(|recusa| match recusa {
        EnderecoRecusado::NaoReconhecido => ErroLinkDoHistorico::EnderecoDoHistoricoNaoReconhecido,
        EnderecoRecusado::DeOutroProcesso => {
            ErroLinkDoHistorico::EnderecoDoHistoricoDeOutroProcesso
        }
    })
}

/// Valida o link absoluto guardado pelo índice com a mesma regra da oferta
/// relativa publicada na árvore: instalação, ação e processo.
pub(crate) fn conferir_link_guardado(
    instalacao: &Instalacao,
    url: &str,
    id: &str,
) -> Result<EnderecoDoHistorico, ErroLinkDoHistorico> {
    let prefixo = format!("{}/", instalacao.url_base());
    let relativo = url
        .strip_prefix(&prefixo)
        .ok_or(ErroLinkDoHistorico::EnderecoDoHistoricoNaoReconhecido)?;
    conferir_endereco_relativo(
        instalacao,
        relativo,
        AcaoDoSei::ProcedimentoConsultarHistorico,
        id,
    )
    .map(EnderecoDoHistorico)
    .map_err(|recusa| match recusa {
        EnderecoRecusado::NaoReconhecido => ErroLinkDoHistorico::EnderecoDoHistoricoNaoReconhecido,
        EnderecoRecusado::DeOutroProcesso => {
            ErroLinkDoHistorico::EnderecoDoHistoricoDeOutroProcesso
        }
    })
}

/// Forma GO: URL no `onclick` de cada `a` dentro de `div#divConsultarAndamento`.
fn do_onclick(html: &crate::tela_html::HtmlServido) -> Result<Vec<String>, ErroLinkDoHistorico> {
    let dom = crate::tela_html::arvore(html);
    let mut achados = Vec::new();
    for div in dom.com_id("divConsultarAndamento") {
        for a in div.elementos("a") {
            let bruto = a
                .atributo("onclick")
                .map(str::to_owned)
                .ok_or(ErroLinkDoHistorico::LinkDoHistoricoForaDaFormaObservada)?;
            if bruto == SEM_ARGUMENTO {
                continue;
            }
            let url = bruto
                .strip_prefix(COM_ARGUMENTO)
                .and_then(|resto| resto.strip_suffix("');"))
                .ok_or(ErroLinkDoHistorico::LinkDoHistoricoForaDaFormaObservada)?;
            achados.push(url.to_owned());
        }
    }
    Ok(achados)
}

/// Forma `UnB`: a linha da função seguida da linha que atribui o `src`.
fn do_script(html: &str) -> Result<Vec<String>, ErroLinkDoHistorico> {
    let linhas: Vec<&str> = html.lines().map(str::trim).collect();
    let mut achados = Vec::new();
    for (i, linha) in linhas.iter().enumerate() {
        if !linha.contains("function consultarAndamento") {
            continue;
        }
        let url = (*linha == FUNCAO)
            .then(|| linhas.get(i + 1))
            .flatten()
            .and_then(|seguinte| seguinte.strip_prefix(SRC))
            .and_then(|resto| resto.strip_suffix("';"))
            .ok_or(ErroLinkDoHistorico::LinkDoHistoricoForaDaFormaObservada)?;
        achados.push(url.to_owned());
    }
    Ok(achados)
}
