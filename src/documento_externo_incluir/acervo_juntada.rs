//! Replay causal de uma juntada externa observada na UnB.
use super::cadastro::observar_cadastro;
use super::confirmacao::{FotoProcesso, confirmar_sequencia};
use super::{fluxo_confirmar::conferir_upload, recibo::interpretar_resposta};
use crate::arvore_processo::{ler_arvore, nup_declarado_na_arvore};
use crate::cassette::acervo::gravacao::{self, Resposta};
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::formulario_web::{Redirecionamento302, RespostaDoEnvio, TelaServida};
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo_concluir::escrita::siglas_abertas;
use crate::tela_html::HtmlServido;
use std::path::{Path, PathBuf};

fn html(resposta: &Resposta<'_>) -> HtmlServido {
    HtmlServido::do_corpo(
        &gravacao::corpo(resposta.interacao),
        &gravacao::mime(resposta.interacao),
    )
    .expect("HTML da gravação")
}

#[test]
#[ignore = "ZIP original da UnB em IES_ACERVO_CACHE"]
fn replay_processo_juntar_unb_aceita_recibo_e_rele_documento() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/unb/documento-mover-cancelar-unb--0c37c22872c9.md");
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
    let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    let instalacao = gravacao::instalacao(&captura.json).unwrap();
    let respostas = gravacao::respostas(&captura.json);
    let upload = respostas
        .iter()
        .find(|r| (r.operacao, r.metodo, r.status) == ("documento_upload_anexo", "POST", 200))
        .expect("recibo do upload");
    let recibo_capturado = html(upload);
    let recibo = recibo_capturado.trim();
    let partes: Vec<_> = recibo.split('#').collect();
    let [_, nome, _, tamanho, _, ""] = partes.as_slice() else {
        panic!("forma do recibo não reconhecida");
    };
    let tamanho = tamanho.parse().expect("tamanho do recibo");
    let gravacao_do_post =
        |r: &Resposta<'_>| r.operacao == "documento_receber" && r.metodo == "POST";
    let envio = respostas
        .iter()
        .find(|r| r.passo > upload.passo && r.status == 302 && gravacao_do_post(r))
        .expect("cadastro depois do upload");
    let processo = gravacao::id_procedimento(envio.interacao).expect("processo do cadastro");
    let mesmo_processo = |r: &Resposta<'_>| {
        gravacao::id_procedimento(r.interacao).as_deref() == Some(processo.as_str())
    };
    let formulario = respostas
        .iter()
        .rev()
        .find(|r| {
            r.passo < upload.passo && r.status == 200 && gravacao_do_post(r) && mesmo_processo(r)
        })
        .expect("formulário recarregado da série");
    let formulario_servido = html(formulario);
    let cadastro =
        observar_cadastro(&formulario_servido, "Anexo", tamanho).expect("oferta do anexo PDF");
    let url_upload = conferir_upload(&instalacao, cadastro.plano.url_upload(), &processo).unwrap();
    assert!(upload.interacao["response"]["url"].as_str() == Some(url_upload.as_str()));
    let tela = TelaServida {
        url: formulario.interacao["response"]["url"].as_str().unwrap(),
        html: &formulario_servido,
        codificacao: codificacao_da_tela(&gravacao::mime(formulario.interacao)).unwrap(),
    };

    let leitura = |r: &&Resposta<'_>| {
        (r.operacao, r.metodo, r.status) == ("procedimento_visualizar", "GET", 200)
            && mesmo_processo(r)
    };
    let antes = respostas
        .iter()
        .filter(leitura)
        .rev()
        .find(|r| r.passo < upload.passo)
        .map(html)
        .expect("árvore antes da juntada");
    let depois = respostas
        .iter()
        .filter(leitura)
        .find(|r| r.passo > envio.passo)
        .map(html)
        .expect("releitura independente com o novo documento");
    let nup = nup_declarado_na_arvore(&antes).expect("NUP do processo");
    let antes = ler_arvore(&antes, &nup, &processo).expect("árvore inicial");
    let depois = ler_arvore(&depois, &nup, &processo).expect("árvore final");
    assert!(antes.documentos_incluidos() && depois.documentos_incluidos());
    let siglas = siglas_abertas(&antes.aberto_em).expect("unidade da árvore inicial");
    let [unidade] = siglas.as_slice() else {
        panic!("o roteiro precisa identificar uma unidade única");
    };
    let gravado = confirmar_sequencia(
        &mut (),
        &instalacao,
        &tela,
        unidade,
        &cadastro,
        &FotoProcesso::da_arvore(&antes),
        "Anexo",
        None,
        |_| interpretar_resposta(200, recibo, nome, tamanho),
        |_, post| {
            let destino_original = envio.interacao["response"]["url"].as_str().unwrap();
            assert!(
                post.url() == destino_original,
                "formulário deriva o mesmo destino"
            );
            let corpo = std::str::from_utf8(post.corpo()).unwrap();
            assert!(corpo.split('&').any(|campo| campo == "rdoNivelAcesso=0"));
            assert!(corpo.split('&').any(|campo| campo == "rdoFormato=N"));
            Ok(RespostaDoEnvio::Redirecionamento(
                Redirecionamento302::sintetico(
                    gravacao::localizacao(envio.interacao),
                    destino_original,
                ),
            ))
        },
        |_| Ok(FotoProcesso::da_arvore(&depois)),
    )
    .expect("o recibo, o aceite e a árvore fecham a mesma juntada");
    assert!(
        depois
            .documentos
            .iter()
            .any(|doc| doc.numero_sei.as_deref() == Some(gravado.as_str()))
    );
}
