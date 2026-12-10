use super::{EntradaDeJuntada, Leitura, executar_bancada, json};

const FRIA: &[&str] = &[
    "GET procedimento_controlar 200",
    "POST protocolo_pesquisa_rapida 302",
    "GET procedimento_trabalhar 200",
    "GET procedimento_visualizar 200",
];
const QUENTE: &[&str] = &[
    "GET procedimento_trabalhar 200",
    "GET procedimento_visualizar 200",
];
const PREPARO: &[&str] = &[
    "GET documento_escolher_tipo 200",
    "GET documento_receber 200",
    "POST documento_receber 200",
];
const ESCRITA: &[&str] = &[
    "POST documento_upload_anexo 200",
    "POST documento_receber 302",
];
const ARVORE: &[&str] = &["GET procedimento_visualizar 200"];

#[test]
fn inclusao_externa_reusa_a_abertura_e_rele_a_arvore_depois_do_cadastro() {
    for juntar in [false, true] {
        for previa in [true, false] {
            for (aquecida, com_escopo) in [(false, false), (false, true), (true, true)] {
                conferir(juntar, previa, aquecida, com_escopo, None);
            }
        }
    }
}

#[test]
fn inclusao_externa_rele_a_arvore_com_unidade_explicita() {
    for juntar in [false, true] {
        for (aquecida, com_escopo) in [(false, false), (false, true), (true, true)] {
            conferir(juntar, false, aquecida, com_escopo, Some("TESTE"));
        }
    }
}

fn conferir(juntar: bool, previa: bool, aquecida: bool, com_escopo: bool, unidade: Option<&str>) {
    let entrada = if juntar {
        EntradaDeJuntada::Processo { previa }
    } else {
        EntradaDeJuntada::Documento { previa }
    };
    let (saidas, eventos, total, _) = executar_bancada(
        None,
        None,
        entrada,
        Leitura::MedirJuntada {
            aquecida,
            com_escopo,
            unidade,
        },
        &[],
        None,
        None,
    );
    assert!(
        saidas.iter().all(|s| s.status.success()),
        "juntar={juntar} prévia={previa} aquecida={aquecida} com_escopo={com_escopo}: {saidas:?} {eventos:?}"
    );
    let i = usize::from(aquecida);
    let inicio = if aquecida {
        assert_eq!(&eventos[..FRIA.len()], FRIA);
        FRIA.len()
    } else {
        0
    };
    let resultado = json(&saidas[i]);
    let leitura = json(&saidas[i + 1]);
    assert_eq!(resultado["confirmado"], !previa);
    assert_eq!(total, usize::from(!previa));
    let abertura = if aquecida { QUENTE } else { FRIA };
    let mut esperados = [abertura, PREPARO].concat();
    if !previa {
        esperados.extend(ESCRITA);
        esperados.extend(match (com_escopo, unidade, aquecida) {
            (true, None, _) => ARVORE,
            (_, _, true) => QUENTE,
            _ => FRIA,
        });
        assert_eq!(resultado["numero_sei"], "050000001");
        assert!(
            leitura["documentos"].to_string().contains("050000001"),
            "o processo relido contém o documento confirmado"
        );
    }
    let fim = inicio + esperados.len();
    assert_eq!(resultado["requisicoes"], esperados.len(), "{eventos:?}");
    eprintln!(
        "juntar={juntar} índice aquecido={aquecida} escopo={com_escopo} unidade={unidade:?}: {}",
        resultado["requisicoes"]
    );
    assert_eq!(&eventos[inicio..fim], esperados, "{eventos:?}");
    assert_eq!(leitura["requisicoes"], eventos.len() - fim);
}
