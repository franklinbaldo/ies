//! Cliente HTTPS único do IES: login, GET do Controle e POST dos comandos,
//! sobre `ureq` com `native-tls`. Uma tentativa por pedido, sem
//! redirecionamento e sem retry; proxy do ambiente (`HTTPS_PROXY`) pelo
//! próprio `ureq`. O corpo é entregue em fluxo (`resposta_http`): o limite
//! de leitura é de quem consome. Contrato: contracts/cli.md, "Transporte HTTPS".
use super::resposta_http::{Corpo, Resposta};
use super::{FalhaTransporte, RespostaWeb};
use crate::instalacao::host_valido;
use std::io::{BufRead, BufReader, Read};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

const TEMPO_LIMITE: Duration = Duration::from_secs(30);
const ESPERA_EXPORTACAO: Duration = Duration::from_secs(300);
/// Identificação honesta do cliente; nenhuma instalação a exigiu.
const AGENTE: &str = concat!("ies/", env!("CARGO_PKG_VERSION"));

/// Corpo em fluxo de uma resposta real.
pub(crate) type CorpoHttps = Corpo<BufReader<ureq::BodyReader<'static>>>;

/// Corpo e cabeçalhos próprios de um POST.
pub(crate) struct Envio<'a> {
    pub(crate) tipo: &'a str,
    pub(crate) origem: String,
    pub(crate) referer: &'a str,
    pub(crate) corpo: &'a [u8],
}

/// Corpo de POST multipart preparado sem copiar o arquivo inteiro.
pub(crate) struct EnvioEmFluxo<'a, R: Read> {
    pub(crate) tipo: &'a str,
    pub(crate) origem: &'a str,
    pub(crate) referer: &'a str,
    pub(crate) tamanho: u64,
    pub(crate) corpo: R,
}

/// Só URL HTTPS absoluta, sem porta, fragmento ou byte fora do ASCII visível.
fn validar(url: &str) -> Result<(), FalhaTransporte> {
    let host = url
        .strip_prefix("https://")
        .and_then(|resto| resto.split_once('/'))
        .map(|(host, _)| host)
        .ok_or(FalhaTransporte::UrlInvalida)?;
    if !host_valido(host) || !url.bytes().all(|b| (33..=126).contains(&b)) || url.contains('#') {
        return Err(FalhaTransporte::UrlInvalida);
    }
    Ok(())
}

fn agente() -> Result<&'static ureq::Agent, FalhaTransporte> {
    static AGENTE_HTTP: OnceLock<Option<ureq::Agent>> = OnceLock::new();
    AGENTE_HTTP
        .get_or_init(|| {
            let proxy = std::env::var("IES_REPLAY_HTTP_PROXY").ok()?;
            let porta = proxy.strip_prefix("http://127.0.0.1:")?;
            if porta.parse::<u16>().ok()? == 0 || !porta.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let proxy = ureq::Proxy::new(&proxy).ok()?;
            let certificado = std::fs::read(std::env::var_os("IES_REPLAY_TLS_CA")?).ok()?;
            let ca = ureq::tls::Certificate::from_pem(&certificado).ok()?;
            Some(
                ureq::Agent::config_builder()
                    .tls_config(
                        ureq::tls::TlsConfig::builder()
                            .provider(ureq::tls::TlsProvider::NativeTls)
                            .root_certs(ureq::tls::RootCerts::new_with_certs(&[ca]))
                            .build(),
                    )
                    .proxy(Some(proxy))
                    .max_redirects(0)
                    .max_redirects_will_error(false)
                    .http_status_as_error(false)
                    .user_agent(AGENTE)
                    .timeout_connect(Some(TEMPO_LIMITE))
                    .timeout_per_read(Some(TEMPO_LIMITE))
                    .timeout_per_write(Some(TEMPO_LIMITE))
                    .build()
                    .into(),
            )
        })
        .as_ref()
        .ok_or(FalhaTransporte::Proxy)
}

fn falha(erro: &ureq::Error) -> FalhaTransporte {
    match erro {
        ureq::Error::BadUri(_) => FalhaTransporte::UrlInvalida,
        ureq::Error::InvalidProxyUrl | ureq::Error::ConnectProxyFailed(_) => FalhaTransporte::Proxy,
        ureq::Error::StatusCode(_)
        | ureq::Error::Http(_)
        | ureq::Error::Protocol(_)
        | ureq::Error::Io(_)
        | ureq::Error::Timeout(_)
        | ureq::Error::HostNotFound
        | ureq::Error::RedirectFailed
        | ureq::Error::ConnectionFailed
        | ureq::Error::BodyExceedsLimit(_)
        | ureq::Error::TooManyRedirects
        | ureq::Error::Tls(_)
        | ureq::Error::Pem(_)
        | ureq::Error::NativeTls(_)
        | ureq::Error::Der(_)
        | ureq::Error::RequireHttpsOnly(_)
        | ureq::Error::LargeResponseHeader(..)
        | ureq::Error::TlsRequired
        | ureq::Error::Other(_)
        | _ => FalhaTransporte::Rede,
    }
}

