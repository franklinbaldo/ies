//! GET do Controle que preserva URL e `Content-Type`, e o POST real da
//! submissão derivada. Mesmas travas do GET: HTTPS na instalação autorizada,
//! sem redirects, 8 MB durante o recebimento e uma única tentativa.
use super::cliente_https::{self, CorpoHttps, Envio};
use super::resposta_http::{Corpo, Resposta};
use super::sessao::{CookieDaSessao, ReferenciasDaSessao};
use super::{
    FalhaTransporte, RespostaWeb, StatusHttpRecusado, decodificar_resposta, get_https,
    validar_origem,
};
use crate::formulario_web::{RespostaDoPost, SubmissaoDerivada};
use crate::instalacao::Instalacao;
use std::io::Read;

/// Tela do GET com o que o POST seguinte precisa: URL exata, tipo e instalação.
pub(crate) struct TelaDoControle {
    pub(crate) url: String,
    pub(crate) html: crate::tela_html::HtmlServido,
    pub(crate) mime: String,
    pub(crate) instalacao: Instalacao,
}

/// URL assinada e HTML nunca aparecem no `Debug`.
impl std::fmt::Debug for TelaDoControle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TelaDoControle")
            .field("url", &"<redigido>")
            .field("html", &"<redigido>")
            .field("mime", &self.mime)
            .finish_non_exhaustive()
    }
}

