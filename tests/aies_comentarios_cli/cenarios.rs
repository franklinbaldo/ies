use super::{Modo, executar};

#[test]
fn bdd_257_01_lista_completa_na_cli_real() {
    executar(Modo::Completa);
}

#[test]
fn bdd_257_01_pagina_incompleta_nao_e_lista_total() {
    executar(Modo::Parcial);
}
#[test]
fn bdd_257_01_ausencia_de_foto_nao_e_lista_vazia() {
    executar(Modo::Desconhecida);
}

#[test]
fn bdd_257_02_previa_observa_formulario_sem_post() {
    executar(Modo::Previa);
}

#[test]
fn bdd_257_02_previa_em_processo_sem_comentarios_segue_302_para_cadastro() {
    executar(Modo::PreviaVazia);
}

#[test]
fn bdd_257_02_confirmacao_post_unico_e_releitura_independente() {
    executar(Modo::Confirmar);
}

#[test]
fn bdd_257_02_confirmacao_do_primeiro_comentario_em_lista_vazia() {
    executar(Modo::ConfirmarVazia);
}

#[test]
fn bdd_257_03_releitura_503_apos_post_nao_repete_escrita() {
    executar(Modo::NaoConfirmado);
}

#[test]
fn leitura_de_comentarios_vazios_segue_cadastro_sem_post() {
    executar(Modo::LeituraVazia);
}

#[test]
fn foto_sem_itens_com_total_positivo_nao_e_lista_vazia() {
    executar(Modo::ParcialSemItens);
}
