//! Leitura Web de documentos e anexos. Contrato: contracts/cli/documento-obter-web.md.
//! Refs #60; sem publicar URLs, HTML ou cookies.
use crate::acao_do_sei::AcaoDoSei;
use crate::anexo_documento::LimiteDoAnexo;
use crate::documento::NumeroDocumento;
use crate::documento_versao_cli;
use crate::foto_documento::{self, FotoGravada};
use crate::indice_local::{self, IndiceLocal};
use crate::processo::NumeroProcesso;
use crate::processo_obter::{
    ArvoreDoLote, DocumentoObtido, ErroDocumentoObter, PedidoDeVersoes, PedidoDoAnexo,
    PedidoDoDocumento, SessaoDoProcesso, obter_documento_com_propriedades,
    obter_documento_na_arvore_do_lote,
};
use crate::propriedades_documento::PropriedadesDocumento;
use crate::relogin_cli::{self, FalhaDaLeitura, NotaDoRelogin};
use crate::visao_do_controle::EnvioHttps;
use crate::{Cli, Documento, Domain, configuracao, transporte};
use serde_json::{Value, json};
use std::path::Path;

#[path = "documento_obter_cli/anexo.rs"]
mod anexo;
#[path = "documento_obter_cli/lote.rs"]
mod lote;

/// Metadados de um documento lido, sem o texto. Campo sem valor
/// (`pasta`, `unidade`, `tipo` do externo) não tem chave.
pub(crate) fn json_do_documento(d: &DocumentoObtido) -> serde_json::Map<String, Value> {
    let mut mapa = serde_json::Map::new();
    mapa.insert("numero".to_owned(), json!(d.numero));
    mapa.insert("id_documento".to_owned(), json!(d.id_documento));
    mapa.insert("rotulo".to_owned(), json!(d.rotulo));
    mapa.insert("tipo".to_owned(), json!(d.tipo));
    mapa.insert("icone".to_owned(), json!(d.natureza.icone));
    mapa.insert(
        "cancelado".to_owned(),
        json!(d.natureza.cancelamento.cancelado()),
    );
    if let Some(pasta) = &d.pasta {
        mapa.insert("pasta".to_owned(), json!(pasta));
    }
    mapa.insert(
        "processo".to_owned(),
        json!({"nup": d.processo.nup, "id": d.processo.id, "tipo": d.processo.tipo}),
    );
    if let Some(unidade) = &d.unidade {
        mapa.insert("unidade".to_owned(), json!(unidade));
    }
    mapa.insert(
        "resolvido_por".to_owned(),
        json!(d.resolvido_por.como_texto()),
    );
    mapa.insert("requisicoes".to_owned(), json!(d.requisicoes));
    mapa.insert("fonte".to_owned(), json!(AcaoDoSei::DocumentoVisualizar));
    match &d.propriedades {
        PropriedadesDocumento::NaoPedidas => {}
        PropriedadesDocumento::Lidas(p) => {
            mapa.insert("propriedades".to_owned(), json!(p));
        }
    }
    if let Some(a) = &d.anexo {
        // Externo: o título do HTML recebido é do órgão de origem (fatia 3).
        mapa.remove("tipo");
        mapa.insert("fonte".to_owned(), json!(AcaoDoSei::DocumentoDownloadAnexo));
        mapa.insert("anexo".to_owned(), anexo::json_do_anexo(a));
    }
    mapa
}

/// Primeira linha humana de um documento.
pub(crate) fn cabecalho(d: &DocumentoObtido) -> String {
    let tipo = d.anexo.as_ref().map_or(d.tipo.as_str(), |_| "externo");
    let unidade = d
        .unidade
        .as_deref()
        .map_or_else(String::new, |u| format!(", unidade {u}"));
    format!(
        "IES: documento {} ({}; {tipo}) do processo {}{unidade}; {} requisições.",
        d.numero, d.rotulo, d.processo.nup, d.requisicoes
    )
}