/// O GET é injetável; URL, origem e cookie passam pelas validações do GET
/// da caixa antes de qualquer conexão. `FnOnce`: uma única tentativa.
pub(crate) fn ler_tela_via<R: Read, F>(
    url: &str,
    cookie: &CookieDaSessao,
    origem_autorizada: &str,
    requisitar: F,
) -> Result<TelaDoControle, FalhaTransporte>
where
    F: FnOnce(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
{
    validar_origem(url, origem_autorizada)?;
    let instalacao =
        Instalacao::interpretar(origem_autorizada).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    requisitar_tela(url, cookie, instalacao, requisitar)
}

fn requisitar_tela<R: Read>(
    url: &str,
    cookie: &CookieDaSessao,
    instalacao: Instalacao,
    requisitar: impl FnOnce(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> Result<TelaDoControle, FalhaTransporte> {
    let resposta = requisitar(url, cookie.valor()?)?;
    let (html, mime) = decodificar_tela_get(&instalacao, url, resposta)?;
    Ok(TelaDoControle {
        url: url.to_owned(),
        html,
        mime,
        instalacao,
    })
}

/// Decodifica a resposta de um GET para uma URL já autorizada.
pub(crate) fn decodificar_tela_get<R: Read>(
    instalacao: &Instalacao,
    url: &str,
    resposta: RespostaWeb<R>,
) -> Result<(crate::tela_html::HtmlServido, String), FalhaTransporte> {
    // O 302 é dado, nunca seguido: só a entrada do login da instalação
    // vira sessão encerrada; qualquer outro 3xx continua recusado.
    if resposta.status_code == 302
        && resposta.localizacao.as_deref().is_some_and(|local| {
            crate::sessao_login::entrada_do_login::aponta_para_o_login(instalacao, url, local)
        })
    {
        return Err(FalhaTransporte::ControleRedirecionadoParaOLogin(
            StatusHttpRecusado::sem_mensagem(302),
        ));
    }
    let mime = resposta.mime.clone();
    Ok((decodificar_resposta(resposta)?, mime))
}

/// GET único do Controle com o retrato coerente da sessão (#222).
pub(crate) fn ler_tela_do_controle(
    referencias: &ReferenciasDaSessao,
) -> Result<TelaDoControle, FalhaTransporte> {
    ler_tela_via(
        referencias.url_do_controle(),
        referencias.cookie(),
        referencias.origem(),
        get_https,
    )
}

/// GET de uma tela publicada na mesma sessão, já conferida pelo leitor da
/// operação. Inclui a tentativa no orçamento.
pub(crate) fn ler_tela_contada(
    referencias: &ReferenciasDaSessao,
    url: &str,
    contagem: &mut super::contagem::ContagemDeRequisicoes,
) -> Result<TelaDoControle, FalhaTransporte> {
    ler_tela_publicada_via(
        url,
        referencias.cookie(),
        referencias.origem(),
        |url, cookie| {
            contagem.registrar();
            get_https(url, cookie)
        },
    )
}

fn ler_tela_publicada_via<R: Read>(
    url: &str,
    cookie: &CookieDaSessao,
    origem: &str,
    requisitar: impl FnOnce(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> Result<TelaDoControle, FalhaTransporte> {
    let endereco =
        crate::url_observada::UrlHttps::interpretar(url).ok_or(FalhaTransporte::UrlInvalida)?;
    let instalacao = Instalacao::interpretar(origem).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    if !instalacao.autoriza_controlador(endereco.host, endereco.caminho) {
        return Err(FalhaTransporte::OrigemNaoAutorizada);
    }
    requisitar_tela(url, cookie, instalacao, requisitar)
}

/// POST HTTPS único pelo cliente HTTPS (com o proxy do ambiente), sem
/// seguir redirects. A URL, a instalação e o corpo vêm da derivação;
/// `Origin` e `Referer` são os da tela servida. O `Content-Type` é o do
/// navegador, sem parâmetro: o corpo já está no charset da tela. Status,
/// MIME, limite e login ficam com o envio.
#[expect(
    clippy::needless_pass_by_value,
    reason = "A submissão é recebida por valor, como no `FnOnce` do envio: consumida numa única tentativa, sem cópia para retry"
)]
pub(crate) fn enviar_post(
    submissao: SubmissaoDerivada,
    cookie: &str,
) -> Result<RespostaDoPost<CorpoHttps>, FalhaTransporte> {
    let envio = envio_de(&submissao);
    let resposta = cliente_https::requisitar(
        cliente_https::PedidoHttp::Post(&envio),
        submissao.url(),
        cookie,
    )?;
    Ok(resposta_do_post(resposta))
}

/// POST consultivo gerador, com espera de leitura focal.
pub(crate) fn enviar_post_exportacao(
    submissao: &SubmissaoDerivada,
    cookie: &str,
) -> Result<RespostaDoPost<CorpoHttps>, FalhaTransporte> {
    let envio = envio_de(submissao);
    let resposta = cliente_https::requisitar_exportacao(
        cliente_https::PedidoHttp::Post(&envio),
        submissao.url(),
        cookie,
    )?;
    Ok(resposta_do_post(resposta))
}

/// GET HTTPS único que devolve também o `Location`: o 302 volta como dado,
/// nunca seguido (`ies processo NUP` precisa dele na entrada por id).
pub(crate) fn get_com_localizacao(
    url: &str,
    cookie: &str,
) -> Result<RespostaDoPost<CorpoHttps>, FalhaTransporte> {
    let resposta = cliente_https::requisitar(cliente_https::PedidoHttp::Get, url, cookie)?;
    Ok(resposta_do_post(resposta))
}

fn envio_de(submissao: &SubmissaoDerivada) -> Envio<'_> {
    Envio {
        tipo: SubmissaoDerivada::TIPO_DE_CONTEUDO,
        origem: submissao.origem(),
        referer: submissao.referer(),
        corpo: submissao.corpo(),
    }
}

fn resposta_do_post<R: std::io::BufRead>(resposta: Resposta<R>) -> RespostaDoPost<Corpo<R>> {
    let localizacao = resposta.cabecalho("location").map(str::to_owned);
    RespostaDoPost {
        resposta: cliente_https::resposta_web(resposta),
        localizacao,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    const URL: &str = "https://sei.exemplo.gov.br/sei/controlador.php?acao=procedimento_controlar&infra_hash=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    fn cookie() -> std::path::PathBuf {
        let caminho = std::env::temp_dir().join(format!(
            "ies-envio-post-cookie-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::write(&caminho, "PHPSESSID=SINTETICO").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&caminho, std::fs::Permissions::from_mode(0o600)).unwrap();
        }
        caminho
    }

    #[test]
    fn tela_preserva_url_e_tipo_e_recusa_origem_antes_do_cookie() {
        let arquivo = cookie();
        let tela = ler_tela_via(
            URL,
            &CookieDaSessao::ler(&arquivo),
            "https://sei.exemplo.gov.br/sei",
            |_, c| {
                assert_eq!(c, "PHPSESSID=SINTETICO");
                Ok(RespostaWeb {
                    status_code: 200,
                    mime: "text/html; charset=iso-8859-1".to_owned(),
                    content_length: None,
                    localizacao: None,
                    corpo: Cursor::new(b"<html>ok</html>".to_vec()),
                })
            },
        )
        .unwrap();
        assert_eq!(tela.url, URL);
        assert_eq!(tela.mime, "text/html; charset=iso-8859-1");
        assert!(!format!("{tela:?}").contains("aaaa"));
        let recusada = ler_tela_via(
            URL,
            &CookieDaSessao::ler(&arquivo),
            "https://outro.gov.br/sei",
            |_, _| -> Result<RespostaWeb<Cursor<Vec<u8>>>, FalhaTransporte> {
                panic!("não pode enviar fora da origem autorizada")
            },
        )
        .map(|_| ());
        assert_eq!(recusada, Err(FalhaTransporte::OrigemNaoAutorizada));
        std::fs::remove_file(arquivo).unwrap();
    }

    #[test]
    fn get_de_tela_publicada_aceita_as_acoes_de_lista_na_origem() {
        const ORIGEM: &str = "https://sei.exemplo.gov.br/sei";
        let cookie = CookieDaSessao::sintetico("PHPSESSID=SINTETICO");
        for acao in ["lixeira_listar", "procedimento_sobrestado_listar"] {
            let url = URL.replace("procedimento_controlar", acao);
            let tela = ler_tela_publicada_via(&url, &cookie, ORIGEM, |alvo, valor| {
                assert_eq!(alvo, url);
                assert_eq!(valor, "PHPSESSID=SINTETICO");
                Ok(RespostaWeb {
                    status_code: 200,
                    mime: "text/html; charset=utf-8".to_owned(),
                    content_length: None,
                    localizacao: None,
                    corpo: Cursor::new(b"<html>lista</html>"),
                })
            })
            .unwrap();
            assert_eq!(tela.url, url);
            assert_eq!(tela.html.as_str(), "<html>lista</html>");
            assert_eq!(
                ler_tela_publicada_via(
                    &url,
                    &cookie,
                    "https://outra.test/sei",
                    |_, _| -> Result<RespostaWeb<Cursor<&[u8]>>, FalhaTransporte> {
                        panic!("o transporte não deve receber o cookie em outra origem")
                    }
                )
                .map(|_| ()),
                Err(FalhaTransporte::OrigemNaoAutorizada)
            );
        }
    }
}
