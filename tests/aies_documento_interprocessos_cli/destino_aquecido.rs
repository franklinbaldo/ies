use super::*;
use crate::NUP_B;

#[test]
fn destino_previamente_aberto_reutiliza_arvore_fresca_apos_mover() {
    let destino = PastaDeSaida::nova("mover-baixar-destino-aquecido");
    let mover = [
        "--json",
        "documento",
        "--processo",
        NUP_A,
        "mover",
        DOC_PDF,
        "--para",
        NUP_B,
        "--motivo",
        "Conferência do vínculo",
        "--confirmar",
    ];
    let baixar = [
        "--json",
        "documento",
        DOC_PDF,
        "--processo",
        NUP_B,
        "--saida",
        destino.0.to_str().expect("caminho UTF-8"),
        "--sem-cache",
    ];
    let (movido, baixado, mover_http, baixar_http, aquecimento) =
        apoio::mover_e_baixar_destino_aquecido(&mover, &baixar);
    assert!(movido.status.success(), "{mover_http:?}");
    assert!(baixado.status.success(), "{baixar_http:?}");
    assert_eq!(
        aquecimento.len(),
        4,
        "abertura prévia de B: {aquecimento:?}"
    );
    let movimento = json(&movido);
    let download = json(&baixado);
    assert_eq!(movimento["confirmado"], true);
    assert_eq!(movimento["id_destino"], "8");
    let documento = &download["documentos"][0];
    assert_eq!(documento["numero"], DOC_PDF);
    assert_eq!(documento["id_documento"], ID_PDF);
    assert_eq!(documento["processo"]["nup"], NUP_B);
    assert!(documento["unidade"].is_null() || documento["unidade"] == "TESTE");
    assert_eq!(documento["arquivo"]["gravado"], true);
    assert_eq!(documento["anexo"]["tamanho"], BYTES_PDF.len());
    let hash = hex::encode(Sha256::digest(BYTES_PDF));
    assert_eq!(documento["anexo"]["sha256"], hash);
    assert_eq!(documento["arquivo"]["sha256"], hash);
    let gravado = std::fs::read(destino.0.join(format!("{DOC_PDF}.pdf"))).unwrap();
    assert_eq!(gravado, BYTES_PDF);
    assert_eq!(hex::encode(Sha256::digest(&gravado)), hash);
    assert_eq!(
        mover_http
            .iter()
            .filter(|acao| acao.as_str() == "POST documento_mover")
            .count(),
        1,
        "POST único: {mover_http:?}"
    );
    let depois_do_post = mover_http
        .iter()
        .position(|acao| acao == "POST documento_mover")
        .map(|indice| &mover_http[indice + 1..])
        .expect("POST mutador único");
    assert!(
        !depois_do_post.contains(&"GET procedimento_trabalhar".to_owned()),
        "destino aquecido permite árvore direta: {mover_http:?}"
    );
    assert_eq!(
        depois_do_post,
        ["GET procedimento_visualizar", "GET procedimento_visualizar"],
        "releitura fresca de origem e destino: {mover_http:?}"
    );
    assert_eq!(
        mover_http,
        [
            "POST protocolo_pesquisa_rapida",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET documento_mover",
            "POST sem_acao",
            "POST documento_mover",
            "GET procedimento_visualizar",
            "GET procedimento_visualizar",
        ],
        "trilha mover com destino aquecido"
    );
    assert_eq!(
        baixar_http,
        [
            "GET procedimento_visualizar",
            "GET documento_download_anexo"
        ]
    );
    assert_eq!(baixar_http.len(), 2);
}
