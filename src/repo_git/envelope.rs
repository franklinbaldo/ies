//! Envelope HTML e codec base64url estrito para guardar um `git bundle` v2
//! dentro de um Texto Padrão do SEI (100% ASCII, compatível com ISO-8859-1).
use super::ErroRepo;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

/// Aviso exibido no primeiro parágrafo para quem abrir o texto padrão no SEI.
pub(crate) const LEGIVEL: &str = "Repositório Git guardado pelo IES (ies repo clonar). Não edite: o conteúdo é o pacote do Git, conferido pelo SHA-256 do cabeçalho.";
const TAMANHO_BLOCO: usize = 2000;
const FORMATO: &str = "ies-git-bundle";
const VERSAO: u32 = 1;
const CODEC: &str = "base64url";

/// Segundo parágrafo do texto padrão: metadados e hash de integridade do pacote.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CabecalhoDoRepo {
    pub(crate) formato: String,
    pub(crate) versao: u32,
    pub(crate) codec: String,
    pub(crate) sha256: String,
    pub(crate) bytes: usize,
    pub(crate) refs: BTreeMap<String, String>,
    pub(crate) head: String,
}

impl CabecalhoDoRepo {
    pub(crate) fn vazio() -> Self {
        Self {
            formato: FORMATO.to_owned(),
            versao: VERSAO,
            codec: CODEC.to_owned(),
            sha256: String::new(),
            bytes: 0,
            refs: BTreeMap::new(),
            head: String::new(),
        }
    }

    fn validar(&self, repositorio: &str) -> Result<(), ErroRepo> {
        let sha_ok = self.sha256.is_empty()
            || (self.sha256.len() == 64
                && self
                    .sha256
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
        if self.formato != FORMATO || self.versao != VERSAO || self.codec != CODEC || !sha_ok {
            return Err(ErroRepo::TextoSemRepositorio(repositorio.to_owned()));
        }
        Ok(())
    }
}

/// Bundle binário do repositório com suas refs e `HEAD`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Pacote {
    pub(crate) dados: Vec<u8>,
    pub(crate) refs: BTreeMap<String, String>,
    pub(crate) head: String,
}

/// Gera o fragmento HTML do texto padrão (1 parágrafo legível, 1 JSON ASCII e
/// N parágrafos base64url sem padding com até 2.000 caracteres cada).
pub(crate) fn gerar_envelope(pacote: Option<&Pacote>) -> String {
    let (cab, carga) = match pacote {
        None => (CabecalhoDoRepo::vazio(), String::new()),
        Some(p) => {
            let mut hasher = Sha256::new();
            hasher.update(&p.dados);
            let sha256 = hex::encode(hasher.finalize());
            let cab = CabecalhoDoRepo {
                formato: FORMATO.to_owned(),
                versao: VERSAO,
                codec: CODEC.to_owned(),
                sha256,
                bytes: p.dados.len(),
                refs: p.refs.clone(),
                head: p.head.clone(),
            };
            (cab, codificar_base64url(&p.dados))
        }
    };
    let json_ascii =
        serde_json::to_string(&cab).expect("serialização do cabeçalho JSON nunca falha");
    let mut paragrafos = Vec::new();
    paragrafos.push(format!("<p>{}</p>", html_escape::encode_text(LEGIVEL)));
    paragrafos.push(format!("<p>{}</p>", html_escape::encode_text(&json_ascii)));
    for fatia in carga.as_bytes().chunks(TAMANHO_BLOCO) {
        let trecho = std::str::from_utf8(fatia).expect("base64url é sempre ASCII");
        paragrafos.push(format!("<p>{trecho}</p>"));
    }
    paragrafos.join("\n")
}

/// Lê e valida integralmente o envelope HTML do texto padrão.
pub(crate) fn ler_envelope(
    html: &str,
    repositorio: &str,
) -> Result<(CabecalhoDoRepo, Vec<u8>), ErroRepo> {
    let partes = extrair_paragrafos(html);
    if partes.len() < 2 {
        return Err(ErroRepo::TextoSemRepositorio(repositorio.to_owned()));
    }
    let cabecalho: CabecalhoDoRepo = serde_json::from_str(&partes[1])
        .map_err(|_| ErroRepo::TextoSemRepositorio(repositorio.to_owned()))?;
    cabecalho.validar(repositorio)?;
    let carga = partes[2..].concat();
    let dados = decodificar_base64url_estrito(&carga)
        .ok_or_else(|| ErroRepo::RepositorioCorrompido(repositorio.to_owned()))?;
    let sha = if dados.is_empty() {
        String::new()
    } else {
        let mut hasher = Sha256::new();
        hasher.update(&dados);
        hex::encode(hasher.finalize())
    };
    if dados.len() != cabecalho.bytes || sha != cabecalho.sha256 {
        return Err(ErroRepo::RepositorioCorrompido(repositorio.to_owned()));
    }
    Ok((cabecalho, dados))
}

fn extrair_paragrafos(html: &str) -> Vec<String> {
    let desescapado = html_escape::decode_html_entities(html).into_owned();
    for forma in [html, desescapado.as_str()] {
        let achados = varrer_paragrafos(forma);
        if !achados.is_empty() {
            return achados;
        }
    }
    Vec::new()
}

