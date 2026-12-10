use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::ConsultaDoControlador;

pub(crate) fn alvo(processo: &str, documento: &str) -> String {
    format!("documento:{processo}:{documento}")
}

pub(crate) fn url_neutra(url: &str, processo: &str) -> bool {
    let Ok(consulta) =
        ConsultaDoControlador::da_url(url.split_once('?').map(|(_, consulta)| consulta))
    else {
        return false;
    };
    let mut processos = consulta.valores("id_procedimento");
    let mut documentos = consulta.valores("id_documento");
    let sem_vinculo_documental = matches!(
        (documentos.next(), documentos.next()),
        (None, None) | (Some(""), None)
    );
    consulta.sem_chaves_repetidas()
        && consulta.acao() == Ok(AcaoDoSei::ProcedimentoVisualizar.como_na_url())
        && processos.next() == Some(processo)
        && processos.next().is_none()
        && sem_vinculo_documental
        && consulta.valores("id_protocolo").next().is_none()
}

pub(crate) fn url_valida(
    url: &str,
    processo: &str,
    documento: &str,
    sistema: &str,
    unidade: &str,
) -> bool {
    let Ok(consulta) =
        ConsultaDoControlador::da_url(url.split_once('?').map(|(_, consulta)| consulta))
    else {
        return false;
    };
    consulta.sem_chaves_repetidas()
        && consulta.acao() == Ok(AcaoDoSei::ProcedimentoVisualizar.como_na_url())
        && consulta.valores("id_procedimento").collect::<Vec<_>>() == [processo]
        && consulta.valores("id_documento").collect::<Vec<_>>() == [documento]
        && consulta.valores("id_protocolo").next().is_none()
        && consulta.unico("infra_sistema") == Ok(sistema)
        && consulta.unico("infra_unidade_atual") == Ok(unidade)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arvore_documental_exige_processo_documento_sessao_e_unidade_unicos() {
        let base = "https://sei.test/sei/controlador.php?acao=procedimento_visualizar&id_procedimento=10&id_documento=21&infra_sistema=1&infra_unidade_atual=2&infra_hash=ASSINADO";
        assert!(url_valida(base, "10", "21", "1", "2"));
        for url in [
            format!("{base}&id_documento=21"),
            format!("{base}&id_procedimento=10"),
            format!("{base}&id_protocolo=10"),
            base.replace("id_documento=21", "id_documento=22"),
            base.replace("id_procedimento=10", "id_procedimento=11"),
            base.replace("infra_sistema=1", "infra_sistema=3"),
            base.replace("infra_unidade_atual=2", "infra_unidade_atual=4"),
        ] {
            assert!(!url_valida(&url, "10", "21", "1", "2"));
        }
        assert_eq!(alvo("10", "21"), "documento:10:21");
    }
}
