use super::*;
use iesei::criacao_processo::AssuntoDoProcesso;

#[test]
fn propriedades_projetam_lista_vazia_e_identidades_lexicais_em_ordem() {
    let mut criado = Criado {
        id_procedimento: "91".to_owned(),
        nup: "00000.000001/2026-01".to_owned(),
        id_tipo: "12".to_owned(),
        tipo: "Ensaio".to_owned(),
        especificacao: "Cadastro".to_owned(),
        assuntos: Vec::new(),
        interessados: Vec::new(),
        observacoes: String::new(),
        nivel: 0,
        hipotese_id: None,
        hipotese_nome: None,
    };
    let vazio = propriedades_html(&criado, &[]);
    assert!(
        vazio
            .corpo
            .contains("<select id='selAssuntos' name='selAssuntos' multiple></select>")
    );

    criado.assuntos = [
        ("022", "000.02 - A & B <C>"),
        ("0022", "000.02 - A & B <C>"),
        ("022", "000.02 - A & B <C>"),
    ]
    .map(|(id, rotulo)| AssuntoDoProcesso {
        id: id.to_owned(),
        rotulo: rotulo.to_owned(),
    })
    .to_vec();
    let resposta = propriedades_html(&criado, &[]);
    let esperado = concat!(
        "<select id='selAssuntos' name='selAssuntos' multiple>",
        "<option value='022'>000.02 - A &amp; B &lt;C&gt;</option>",
        "<option value='0022'>000.02 - A &amp; B &lt;C&gt;</option>",
        "<option value='022'>000.02 - A &amp; B &lt;C&gt;</option>",
        "</select>"
    );
    assert!(resposta.corpo.contains(esperado));
    assert!(
        resposta
            .corpo
            .contains("<input type='hidden' id='hdnAssuntos' name='hdnAssuntos' value=''>")
    );
}
