//! Mutações de respostas no proxy TLS da fixture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FalhaEdicao {
    Nenhuma,
    Recibo,
    EditorAtrasado,
    DestinoTrocado,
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