fn resposta(
    resposta: ureq::http::Response<ureq::Body>,
) -> Resposta<BufReader<ureq::BodyReader<'static>>> {
    let status = resposta.status().as_u16();
    let cabecalhos = resposta
        .headers()
        .iter()
        .map(|(nome, valor)| {
            (
                nome.as_str().to_owned(),
                super::resposta_http::texto_do_cabecalho(valor.as_bytes()),
            )
        })
        .collect();
    let corpo = Corpo::novo(
        BufReader::new(resposta.into_body().into_reader()),
        (300..400).contains(&status),
    );
    Resposta::nova(status, cabecalhos, corpo)
}

/// Pedidos reais tentados por este processo (todos os comandos e o
/// login), registrados ANTES do envio: só o relogin das leituras os lê.
static PEDIDOS_DO_PROCESSO: AtomicUsize = AtomicUsize::new(0);

/// Total de pedidos reais tentados até agora pelo processo.
pub(crate) fn pedidos_do_processo() -> usize {
    PEDIDOS_DO_PROCESSO.load(Ordering::Relaxed)
}

/// Um pedido, uma tentativa, sem redirecionamento nem retry.
pub(crate) fn requisitar(
    metodo: &str,
    url: &str,
    cookie: &str,
    envio: Option<&Envio<'_>>,
) -> Result<Resposta<BufReader<ureq::BodyReader<'static>>>, FalhaTransporte> {
    requisitar_com_espera(metodo, url, cookie, envio, None)
}

/// Somente geração e download da exportação pedem espera prolongada.
pub(crate) fn requisitar_exportacao(
    metodo: &str,
    url: &str,
    cookie: &str,
    envio: Option<&Envio<'_>>,
) -> Result<Resposta<BufReader<ureq::BodyReader<'static>>>, FalhaTransporte> {
    requisitar_com_espera(metodo, url, cookie, envio, Some(ESPERA_EXPORTACAO))
}

fn espera_de_leitura<B>(
    pedido: ureq::RequestBuilder<B>,
    espera: Option<Duration>,
) -> ureq::RequestBuilder<B> {
    match espera {
        Some(tempo) => pedido.config().timeout_per_read(Some(tempo)).build(),
        None => pedido,
    }
}

fn requisitar_com_espera(
    metodo: &str,
    url: &str,
    cookie: &str,
    envio: Option<&Envio<'_>>,
    espera: Option<Duration>,
) -> Result<Resposta<BufReader<ureq::BodyReader<'static>>>, FalhaTransporte> {
    validar(url)?;
    PEDIDOS_DO_PROCESSO.fetch_add(1, Ordering::Relaxed);
    let resultado = match envio {
        Some(e) if metodo == "POST" => {
            espera_de_leitura(cabecalhos(agente()?.post(url), cookie), espera)
                .header("Content-Type", e.tipo)
                .header("Origin", &e.origem)
                .header("Referer", e.referer)
                .send(e.corpo)
        }
        _ => espera_de_leitura(cabecalhos(agente()?.get(url), cookie), espera).call(),
    };
    resultado.map(resposta).map_err(|erro| falha(&erro))
}

/// POST multipart de tamanho conhecido, transmitido diretamente do leitor.
/// Uma única tentativa. A operação avalia o efeito de eventual interrupção.
pub(crate) fn requisitar_em_fluxo<R: Read>(
    url: &str,
    cookie: &str,
    envio: EnvioEmFluxo<'_, R>,
) -> Result<Resposta<BufReader<ureq::BodyReader<'static>>>, FalhaTransporte> {
    validar(url)?;
    PEDIDOS_DO_PROCESSO.fetch_add(1, Ordering::Relaxed);
    let mut corpo = envio.corpo.take(envio.tamanho);
    cabecalhos(agente()?.post(url), cookie)
        .header("Content-Type", envio.tipo)
        .header("Content-Length", envio.tamanho.to_string())
        .header("Origin", envio.origem)
        .header("Referer", envio.referer)
        .send(ureq::SendBody::from_reader(&mut corpo))
        .map(resposta)
        .map_err(|erro| falha(&erro))
}

fn cabecalhos<B>(pedido: ureq::RequestBuilder<B>, cookie: &str) -> ureq::RequestBuilder<B> {
    let pedido = pedido
        .header("Accept", "text/html,application/xhtml+xml")
        .header("Accept-Encoding", "identity");
    if cookie.is_empty() {
        pedido
    } else {
        pedido.header("Cookie", cookie)
    }
}

/// Resposta como `RespostaWeb` dos comandos, sem ler o corpo.
pub(crate) fn resposta_web<R: BufRead>(resposta: Resposta<R>) -> RespostaWeb<Corpo<R>> {
    let mime = resposta
        .cabecalho("content-type")
        .unwrap_or_default()
        .to_owned();
    RespostaWeb {
        status_code: i32::from(resposta.status),
        mime,
        content_length: resposta.corpo.tamanho_declarado(),
        localizacao: resposta.cabecalho("location").map(str::to_owned),
        corpo: resposta.corpo,
    }
}

#[cfg(test)]
#[path = "cliente_https/testes_espera.rs"]
mod testes_espera;
