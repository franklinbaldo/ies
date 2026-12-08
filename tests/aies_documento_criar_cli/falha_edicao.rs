//! Mutações de respostas no proxy TLS da fixture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FalhaEdicao {
    Nenhuma,
    Recibo,
    EditorAtrasado,
    DestinoTrocado,
    BaseTrocada,
    BaseConcorrente,
}

// Alterar somente o corpo HTTP, mantendo seu tamanho e o estado do backend.
pub(super) fn trocar_corpo(resposta: &mut [u8], antes: &[u8], depois: &[u8]) {
    assert_eq!(antes.len(), depois.len());
    let inicio = resposta.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
    let posicoes: Vec<_> = resposta[inicio..]
        .windows(antes.len())
        .enumerate()
        .filter_map(|(i, w)| (w == antes).then_some(inicio + i))
        .collect();
    let [posicao] = posicoes.as_slice() else {
        panic!("marcador sintético ausente ou repetido");
    };
    resposta[*posicao..*posicao + antes.len()].copy_from_slice(depois);
}

// Somente o HTML diverge; SQLite continua na versão 2.
pub(super) fn trocar_base(resposta: &mut [u8]) {
    trocar_corpo(
        resposta,
        b"name='hdnVersao' value='2'",
        b"name='hdnVersao' value='3'",
    );
    injetar_marcador_antigo(resposta);
}

pub(super) fn injetar_marcador_antigo(resposta: &mut [u8]) {
    trocar_corpo(
        resposta,
        b"Confirmar perda de assinaturas (anti-IES)",
        b"<!-- name='hdnVersao' value='2' -->      ",
    );
}

/// Remove da resposta sintética a prova de autoria da gravação.
pub(super) fn resposta_sem_prova_de_autoria(resposta: &[u8]) -> Vec<u8> {
    let fim = resposta
        .windows(4)
        .position(|parte| parte == b"\r\n\r\n")
        .unwrap();
    let texto = std::str::from_utf8(&resposta[..fim]).unwrap();
    assert!(texto.starts_with("HTTP/1.1 302"));
    let linhas = texto
        .lines()
        .map(|linha| {
            if linha.starts_with("Location: ") {
                "Location: controlador.php?acao=procedimento_trabalhar&id_protocolo=10"
            } else {
                linha
            }
        })
        .collect::<Vec<_>>()
        .join("\r\n");
    let mut alterado = format!("{linhas}\r\n\r\n").into_bytes();
    alterado.extend_from_slice(&resposta[fim + 4..]);
    alterado
}

pub(super) const CORPO_CONCORRENTE: &str = "<p>Conteúdo de outro operador</p>";

/// Executado no simulador imediatamente antes de atender o GET do editor.
/// Usa a API transacional do anti-IES, não uma alteração isolada do HTML.
pub(super) fn publicar_concorrente(
    banco: &rusqlite::Connection,
    instalacao: &iesei::instalacao::Instalacao,
) {
    use iesei::editor_documento::{Edicao, publicar};
    let resultado = publicar(
        banco,
        instalacao,
        super::CENARIO,
        "2",
        Edicao {
            versao_base: std::num::NonZeroU32::new(2).unwrap(),
            html_base: "<p>Conteúdo A</p>",
            html_editado: CORPO_CONCORRENTE,
            confirmar_assinaturas: true,
        },
    )
    .unwrap();
    assert_eq!(resultado.versao_nova.get(), 3);
}
