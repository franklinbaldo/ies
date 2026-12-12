//! BDD-89-02/03/04: editor SEI 4 projetado a partir de observações, releitura.
//! A escrita externa permanece bloqueada até validação da instalação.
use super::html_para_envio;
use super::referencias::{self, Destino, Opcoes, Referencia};
use crate::Cli;
use crate::acao_do_sei::AcaoDoSei;
use crate::arquivo_copia::ler_regular;
use crate::copia_documento::{self, ErroCopia, PreviaCopia};
use crate::documento::NumeroDocumento;
use crate::documento_versoes::{ErroVersao, VersaoDocumento};
use crate::formulario_web::{
    CodificacaoDaTela, ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, TelaServida, derivar_submissao,
    enviar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::origem_de_treinamento::{self, Escrita};
use crate::processo_concluir_cli::com_sessao;
use crate::processo_obter::{
    ErroDocumentoObter, PedidoDeVersoes, PedidoDoAnexo, PedidoDoDocumento, SessaoDoProcesso,
    obter_documento_com_propriedades,
};
use crate::transporte::decodificar_resposta;
use crate::visao_do_controle::{EnvioDoControle as _, EnvioHttps};
use serde_json::json;
use std::path::Path;

#[path = "nativo.rs"]
mod nativo;
#[path = "orientacao.rs"]
mod orientacao;
#[path = "sintetico_releitura.rs"]
mod sintetico_releitura;

/// Fluxo SEI 4 observado no catálogo (UnB/PEN1/UFRJ), ainda sem replay
/// dos corpos originais de POST. Só usado na instalação sintética sei.test.
const EDITAR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::EditorSalvar,
    formulario: "frmEditor",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnVersao", "hdnIgnorarNovaVersao"],
    campos_ocultos_reescritos: &[],
    campos_usuario: &["txaEditor_1", "confirmar_assinaturas"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::DocumentoEditado,
    },
};

/// O corpo é uma região explícita da resposta de teste, não um parser de SEI.
fn partes_da_foto(html: &str) -> Option<(&str, &str, &str)> {
    let (inicio, resto) = html.split_once("<main id='corpoEditavel'>")?;
    let (corpo, fim) = resto.split_once("</main>")?;
    Some((inicio, corpo, fim))
}

fn corpo_sintetico(html: &str) -> Option<&str> {
    partes_da_foto(html).map(|(_, corpo, _)| corpo)
}