fn varrer_paragrafos(html: &str) -> Vec<String> {
    let minusculo = html.to_ascii_lowercase();
    let mut partes = Vec::new();
    let mut cursor = 0;
    while let Some(rel_inicio) = minusculo[cursor..].find("<p") {
        let inicio_tag = cursor + rel_inicio;
        let apos_p = inicio_tag + 2;
        let proximo = minusculo.as_bytes().get(apos_p).copied();
        if !matches!(proximo, Some(b'>' | b' ' | b'\t' | b'\n' | b'\r')) {
            cursor = apos_p;
            continue;
        }
        let Some(rel_fecha_abertura) = minusculo[apos_p..].find('>') else {
            break;
        };
        let inicio_conteudo = apos_p + rel_fecha_abertura + 1;
        let Some(rel_fim) = minusculo[inicio_conteudo..].find("</p") else {
            break;
        };
        let fim_conteudo = inicio_conteudo + rel_fim;
        let Some(rel_fecha_fim) = minusculo[fim_conteudo..].find('>') else {
            break;
        };
        let texto = html_escape::decode_html_entities(&html[inicio_conteudo..fim_conteudo])
            .trim()
            .to_owned();
        partes.push(texto);
        cursor = fim_conteudo + rel_fecha_fim + 1;
    }
    partes
}

const ALFABETO_B64URL: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn codificar_base64url(dados: &[u8]) -> String {
    let mut out = String::with_capacity((dados.len() * 4).div_ceil(3));
    for bloco in dados.chunks(3) {
        let b0 = u32::from(bloco[0]);
        let b1 = bloco.get(1).copied().map_or(0, u32::from);
        let b2 = bloco.get(2).copied().map_or(0, u32::from);
        let triplo = (b0 << 16) | (b1 << 8) | b2;
        out.push(ALFABETO_B64URL[((triplo >> 18) & 63) as usize] as char);
        out.push(ALFABETO_B64URL[((triplo >> 12) & 63) as usize] as char);
        if bloco.len() > 1 {
            out.push(ALFABETO_B64URL[((triplo >> 6) & 63) as usize] as char);
        }
        if bloco.len() > 2 {
            out.push(ALFABETO_B64URL[(triplo & 63) as usize] as char);
        }
    }
    out
}

fn valor_b64url(byte: u8) -> Option<u32> {
    match byte {
        b'A'..=b'Z' => Some(u32::from(byte - b'A')),
        b'a'..=b'z' => Some(u32::from(byte - b'a' + 26)),
        b'0'..=b'9' => Some(u32::from(byte - b'0' + 52)),
        b'-' => Some(62),
        b'_' => Some(63),
        _ => None,
    }
}

/// Decodifica base64url sem padding exigindo forma canônica (detecta bits de
/// enchimento adulterados).
fn decodificar_base64url_estrito(texto: &str) -> Option<Vec<u8>> {
    if texto.is_empty() {
        return Some(Vec::new());
    }
    if texto.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::with_capacity((texto.len() * 3) / 4);
    for bloco in texto.as_bytes().chunks(4) {
        let c0 = valor_b64url(bloco[0])?;
        let c1 = valor_b64url(bloco[1])?;
        let c2 = if bloco.len() > 2 {
            valor_b64url(bloco[2])?
        } else {
            0
        };
        let c3 = if bloco.len() > 3 {
            valor_b64url(bloco[3])?
        } else {
            0
        };
        let triplo = (c0 << 18) | (c1 << 12) | (c2 << 6) | c3;
        out.push((triplo >> 16) as u8);
        if bloco.len() > 2 {
            out.push(((triplo >> 8) & 0xff) as u8);
        }
        if bloco.len() > 3 {
            out.push((triplo & 0xff) as u8);
        }
    }
    (codificar_base64url(&out) == texto).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn envelope_vazio_e_com_pacote_fazem_ida_e_volta() {
        let vazio_html = gerar_envelope(None);
        let (cab_vazio, bytes_vazio) = ler_envelope(&vazio_html, "demo").unwrap();
        assert_eq!(cab_vazio.sha256, "");
        assert_eq!(cab_vazio.bytes, 0);
        assert!(bytes_vazio.is_empty());

        let mut refs = BTreeMap::new();
        refs.insert("refs/heads/main".to_owned(), "a".repeat(40));
        let pacote = Pacote {
            dados: (0u8..=255).cycle().take(4500).collect(),
            refs: refs.clone(),
            head: "refs/heads/main".to_owned(),
        };
        let html = gerar_envelope(Some(&pacote));
        // Fatiado em múltiplos parágrafos de até 2000 chars.
        assert!(html.lines().count() >= 5);
        let (cab, lido) = ler_envelope(&html, "demo").unwrap();
        assert_eq!(cab.bytes, 4500);
        assert_eq!(cab.refs, refs);
        assert_eq!(cab.head, "refs/heads/main");
        assert_eq!(lido, pacote.dados);

        // Suporta HTML escapado uma vez (como alguns editores do SEI 5 devolvem).
        let escapado = html_escape::encode_text(&html).into_owned();
        let (_, lido_esc) = ler_envelope(&escapado, "demo").unwrap();
        assert_eq!(lido_esc, pacote.dados);
    }

    #[test]
    fn rejeita_texto_comum_e_pacote_corrompido() {
        assert!(matches!(
            ler_envelope("<p>Apenas um despacho comum.</p>", "demo"),
            Err(ErroRepo::TextoSemRepositorio(_))
        ));
        let pacote = Pacote {
            dados: b"conteudo-qualquer".to_vec(),
            refs: BTreeMap::new(),
            head: String::new(),
        };
        let html = gerar_envelope(Some(&pacote));
        let adulterado = html.replace("Y29udGV1ZG8", "Z29udGV1ZG8");
        assert!(matches!(
            ler_envelope(&adulterado, "demo"),
            Err(ErroRepo::RepositorioCorrompido(_))
        ));
        // Bit de padding alterado não pode passar.
        let ruim = decodificar_base64url_estrito("AB");
        assert!(ruim.is_none());
    }
}