/// `Some` só para a leitura Web: sem `--html-privado`, subcomando nem
/// opção de propriedades lida pelo link da barra. Número inválido e
/// `--versao 0` ficam para a validação comum.
pub(crate) fn tentar_obter(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Documento(
        comando @ Documento {
            acao: None,
            html_privado: None,
            ..
        },
    ) = &cli.command
    else {
        return None;
    };
    if comando.numeros.is_empty() {
        return None;
    }
    let numeros = &comando.numeros;
    for (i, numero) in numeros.iter().enumerate() {
        if numeros
            .iter()
            .take(i)
            .any(|n| n.as_str() == numero.as_str())
        {
            crate::uso_invalido::recusar(crate::uso_invalido::UsoInvalido::NumeroSeiRepetido);
        }
    }
    let saida = comando.saida.as_deref().map(Path::new);
    let mut versoes = match documento_versao_cli::pedido(comando.versao, saida.is_some()) {
        Ok(versoes) => versoes,
        Err(erro) => return Some(Err(erro.into())),
    };
    versoes.cache = crate::cache_documento::habilitado_ambiente(comando.sem_cache);
    Some(obter(
        cli,
        numeros,
        comando.processo.as_ref(),
        saida,
        versoes,
        comando.ocultar_inacessiveis,
        comando.com_propriedades,
    ))
}

/// `IES_LIMITE_ANEXO_BYTES` não é um inteiro de 1 a 2147483648.
#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
struct LimiteDoAnexoInvalido;

fn obter(
    cli: &Cli,
    numeros: &[NumeroDocumento],
    processo: Option<&NumeroProcesso>,
    saida: Option<&Path>,
    versoes: PedidoDeVersoes,
    ocultar_inacessiveis: bool,
    com_propriedades: bool,
) -> anyhow::Result<()> {
    let limite = LimiteDoAnexo::do_ambiente().ok_or(LimiteDoAnexoInvalido)?;
    if let Some(diretorio) = saida {
        foto_documento::conferir_antes_da_rede(diretorio, numeros, versoes.versao)?;
    }
    let arquivos = configuracao::arquivos_de_acesso()?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    // Cada tentativa relê a sessão e recomeça do primeiro DOC.
    let ler_com_controle = |controle_login: Option<&crate::sessao_login::ControleDoRelogin>| {
        let referencias = transporte::sessao::ReferenciasDaSessao::ler(
            &arquivos.url_controle,
            &arquivos.origem,
            &arquivos.cookie,
        )
        .map_err(FalhaDoDocumento::Sessao)?;
        let sessao = SessaoDoProcesso {
            url_do_controle: referencias.url_do_controle(),
            origem: referencias.origem(),
            cookie: referencias.cookie(),
        };
        let host = crate::instalacao::Instalacao::interpretar(referencias.origem())
            .ok_or(FalhaDoDocumento::Sessao(
                transporte::FalhaTransporte::OrigemNaoAutorizada,
            ))?
            .host()
            .to_owned();
        let mut controle_do_relogin =
            relogin_cli::tela_do_proprio_relogin(&referencias, controle_login);
        let mut arvore_compartilhada: Option<ArvoreDoLote> = None;
        let lidos = lote::ler_lote(numeros, ocultar_inacessiveis, |numero| {
            let pedido = PedidoDoDocumento {
                numero,
                unidade: cli.unidade.as_deref(),
                processo,
                anexo: PedidoDoAnexo {
                    limite,
                    saida,
                    cache_host: versoes.cache.then_some(host.as_str()),
                },
            };
            let reaproveitado = match arvore_compartilhada.as_ref() {
                Some(arvore) => obter_documento_na_arvore_do_lote(
                    &sessao,
                    &pedido,
                    versoes,
                    &indice,
                    &mut EnvioHttps,
                    com_propriedades,
                    arvore,
                )?,
                None => None,
            };
            let mut resultado = if let Some(documento) = reaproveitado {
                Ok(documento)
            } else {
                obter_documento_com_propriedades(
                    &sessao,
                    &pedido,
                    versoes,
                    &indice,
                    &mut EnvioHttps,
                    com_propriedades,
                    controle_do_relogin.take(),
                )
            };
            if let Ok(documento) = &mut resultado {
                arvore_compartilhada = documento.arvore_do_lote.take();
            }
            resultado
        })?;
        Ok::<_, FalhaDoDocumento>((lidos, host))
    };
    let lido = relogin_cli::ler_reusando_controle(
        &arquivos,
        &indice,
        cli.unidade.as_deref(),
        FalhaDoDocumento::sessao_encerrada,
        || ler_com_controle(None),
        |relogado| match relogado {
            crate::sessao_login::Relogado::LoginRealizado { controle, .. } => {
                Some(ler_com_controle(Some(&controle)))
            }
            crate::sessao_login::Relogado::GeracaoJaTrocada => None,
        },
    );
    match lido {
        Ok(((lidos, host), nota)) => {
            let rodape = (nota.as_ref(), &indice);
            publicar(cli.json, lidos, saida, rodape, &host, versoes.cache)
        }
        Err(falha) => Err(falha_da_leitura(falha)),
    }
}