/// Um fato por erro, com a causa; nada foi gravado, salvo em
/// `EdicaoNaoComprovada`.
#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
enum ErroSalvarNoSei {
    EditorNativo(#[from] nativo::ErroEditorNativo),
    Referencias(#[source] anyhow::Error),
    Local(#[source] ErroCopia),
    PastaAtualIlegivel(#[source] std::io::Error),
    OrigemForaDoTreinamento(#[source] origem_de_treinamento::CausaDaOrigem),
    /// Instalação fora do escopo de treinamento desta operação.
    InstalacaoSemEditorObservado,
    LeituraDoDocumento(#[source] ErroDocumentoObter),
    VersaoAlterada,
    BaseAlterada,
    /// A base não é UTF-8; guarda a causa da conversão.
    BaseNaoUtf8(#[source] std::str::Utf8Error),
    /// O número da versão seguinte não é válido; guarda a causa.
    ProximaVersaoInvalida(#[source] ErroVersao),
    /// O número da versão base não é válido; guarda a causa.
    VersaoBaseInvalida(#[source] ErroVersao),
    FotoLocalForaDaForma,
    EditorNaoServido(#[source] crate::transporte::FalhaTransporte),
    EditorForaDaForma,
    Formulario(#[source] crate::formulario_web::ErroSubmissaoFormulario),
    RegiaoNaoEditavelAlterada,
    /// O POST saiu e a releitura não comprovou a edição: não repita
    /// `--confirmar` sem releitura independente.
    EdicaoNaoComprovada,
    /// A releitura comprovou a versão e a seção principal. Confira as outras
    /// seções antes de decidir sobre nova edição.
    SecoesVizinhasNaoComprovadas {
        versao_principal: u32,
    },
    /// Falha de transporte ou decodificação na releitura pós-POST; efeito incerto.
    ReleituraFalhou(#[source] crate::transporte::FalhaTransporte),
    /// Falha na releitura do editor nativo após aceite do POST; efeito incerto.
    ReleituraDoEditorFalhou(#[source] nativo::ErroEditorNativo),
}

fn ler_par(
    pasta: &Path,
    numero: &NumeroDocumento,
    n: VersaoDocumento,
) -> Result<(String, String), ErroSalvarNoSei> {
    copia_documento::pasta_segura(pasta).map_err(ErroSalvarNoSei::Local)?;
    let seguinte = n.seguinte().ok_or(ErroSalvarNoSei::ProximaVersaoInvalida(
        ErroVersao::VersaoDocumentoInvalida,
    ))?;
    let ler = |v, ausente| {
        let bytes = ler_regular(
            &pasta.join(crate::foto_documento::nome(numero.as_str(), v)),
            ausente,
        )
        .map_err(ErroSalvarNoSei::Local)?;
        String::from_utf8(bytes).map_err(|erro| ErroSalvarNoSei::BaseNaoUtf8(erro.utf8_error()))
    };
    Ok((
        ler(n, ErroCopia::BaseVersaoAusente)?,
        ler(seguinte, ErroCopia::VersaoEditadaAusente)?,
    ))
}

enum Resultado {
    Recusado(ErroSalvarNoSei),
    Incerto,
    Previa(Option<Vec<Referencia>>),
    Confirmado(u32, Option<Vec<Referencia>>),
}

impl Resultado {
    fn com_referencias(self, referencias: Option<Vec<Referencia>>) -> Self {
        match self {
            Self::Confirmado(versao, _) => Self::Confirmado(versao, referencias),
            outro => outro,
        }
    }
}

/// A confirmação requer uma releitura independente da nova versão,
/// além da resposta ao único POST. Sem essa prova, o efeito é incerto.
/// A contagem é informação explícita no editor sintético, não heurística
/// sobre a presença de blocos de assinatura no HTML da versão.
fn assinaturas_no_editor(html: &crate::tela_html::HtmlServido) -> Option<u32> {
    let dom = crate::tela_html::arvore(html);
    let mut contagem = None;
    for handle in dom.elementos("output") {
        if handle.atributo("id") == Some("assinaturasAtuais") {
            if contagem.is_some() {
                return None;
            }
            contagem = Some(handle.texto().parse().ok()?);
        }
    }
    contagem
}

fn editor_observado(html: &crate::tela_html::HtmlServido, versao_base: u32) -> bool {
    html.contains(&format!("name='hdnVersao' value='{versao_base}'"))
        && html.contains("name='hdnIgnorarNovaVersao' value='N'")
        && html.contains("name='txaEditor_1'")
        && assinaturas_no_editor(html).is_some()
}

struct ConferenciaPublicacao<'a> {
    origem: &'a str,
    cookie: &'a str,
    id_documento: &'a str,
    url_editor: &'a str,
    numero: &'a NumeroDocumento,
    versao_nova: u32,
    editada: &'a str,
    respondeu: bool,
}

fn verificar_publicacao(envio: &mut EnvioHttps, dados: &ConferenciaPublicacao<'_>) -> Resultado {
    let &ConferenciaPublicacao {
        origem,
        cookie,
        id_documento,
        url_editor,
        numero,
        versao_nova,
        editada,
        respondeu,
    } = dados;
    let url = url_da_releitura(origem, id_documento, versao_nova);
    let html = match envio.get(&url, cookie).and_then(decodificar_resposta) {
        Ok(html) => html,
        Err(falha) => return Resultado::Recusado(ErroSalvarNoSei::ReleituraFalhou(falha)),
    };
    // Um segundo GET do editor confirma o estado das assinaturas após o POST.
    let assinaturas_conferidas = envio
        .get(url_editor, cookie)
        .and_then(decodificar_resposta)
        .ok()
        .and_then(|pagina| {
            sintetico_releitura::assinaturas_da_versao(&pagina, id_documento, versao_nova)
        })
        == Some(0);
    let versao_igual = crate::rodape_do_documento::versao_do_rodape(&html)
        .is_some_and(|v| v.numero() == versao_nova);
    let identidade_igual = crate::documento_web::identidade_do_titulo(&html)
        .is_ok_and(|i| i.numero == numero.as_str());
    if respondeu
        && versao_igual
        && identidade_igual
        && assinaturas_conferidas
        && corpo_sintetico(&html) == Some(editada)
    {
        Resultado::Confirmado(versao_nova, None)
    } else {
        Resultado::Incerto
    }
}

/// A guarda autoriza a base normalizada; URLs de GET não usam a origem bruta.
fn url_do_editor(origem: &str, id_documento: &str) -> String {
    format!(
        "{origem}/controlador.php?acao={acao}&id_documento={id_documento}",
        acao = AcaoDoSei::EditorMontar.como_na_url()
    )
}

fn url_da_releitura(origem: &str, id_documento: &str, versao_nova: u32) -> String {
    format!(
        "{origem}/controlador.php?acao={acao}&id_documento={id_documento}&versao={versao_nova}",
        acao = AcaoDoSei::DocumentoVisualizar.como_na_url()
    )
}

fn carregar_par(
    numero: &NumeroDocumento,
    previa: &PreviaCopia,
) -> Result<(VersaoDocumento, String, String), ErroSalvarNoSei> {
    let n =
        VersaoDocumento::nova(previa.versao_base).map_err(ErroSalvarNoSei::VersaoBaseInvalida)?;
    let pasta = std::env::current_dir().map_err(ErroSalvarNoSei::PastaAtualIlegivel)?;
    let (base, editada) = ler_par(&pasta, numero, n)?;
    Ok((n, base, editada))
}

/// A estrutura da foto local distingue os trechos editáveis da moldura SEI.
fn corpos_da_edicao<'a>(
    base: &'a str,
    editada: &'a str,
) -> Result<(&'a str, &'a str), ErroSalvarNoSei> {
    let (inicio_base, corpo_base, fim_base) =
        partes_da_foto(base).ok_or(ErroSalvarNoSei::FotoLocalForaDaForma)?;
    let (inicio_edicao, corpo_editado, fim_edicao) =
        partes_da_foto(editada).ok_or(ErroSalvarNoSei::FotoLocalForaDaForma)?;
    if !nativo::copia_renderizada::igual_ignorando_eol(inicio_base, inicio_edicao)
        || !nativo::copia_renderizada::igual_ignorando_eol(fim_base, fim_edicao)
    {
        return Err(ErroSalvarNoSei::RegiaoNaoEditavelAlterada);
    }
    if corpo_base == corpo_editado {
        return Err(ErroSalvarNoSei::BaseAlterada);
    }
    Ok((corpo_base, corpo_editado))
}

fn executar(
    cli: &Cli,
    sessao: &SessaoDoProcesso<'_>,
    indice: &crate::indice_local::IndiceLocal,
    numero: &NumeroDocumento,
    previa: &PreviaCopia,
    opcoes: Opcoes,
) -> Resultado {
    // Guardar a origem antes de interpretar o host e antes de qualquer GET/POST.
    // Assim origens malformadas e imitadoras têm a mesma recusa tipada.
    if let Err(causa) = origem_de_treinamento::exigir(Escrita::DocumentoSalvar, sessao.origem) {
        return Resultado::Recusado(ErroSalvarNoSei::OrigemForaDoTreinamento(causa));
    }
    let instalacao = match Instalacao::interpretar(sessao.origem) {
        Some(instalacao) if instalacao.host() == "sei.test" => instalacao,
        Some(instalacao) => {
            return nativo::executar(cli, sessao, indice, numero, previa, &instalacao, opcoes)
                .unwrap_or_else(Resultado::Recusado);
        }
        None => return Resultado::Recusado(ErroSalvarNoSei::InstalacaoSemEditorObservado),
    };
    executar_sintetico(cli, sessao, indice, numero, previa, &instalacao, opcoes)
}

fn executar_sintetico(
    cli: &Cli,
    sessao: &SessaoDoProcesso<'_>,
    indice: &crate::indice_local::IndiceLocal,
    numero: &NumeroDocumento,
    previa: &PreviaCopia,
    instalacao: &Instalacao,
    opcoes: Opcoes,
) -> Resultado {
    let (n, local_base, local_editada) = match carregar_par(numero, previa) {
        Ok(par) => par,
        Err(falha) => return Resultado::Recusado(falha),
    };
    let mut envio = EnvioHttps;
    let pedido = PedidoDoDocumento {
        numero,
        unidade: cli.unidade.as_deref(),
        processo: None,
        anexo: PedidoDoAnexo::default(),
    };
    let lido = match obter_documento_com_propriedades(
        sessao,
        &pedido,
        PedidoDeVersoes {
            versao: Some(n),
            foto: true,
            cache: false,
        },
        indice,
        &mut envio,
        false,
        None,
    ) {
        Ok(lido) => lido,
        Err(erro) => return Resultado::Recusado(ErroSalvarNoSei::LeituraDoDocumento(erro)),
    };
    if lido.versoes.atual.as_ref().map(|v| v.numero()) != Ok(n.numero()) {
        return Resultado::Recusado(ErroSalvarNoSei::VersaoAlterada);
    }
    if lido.versoes.foto.as_ref().map(|foto| foto.html.as_str()) != Some(local_base.as_str()) {
        return Resultado::Recusado(ErroSalvarNoSei::BaseAlterada);
    }
    let (_base, editada) = match corpos_da_edicao(&local_base, &local_editada) {
        Ok(par) => par,
        Err(falha) => return Resultado::Recusado(falha),
    };
    let plano = match referencias::preparar(
        html_para_envio(editada),
        &Destino {
            numero: numero.as_str(),
            nup: &lido.processo.nup,
            id_documento: &lido.id_documento,
        },
        (sessao, instalacao, cli.unidade.as_deref(), indice),
        &mut envio,
        opcoes.vincular,
    ) {
        Ok(plano) => plano,
        Err(erro) => return Resultado::Recusado(ErroSalvarNoSei::Referencias(erro)),
    };
    if !opcoes.confirmar {
        return Resultado::Previa(plano.referencias);
    }
    let editada = plano.html;
    let origem = instalacao.url_base();
    let url = url_do_editor(&origem, &lido.id_documento);
    let cookie: &str = &lido.cookie;
    let editor = match envio.get(&url, cookie).and_then(decodificar_resposta) {
        Ok(editor) => editor,
        Err(falha) => return Resultado::Recusado(ErroSalvarNoSei::EditorNaoServido(falha)),
    };
    if !editor_observado(&editor, n.numero()) {
        return Resultado::Recusado(ErroSalvarNoSei::EditorForaDaForma);
    }
    let envio_unico = derivar_submissao(
        &EDITAR,
        instalacao,
        &TelaServida {
            url: &url,
            html: &editor,
            codificacao: CodificacaoDaTela::Utf8,
        },
        cli.unidade.as_deref(),
        &[("txaEditor_1", &editada), ("confirmar_assinaturas", "1")],
    );
    let envio_unico = match envio_unico {
        Ok(envio_unico) => envio_unico,
        Err(erro) => return Resultado::Recusado(ErroSalvarNoSei::Formulario(erro)),
    };
    if !sintetico_releitura::destino_do_documento(envio_unico.url(), &lido.id_documento)
        || !sintetico_releitura::base_do_post(envio_unico.corpo(), n.numero())
    {
        return Resultado::Recusado(ErroSalvarNoSei::EditorForaDaForma);
    }
    // Daqui em diante até uma falha de conexão pode ter produzido efeito.
    let post = enviar_submissao_via(envio_unico, sessao.cookie, |s, c| envio.post(s, c));
    let respondeu = matches!(
        post,
        Ok(RespostaDoEnvio::Html(ref resposta))
            if resposta.trim() == format!("OK {}", previa.versao_editada)
    );
    verificar_publicacao(
        &mut envio,
        &ConferenciaPublicacao {
            origem: &origem,
            cookie,
            id_documento: &lido.id_documento,
            url_editor: &url,
            numero,
            versao_nova: previa.versao_editada,
            editada: &editada,
            respondeu,
        },
    )
    .com_referencias(plano.referencias)
}

pub(super) fn executar_com_sessao(
    cli: &Cli,
    numero: &NumeroDocumento,
    previa: &PreviaCopia,
    opcoes: Opcoes,
) -> anyhow::Result<()> {
    com_sessao(cli, |sessao, indice| {
        use crate::transporte::cliente_https::pedidos_do_processo;
        let antes = pedidos_do_processo();
        let resultado = executar(cli, sessao, indice, numero, previa, opcoes);
        let requisicoes = pedidos_do_processo().saturating_sub(antes);
        match resultado {
            Resultado::Previa(referencias) => {
                referencias::mostrar_previa(cli.json, previa, referencias, indice, requisicoes);
                Ok(())
            }
            Resultado::Confirmado(versao, referencias) => {
                if cli.json {
                    let mut valor = json!({
                        "documento": numero.as_str(),
                        "confirmado": true,
                        "versao_criada": versao,
                        "releitura_confirmada": true,
                        "quebras_lf_canonicas_no_envio": true,
                        "assinaturas_apos": 0,
                        "requisicoes": requisicoes
                    });
                    if let (Some(objeto), Some(referencias)) = (valor.as_object_mut(), &referencias)
                    {
                        objeto.insert("referencias".into(), json!(referencias));
                    }
                    crate::indice_local::anexar_avisos(&mut valor, indice);
                    println!("{valor}");
                } else {
                    println!(
                        "IES: documento {} salvo na versão {versao}, conferida por releitura.",
                        numero.as_str()
                    );
                    for referencia in referencias.iter().flatten() {
                        referencia.mostrar();
                    }
                    println!("Requisições: {requisicoes}");
                }
                Ok(())
            }
            Resultado::Recusado(falha) => Err(orientacao::erro(falha)),
            Resultado::Incerto => Err(orientacao::erro(ErroSalvarNoSei::EdicaoNaoComprovada)),
        }
    })
}

#[cfg(test)]
mod acervo_editor;

#[cfg(test)]
#[path = "testes_moldura.rs"]
mod testes_moldura;
