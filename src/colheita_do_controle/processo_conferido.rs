use super::{AcaoDoSei, Colheita, contexto_menu, id_decimal, registrar, unidade_dos_links};

impl Colheita<'_> {
    /// Guarda ofertas literais após conferir o NUP, o ID e a unidade ao reler
    /// a tela de trabalho e a árvore na sessão que recebeu as ofertas.
    pub(crate) fn colher_processo_conferido(
        &self,
        nup: &str,
        id: &str,
        trabalho: &str,
        arvore: &str,
    ) {
        let Some(alvo) = &self.alvo else {
            return;
        };
        alvo.indice.registrar_processo(&alvo.instalacao, nup, id);
        let (Ok(unidade), Ok(sistema)) = (
            unidade_dos_links(&alvo.url_do_controle),
            id_decimal(&alvo.url_do_controle, "infra_sistema"),
        ) else {
            return;
        };
        let acao = AcaoDoSei::ProcedimentoTrabalhar;
        if contexto_menu::compativel_com_unidade(trabalho, sistema, &unidade)
            && id_decimal(trabalho, "id_procedimento") == Ok(id)
            && registrar(alvo, &unidade, acao, id, trabalho)
            && contexto_menu::compativel_com_unidade(arvore, sistema, &unidade)
            && id_decimal(arvore, "id_procedimento") == Ok(id)
        {
            registrar(
                alvo,
                &unidade,
                AcaoDoSei::ProcedimentoVisualizar,
                id,
                arvore,
            );
        }
    }
}
