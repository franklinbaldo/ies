//! Gravação atômica da sessão (temporário `0600`, `fsync`, `rename`, pela
//! gravação privada única `crate::arquivo_privado`), o
//! marcador de geração e o lock entre processos, só com a `std`.
//! `<url-controle>.lock` e `<url-controle>.geracao` ficam ao lado do
//! arquivo da URL do Controle.
use super::erro::ErroDeIo;
use super::{Credenciais, ErroLogin};
use crate::arquivo_privado::{
    ErroArquivoPrivado, ErroDaTrava, FalhaDaGravacao, Parcial, Politica, TravaDeArquivo,
    travar_com_espera,
};
use crate::configuracao::{ArquivoPrivado, ArquivosDeAcesso};
use sha2::{Digest, Sha256};
use std::fs::OpenOptions;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Intervalo entre tentativas de obter o lock.
const PASSO_DA_ESPERA: Duration = Duration::from_millis(50);

fn abrir_privado(opcoes: &mut OpenOptions) -> &mut OpenOptions {
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opcoes.mode(0o600);
    }
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // O_NOFOLLOW: o último componente não pode ser link simbólico.
        opcoes.custom_flags(0o400_000);
    }
    opcoes
}

/// Espera até `espera` pelo lock de `<url-controle>.lock` (`flock`
/// exclusivo da `std`). Nada é pedido ao SEI sem ele. Ocupado no prazo
/// vira `LoginEmAndamentoEmOutroProcesso`; falha de E/S, a causa inteira.
pub(crate) fn travar_o_login(
    url_controle: &Path,
    espera: Duration,
) -> Result<TravaDeArquivo, ErroLogin> {
    let caminho = caminho_ao_lado(url_controle, ".lock");
    let arquivo = abrir_privado(OpenOptions::new().write(true).create(true))
        .open(&caminho)
        .map_err(|erro| ErroLogin::ArquivoDeLockDoLoginInacessivel(ErroDeIo::new(erro)))?;
    travar_com_espera(arquivo, espera, PASSO_DA_ESPERA).map_err(|erro| match erro {
        ErroDaTrava::Ocupada => ErroLogin::LoginEmAndamentoEmOutroProcesso,
        ErroDaTrava::Ilegivel(erro) => {
            ErroLogin::ArquivoDeLockDoLoginInacessivel(ErroDeIo::new(erro))
        }
    })
}

/// `<arquivo><sufixo>` no mesmo diretório.
pub(crate) fn caminho_ao_lado(arquivo: &Path, sufixo: &str) -> PathBuf {
    let mut nome = arquivo.as_os_str().to_owned();
    nome.push(sufixo);
    PathBuf::from(nome)
}

/// Geração da sessão: o SHA-256 hexadecimal do cookie sem espaços nas
/// pontas, o mesmo `cookie_sha256` do marcador. O índice local usa-a como
/// chave opaca dos links assinados (ADR 0003); o cookie nunca sai daqui.
pub(crate) fn geracao_da_sessao(cookie: &str) -> String {
    sha256(cookie)
}

/// Identidade de um par já lido, incluindo mudanças de URL na mesma sessão.
pub(crate) fn geracao_do_par(cookie: &str, url: &str) -> String {
    format!("{}:{}", sha256(cookie), sha256(url))
}

fn par_gravado(arquivos: &ArquivosDeAcesso) -> Option<(String, String)> {
    let ler = |caminho: &Path| {
        crate::arquivo_privado::ler(caminho, 8_192)
            .ok()
            .map(|texto| texto.trim().to_owned())
            .filter(|texto| !texto.is_empty())
    };
    let cookie = ler(&arquivos.cookie)?;
    let url = ler(&arquivos.url_controle)?;
    Some((cookie, url))
}