/// A falha de uma leitura com relogin único, para subir pelo `?`: a do
/// relogin, ou a da leitura com a nota de que ela recomeçou.
pub(crate) fn falha_da_leitura<E>(falha: FalhaDaLeitura<E>) -> anyhow::Error
where
    E: std::error::Error + Send + Sync + 'static,
{
    match falha {
        FalhaDaLeitura::Relogin(erro) => erro.into(),
        FalhaDaLeitura::Leitura { erro, nota } => {
            let erro = anyhow::Error::from(erro);
            match nota {
                Some(nota) => erro.context(LeituraRefeita(nota)),
                None => erro,
            }
        }
    }
}

/// A sessão tinha vencido e a leitura recomeçou (com ou sem relogin
/// próprio): a nota traz os pedidos de cada tentativa.
#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(crate) struct LeituraRefeita(pub(crate) NotaDoRelogin);

/// A falha de uma tentativa: os arquivos da sessão ou um documento. Os
/// documentos já lidos (`lidos`) não são publicados.
#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
enum FalhaDoDocumento {
    Sessao(#[source] transporte::FalhaTransporte),
    Documento {
        numero: String,
        lidos: usize,
        #[source]
        erro: ErroDocumentoObter,
    },
}

impl FalhaDoDocumento {
    /// A sessão do SEI acabou (decide o relogin único): por `match` no tipo, sem
    /// percorrer a cadeia `source()`.
    pub(crate) fn sessao_encerrada(&self) -> bool {
        match self {
            Self::Sessao(erro) => erro.sessao_encerrada(),
            Self::Documento { erro, .. } => erro.sessao_encerrada(),
        }
    }
}

/// O arquivo de cada documento em `DIR`: nome, bytes, SHA-256 e se foi
/// gravado agora (`false`: já existia igual).
#[derive(Debug, PartialEq, Eq)]
struct ArquivoDaSaida {
    nome: String,
    bytes: u64,
    sha256: String,
    gravado: bool,
}

impl TryFrom<FotoGravada> for ArquivoDaSaida {
    type Error = std::num::TryFromIntError;