fn sha256(texto: &str) -> String {
    hex::encode(Sha256::digest(texto.trim().as_bytes()))
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Marcador {
    geracao: u64,
    instalacao: String,
    cookie_sha256: String,
    url_controle_sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    vinculo_da_conta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    continuidade_da_conta: Option<String>,
}

struct PublicacaoDaGeracao {
    numero: u64,
    parciais: Vec<(Parcial, ArquivoPrivado)>,
}

// Exceção inventariada (#183): leitura local do marcador de consistência
// próprio da escrita atômica. O formato é só deste módulo; a leitura
// coerente (`ReferenciasDaSessao`, #222) o confere por `marcador_confere`.
fn ler_marcador(arquivos: &ArquivosDeAcesso) -> Result<Option<Marcador>, ErroMarcadorDaSessao> {
    let caminho = caminho_ao_lado(&arquivos.url_controle, ".geracao");
    match crate::arquivo_privado::ler(&caminho, 4096) {
        Ok(texto) => serde_json::from_str(&texto).map(Some).map_err(|erro| {
            ErroMarcadorDaSessao::ForaDoFormato {
                linha: erro.line(),
                coluna: erro.column(),
            }
        }),
        Err(ErroArquivoPrivado::Ausente) => Ok(None),
        Err(falha) => Err(ErroMarcadorDaSessao::Ilegivel(falha)),
    }
}

/// O marcador `.geracao` existe e não foi lido. O conteúdo (hashes) não
/// entra no erro; do JSON fica só a posição.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum ErroMarcadorDaSessao {
    Ilegivel(#[source] ErroArquivoPrivado),
    ForaDoFormato { linha: usize, coluna: usize },
}

/// O texto de um marcador confere com a URL e o cookie (os SHA-256 dele).
/// JSON inválido não confere. Usado pela leitura coerente (#222).
pub(crate) fn marcador_confere(marcador: &str, url: &str, cookie: &str) -> bool {
    serde_json::from_str::<Marcador>(marcador)
        .is_ok_and(|m| m.cookie_sha256 == sha256(cookie) && m.url_controle_sha256 == sha256(url))
}

/// Continuidade de um marcador já conferido com o par. O vínculo antigo
/// permite preservar a prova na primeira renovação após a migração.
pub(crate) fn continuidade_do_marcador(marcador: &str) -> Option<String> {
    let m = serde_json::from_str::<Marcador>(marcador).ok()?;
    m.continuidade_da_conta.or(m.vinculo_da_conta)
}

/// `Ok(false)` se o marcador existe e não corresponde a estes conteúdos;
/// `Ok(true)` sem marcador (sessão preparada fora do `ies login`).
pub(crate) fn mesma_geracao(
    arquivos: &ArquivosDeAcesso,
    url: &str,
    cookie: &str,
) -> Result<bool, ErroMarcadorDaSessao> {
    match ler_marcador(arquivos)? {
        None => Ok(true),
        Some(m) => Ok(m.cookie_sha256 == sha256(cookie) && m.url_controle_sha256 == sha256(url)),
    }
}

/// Confere o vínculo de uma sessão publicada por este IES. Sessões
/// legadas podem renovar e ganham o vínculo na próxima publicação.
pub(super) fn conferir_conta_do_relogin(
    arquivos: &ArquivosDeAcesso,
    instalacao: &str,
    credenciais: &Credenciais,
) -> Result<(), ErroLogin> {
    let Some(marcador) = ler_marcador(arquivos).map_err(ErroLogin::MarcadorDaSessaoIlegivel)?
    else {
        return Ok(());
    };
    let Some(vinculo) = marcador.vinculo_da_conta else {
        return Ok(());
    };
    let Some((cookie, url)) = par_gravado(arquivos) else {
        return Err(ErroLogin::SessaoNaoConfereComMarcadorNoRelogin);
    };
    if marcador.cookie_sha256 != sha256(&cookie) || marcador.url_controle_sha256 != sha256(&url) {
        return Err(ErroLogin::SessaoNaoConfereComMarcadorNoRelogin);
    }
    if marcador.instalacao != instalacao || vinculo != credenciais.vinculo_da_conta(&cookie) {
        return Err(ErroLogin::ContaConfiguradaDiferenteDaSessao);
    }
    Ok(())
}

/// A falha da gravação privada única nos erros da sessão: link no
/// nome final é destino não regular; ancestral link é aceito.
fn traduzir(falha: FalhaDaGravacao, papel: ArquivoPrivado) -> ErroLogin {
    match falha {
        FalhaDaGravacao::DestinoNaoEhArquivoRegular => {
            ErroLogin::DestinoDaSessaoNaoEhArquivoRegular(papel)
        }
        #[cfg(unix)]
        FalhaDaGravacao::DiretorioGravavelPorOutros => {
            ErroLogin::DiretorioDaSessaoGravavelPorOutros(papel)
        }
        FalhaDaGravacao::SemNomeDeArquivo
        | FalhaDaGravacao::DiretorioAusente
        | FalhaDaGravacao::DiretorioNaoConsultado(_)
        | FalhaDaGravacao::DestinoJaExiste
        | FalhaDaGravacao::AcimaDoLimite
        | FalhaDaGravacao::CriacaoFalhou(_)
        | FalhaDaGravacao::EscritaFalhou
        | FalhaDaGravacao::ErroDeIoNaEscrita(_)
        | FalhaDaGravacao::NivelDoCaminhoNaoEhDiretorio
        | FalhaDaGravacao::NivelDoCaminhoIlegivel(_)
        | FalhaDaGravacao::CriacaoDoDiretorioFalhou(_)
        | FalhaDaGravacao::CriacaoDoTemporarioFalhou(_)
        | FalhaDaGravacao::NomesDeTemporarioEsgotados
        | FalhaDaGravacao::ConfirmacaoFalhou(_) => ErroLogin::GravacaoDaSessaoFalhou(papel),
    }
}

/// Temporário `0600` no diretório do destino, gravado e sincronizado
/// (`crate::arquivo_privado`, substituição atómica); confere antes que o
/// destino está ausente ou é arquivo regular e que o diretório real não é
/// gravável por outros.
fn preparar(destino: &Path, conteudo: &str, papel: ArquivoPrivado) -> Result<Parcial, ErroLogin> {
    let traduzir = |falha| traduzir(falha, papel);
    let mut parcial =
        Parcial::abrir(destino, Politica::substituicao().diretorio_do_ies()).map_err(traduzir)?;
    parcial.escrever(conteudo.as_bytes()).map_err(traduzir)?;
    parcial.sincronizar().map_err(traduzir)?;
    Ok(parcial)
}

/// Publica os parciais em ordem; o primeiro que falha descarta os
/// restantes (no `Drop`), sem publicar nenhum deles.
fn publicar(parciais: Vec<(Parcial, ArquivoPrivado)>) -> Result<(), ErroLogin> {
    for (parcial, papel) in parciais {
        parcial
            .confirmar()
            .map_err(|falha| traduzir(falha, papel))?;
    }
    Ok(())
}

/// Depois de `ies unidade trocar` (#205): a mesma sessão (cookie) passa a
/// abrir pelo Controle da unidade nova. Grava a URL e, se houver marcador,
/// o marcador com o mesmo número de geração, o mesmo cookie e a URL nova,
/// para `ies login` reconhecer a sessão. O cookie não é regravado.
/// Chamado com o lock do login obtido.
pub(crate) fn regravar_url_do_controle(
    arquivos: &ArquivosDeAcesso,
    url: &str,
    cookie: &str,
) -> Result<(), ErroLogin> {
    let geracao_caminho = caminho_ao_lado(&arquivos.url_controle, ".geracao");
    let papel = ArquivoPrivado::UrlControle;
    let marcador = ler_marcador(arquivos)
        .map_err(ErroLogin::MarcadorDaSessaoIlegivel)?
        .map(|m| Marcador {
            cookie_sha256: sha256(cookie),
            url_controle_sha256: sha256(url),
            ..m
        });
    let mut parciais = vec![(
        preparar(&arquivos.url_controle, &format!("{url}\n"), papel)?,
        papel,
    )];
    if let Some(m) = marcador {
        let json = serde_json::to_string(&m)
            .map_err(|erro| ErroLogin::SerializacaoDaSessaoFalhou(papel, erro.classify()))?;
        parciais.push((
            preparar(&geracao_caminho, &format!("{json}\n"), papel)?,
            papel,
        ));
    }
    publicar(parciais)
}

/// Publica a geração com o lock do login obtido.
pub(crate) fn gravar(
    arquivos: &ArquivosDeAcesso,
    instalacao: &str,
    url: &str,
    cookie: &str,
    credenciais: Option<&Credenciais>,
) -> Result<u64, ErroLogin> {
    let gravacao = preparar_geracao(arquivos, instalacao, url, cookie, credenciais)?;
    publicar(gravacao.parciais)?;
    Ok(gravacao.numero)
}

fn preparar_geracao(
    arquivos: &ArquivosDeAcesso,
    instalacao: &str,
    url: &str,
    cookie: &str,
    credenciais: Option<&Credenciais>,
) -> Result<PublicacaoDaGeracao, ErroLogin> {
    let geracao_caminho = caminho_ao_lado(&arquivos.url_controle, ".geracao");
    let anterior = ler_marcador(arquivos).map_err(ErroLogin::MarcadorDaSessaoIlegivel)?;
    let vinculo_da_conta = credenciais.map(|credenciais| credenciais.vinculo_da_conta(cookie));
    let continuidade_da_conta =
        continuidade_da_conta_anterior(anterior.as_ref(), arquivos, instalacao, credenciais)
            .or_else(|| vinculo_da_conta.clone());
    let marcador = Marcador {
        geracao: anterior.as_ref().map_or(1, |m| m.geracao + 1),
        instalacao: instalacao.to_owned(),
        cookie_sha256: sha256(cookie),
        url_controle_sha256: sha256(url),
        vinculo_da_conta,
        continuidade_da_conta,
    };
    let json = serde_json::to_string(&marcador).map_err(|erro| {
        ErroLogin::SerializacaoDaSessaoFalhou(ArquivoPrivado::UrlControle, erro.classify())
    })?;
    let destinos = [
        (
            &arquivos.cookie,
            ArquivoPrivado::Cookie,
            format!("{cookie}\n"),
        ),
        (
            &arquivos.url_controle,
            ArquivoPrivado::UrlControle,
            format!("{url}\n"),
        ),
        (
            &geracao_caminho,
            ArquivoPrivado::UrlControle,
            format!("{json}\n"),
        ),
    ];
    // Todos preparados (destinos conferidos) antes do primeiro `rename`.
    let mut parciais = Vec::new();
    if anterior.is_none() {
        // Fecha a janela em que o leitor ainda aceita um par sem marcador.
        // Se o par anterior está disponível, ele continua válido até ser alterado.
        let mut inicial = Marcador {
            geracao: 0,
            instalacao: instalacao.to_owned(),
            cookie_sha256: marcador.cookie_sha256.clone(),
            url_controle_sha256: marcador.url_controle_sha256.clone(),
            vinculo_da_conta: marcador.vinculo_da_conta.clone(),
            continuidade_da_conta: marcador.continuidade_da_conta.clone(),
        };
        if let Some((cookie, url)) = par_gravado(arquivos) {
            inicial.cookie_sha256 = sha256(&cookie);
            inicial.url_controle_sha256 = sha256(&url);
            inicial.vinculo_da_conta = None;
            inicial.continuidade_da_conta = None;
        }
        let papel = ArquivoPrivado::UrlControle;
        let json = serde_json::to_string(&inicial)
            .map_err(|erro| ErroLogin::SerializacaoDaSessaoFalhou(papel, erro.classify()))?;
        parciais.push((
            preparar(&geracao_caminho, &format!("{json}\n"), papel)?,
            papel,
        ));
    }
    for (destino, papel, conteudo) in &destinos {
        parciais.push((preparar(destino, conteudo, *papel)?, *papel));
    }
    Ok(PublicacaoDaGeracao {
        numero: marcador.geracao,
        parciais,
    })
}

/// Só herda continuidade se o marcador anterior descreve o par que ainda
/// está publicado e comprova a mesma instalação e conta usando o cookie antigo.
fn continuidade_da_conta_anterior(
    anterior: Option<&Marcador>,
    arquivos: &ArquivosDeAcesso,
    instalacao: &str,
    credenciais: Option<&Credenciais>,
) -> Option<String> {
    let anterior = anterior?;
    let credenciais = credenciais?;
    let (cookie, url) = par_gravado(arquivos)?;
    let vinculo_atual = credenciais.vinculo_da_conta(&cookie);
    if anterior.cookie_sha256 != sha256(&cookie)
        || anterior.url_controle_sha256 != sha256(&url)
        || anterior.instalacao != instalacao
        || anterior.vinculo_da_conta.as_deref() != Some(vinculo_atual.as_str())
    {
        return None;
    }
    anterior
        .continuidade_da_conta
        .clone()
        .or_else(|| anterior.vinculo_da_conta.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sessao_login::tests_apoio::{Ambiente, ORIGEM, url_do_controle};
    use crate::transporte::FalhaTransporte;
    use crate::transporte::sessao::ReferenciasDaSessao;

    #[test]
    fn primeira_geracao_vincula_o_par_novo_antes_do_marcador_final() {
        let ambiente = Ambiente::novo();
        let arquivos = &ambiente.arquivos;
        let url = url_do_controle();
        let cookie = "PHPSESSID=NOVO";
        let conta = Credenciais::interpretar("usuario=u\nsenha=s\norgao=O\n").unwrap();
        let outra = Credenciais::interpretar("usuario=v\nsenha=s\norgao=O\n").unwrap();
        let publicacao = preparar_geracao(arquivos, ORIGEM, &url, cookie, Some(&conta)).unwrap();
        let mut etapas = publicacao.parciais.into_iter();
        for (parcial, _) in etapas.by_ref().take(3) {
            parcial.confirmar().unwrap();
        }
        // O processo parou antes de publicar o marcador final.
        assert_eq!(etapas.count(), 1);
        assert_eq!(mesma_geracao(arquivos, &url, cookie), Ok(true));
        assert!(conferir_conta_do_relogin(arquivos, ORIGEM, &conta).is_ok());
        assert_eq!(
            conferir_conta_do_relogin(arquivos, ORIGEM, &outra),
            Err(ErroLogin::ContaConfiguradaDiferenteDaSessao)
        );
    }

    #[test]
    fn primeira_geracao_protege_o_par_antes_de_publicar_o_cookie() {
        let ambiente = Ambiente::novo();
        let arquivos = &ambiente.arquivos;
        let url_antiga = url_do_controle();
        let url_nova = url_antiga.replace("110000849", "110000850");
        let cookie_antigo = "PHPSESSID=ANTIGO";
        let cookie_novo = "PHPSESSID=NOVO";
        ambiente.gravar_sessao(&url_antiga, cookie_antigo);
        let ler =
            || ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie);

        let publicacao = preparar_geracao(arquivos, ORIGEM, &url_nova, cookie_novo, None).unwrap();
        assert_eq!(publicacao.numero, 1);
        let mut etapas = publicacao.parciais.into_iter();
        etapas.next().unwrap().0.confirmar().unwrap();
        let antiga = ler().unwrap();
        assert_eq!(antiga.url_do_controle(), url_antiga);
        assert_eq!(antiga.cookie().valor(), Ok(cookie_antigo));
        assert_eq!(
            mesma_geracao(arquivos, &url_antiga, cookie_antigo),
            Ok(true)
        );

        etapas.next().unwrap().0.confirmar().unwrap();
        assert!(matches!(
            ler(),
            Err(FalhaTransporte::SessaoTrocadaDuranteALeitura)
        ));

        for (parcial, _) in etapas {
            parcial.confirmar().unwrap();
        }
        let nova = ler().unwrap();
        assert_eq!(nova.url_do_controle(), url_nova);
        assert_eq!(nova.cookie().valor(), Ok(cookie_novo));
        assert_eq!(mesma_geracao(arquivos, &url_nova, cookie_novo), Ok(true));
    }

    #[test]
    fn continuidade_persiste_e_marcador_legado_migra_pelo_vinculo() {
        let ambiente = Ambiente::novo();
        let arquivos = &ambiente.arquivos;
        let url = url_do_controle();
        let conta = Credenciais::interpretar("usuario=u\nsenha=s\norgao=O\n").unwrap();
        let outra = Credenciais::interpretar("usuario=v\nsenha=s\norgao=O\n").unwrap();
        gravar(arquivos, ORIGEM, &url, "PHPSESSID=UM", Some(&conta)).unwrap();
        let marcador_path = caminho_ao_lado(&arquivos.url_controle, ".geracao");
        let primeiro = Ambiente::ler(&marcador_path);
        let continuidade = continuidade_do_marcador(&primeiro).unwrap();

        // Simula marcador criado antes do campo novo: o vínculo antigo é a
        // prova para migrar sem trocar o identificador na renovação.
        let mut legado: serde_json::Value = serde_json::from_str(&primeiro).unwrap();
        legado
            .as_object_mut()
            .unwrap()
            .remove("continuidade_da_conta");
        let legado = format!("{}\n", serde_json::to_string(&legado).unwrap());
        std::fs::write(&marcador_path, &legado).unwrap();
        assert_eq!(
            continuidade_do_marcador(&legado),
            serde_json::from_str::<Marcador>(&legado)
                .unwrap()
                .vinculo_da_conta
        );

        gravar(arquivos, ORIGEM, &url, "PHPSESSID=DOIS", Some(&conta)).unwrap();
        let segundo = Ambiente::ler(&marcador_path);
        assert_eq!(
            continuidade_do_marcador(&segundo),
            Some(continuidade.clone())
        );

        gravar(arquivos, ORIGEM, &url, "PHPSESSID=OUTRO", Some(&outra)).unwrap();
        let terceiro = Ambiente::ler(&marcador_path);
        assert_ne!(continuidade_do_marcador(&terceiro), Some(continuidade));
    }
}