    fn try_from(f: FotoGravada) -> Result<Self, Self::Error> {
        Ok(Self {
            nome: f.nome,
            bytes: u64::try_from(f.bytes)?,
            sha256: f.sha256,
            gravado: f.gravado,
        })
    }
}

/// Confere as fotos do lote inteiro, liga o parcial `DOC.ext` dos externos
/// e grava as fotos `DOC.vN.html` na ordem.
fn gravar(
    obtidos: &mut [DocumentoObtido],
    diretorio: &Path,
    caches: &[Option<crate::cache_documento::Registro>],
) -> anyhow::Result<Vec<Option<ArquivoDaSaida>>> {
    let fotos = if caches.iter().any(Option::is_some) {
        documento_versao_cli::gravar_fotos_com_cache(diretorio, obtidos, caches)
    } else {
        documento_versao_cli::gravar_fotos(diretorio, obtidos)
    }?;
    let mut gravados = Vec::new();
    for (i, (d, foto)) in obtidos.iter_mut().zip(fotos).enumerate() {
        if let Some(foto) = foto {
            gravados.push(Some(ArquivoDaSaida::try_from(foto)?));
            continue;
        }
        let Some(a) = &mut d.anexo else {
            gravados.push(None);
            continue;
        };
        let Some(arquivo) = a.tirar_arquivo() else {
            if let Some(Some(cache)) = caches.get(i) {
                let extensao = cache
                    .caminho
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("pdf");
                let nome = format!("{}.{}", d.numero, extensao);
                let destino = diretorio.join(&nome);
                let novo =
                    crate::cache_documento::copiar_para_saida(&cache.caminho, &destino, &a.sha256)?;
                gravados.push(Some(ArquivoDaSaida {
                    nome,
                    bytes: a.tamanho,
                    sha256: a.sha256.clone(),
                    gravado: novo,
                }));
            } else {
                gravados.push(None);
            }
            continue;
        };
        let nome = arquivo.nome().to_owned();
        arquivo.concluir()?;
        gravados.push(Some(ArquivoDaSaida {
            nome,
            bytes: a.tamanho,
            sha256: a.sha256.clone(),
            gravado: true,
        }));
    }
    Ok(gravados)
}

/// Grava o HTML uma vez ou referencia o anexo já publicado em fluxo.
fn registrar_cache(
    host: &str,
    cache_ativo: bool,
    d: &DocumentoObtido,
) -> Result<Option<crate::cache_documento::Registro>, crate::cache_documento::FalhaCache> {
    use crate::cache_documento::{self, FalhaCache, Registro};
    if !cache_ativo {
        return Ok(None);
    }
    if let Some(html) = &d.versoes.cache_html {
        let versao = d
            .versoes
            .lida
            .or_else(|| d.versoes.foto.as_ref().map(|f| f.versao))
            .map(crate::documento_versoes::VersaoDocumento::numero);
        return cache_documento::gravar(host, &d.numero, versao, "html", html.as_bytes()).map(Some);
    }
    let Some(anexo) = &d.anexo else {
        return Ok(None);
    };
    let extensao = match anexo.mime.as_str() {
        "application/pdf" => "pdf",
        "text/plain" => "txt",
        "text/html" => "html",
        _ => return Err(FalhaCache::Gravacao),
    };
    let raiz = cache_documento::raiz()?;
    Ok(Some(Registro {
        caminho: cache_documento::caminho_em(&raiz, host, &d.numero, None, &anexo.sha256, extensao),
        versao: None,
        sha256: anexo.sha256.clone(),
    }))
}

fn apresentar_metadados(d: &DocumentoObtido) {
    println!("{}", cabecalho(d));
    if let Some(linha) = crate::propriedades_documento::linha_humana(&d.propriedades) {
        println!("{linha}");
    }
    if let Some(linha) = documento_versao_cli::linha_humana(d) {
        println!("{linha}");
    }
}

/// `rodape`: a nota do relogin e o índice, cujos avisos vão na saída.
fn publicar(
    json_mode: bool,
    lidos: lote::LoteLido,
    destino: Option<&Path>,
    (nota, indice): (Option<&NotaDoRelogin>, &IndiceLocal),
    host: &str,
    cache_ativo: bool,
) -> anyhow::Result<()> {
    let lote::LoteLido {
        documentos: mut obtidos,
        omitidos,
        requisicoes_omitidas,
    } = lidos;
    let mut caches = Vec::new();
    for d in &obtidos {
        caches.push(registrar_cache(host, cache_ativo, d)?);
    }
    let gravados = if let Some(destino) = destino {
        gravar(&mut obtidos, destino, &caches)?
    } else {
        Vec::new()
    };
    let antes = nota.map_or(0, |n| u32::try_from(n.antes).unwrap_or(u32::MAX));
    let total: u32 = obtidos
        .iter()
        .map(|d| u32::from(d.requisicoes))
        .sum::<u32>()
        .saturating_add(requisicoes_omitidas)
        .saturating_add(antes);
    let gravado = |i: usize| gravados.get(i).and_then(Option::as_ref);
    if json_mode {
        let documentos: Vec<Value> = obtidos
            .iter()
            .enumerate()
            .map(|(i, d)| {
                let mut objeto = json_do_documento(d);
                documento_versao_cli::inserir_campos(&mut objeto, d);
                if let Some(c) = caches.get(i).and_then(Option::as_ref) {
                    let mut cache = json!({"caminho": c.caminho, "sha256": c.sha256});
                    if let (Some(versao), Some(campos)) = (c.versao, cache.as_object_mut()) {
                        campos.insert("versao".to_owned(), json!(versao));
                    }
                    objeto.insert("cache".to_owned(), cache);
                }
                if let Some(crc) = &d.versoes.crc_rodape {
                    objeto.insert("crc_rodape".to_owned(), json!(crc));
                }
                if let Some(g) = gravado(i) {
                    let arquivo = documento_versao_cli::json_do_arquivo(
                        &g.nome, g.bytes, &g.sha256, g.gravado,
                    );
                    objeto.insert("arquivo".to_owned(), arquivo);
                } else {
                    let texto = match &d.anexo {
                        Some(a) => a.texto().map(|t| json!(t)),
                        None => Some(json!(d.texto)),
                    };
                    if let Some(texto) = texto {
                        objeto.insert("texto".to_owned(), texto);
                    }
                }
                Value::Object(objeto)
            })
            .collect();
        let mut valor = json!({"documentos": documentos, "requisicoes": total});
        if omitidos > 0
            && let Some(campos) = valor.as_object_mut()
        {
            campos.insert("documentos_omitidos".to_owned(), json!(omitidos));
        }
        relogin_cli::anotar(&mut valor, nota);
        indice_local::anexar_avisos(&mut valor, indice);
        println!("{}", serde_json::to_string_pretty(&valor)?);
    } else {
        relogin_cli::avisar(json_mode, nota);
        indice_local::avisar_no_texto(indice);
        if omitidos > 0 {
            println!(
                "IES: {omitidos} documento(s) sem conteúdo publicado omitido(s); total de {total} requisições."
            );
        }
        for (i, d) in obtidos.iter().enumerate() {
            apresentar_metadados(d);
            let g = gravado(i);
            if let Some(a) = &d.anexo {
                println!("{}", anexo::linha_do_anexo(a, g.is_some()));
            }
            match (g, &d.anexo) {
                (Some(g), _) => {
                    let linha = documento_versao_cli::linha_do_arquivo(&g.nome, g.bytes, g.gravado);
                    println!("{linha}");
                }
                (None, Some(a)) => {
                    if let Some(texto) = a.texto() {
                        println!("{texto}");
                    }
                }
                (None, None) => println!("{}", d.texto),
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::documento_versao_cli::testes::{com_foto, diretorio};

    const HTML: &str =
        "<html><head><title>SEI/X - 0011519 - Despacho</title></head><body><p>a</p></body></html>";

    #[test]
    fn saida_grava_so_doc_vn_html_e_repetir_e_no_op() {
        let pasta = diretorio();
        let mut obtidos = vec![com_foto("0011519", 1, HTML)];
        let gravados = gravar(&mut obtidos, &pasta, &[]).unwrap();
        let g = gravados[0].as_ref().unwrap();
        assert_eq!((g.nome.as_str(), g.gravado), ("0011519.v1.html", true));
        let de_novo = gravar(&mut obtidos, &pasta, &[]).unwrap();
        assert!(!de_novo[0].as_ref().unwrap().gravado);
        let mut nomes: Vec<String> = std::fs::read_dir(&pasta)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        nomes.sort();
        assert_eq!(nomes, ["0011519.v1.html"]);
        std::fs::remove_dir_all(pasta).unwrap();
    }
}
