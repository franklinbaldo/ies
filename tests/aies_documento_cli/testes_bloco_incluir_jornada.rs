//! Mede criação e inclusão documental no mesmo bloco e banco sintético.
use super::*;
use crate::testes_ciencia_processo::executar_rastreando;

struct Medicao {
    criar: Vec<String>,
    incluir: Vec<String>,
    recibos: [Value; 2],
}

fn medir(indice: bool) -> Medicao {
    let pasta = Pasta::nova();
    preparar(&pasta);
    let (criado, trilha_criacao) = executar_rastreando(
        &pasta,
        &[
            "--json",
            "bloco",
            "criar",
            "--descricao",
            "Jornada criar e incluir",
            "--confirmar",
        ],
        None,
        Some(indice),
    );
    assert!(
        criado.status.success(),
        "{}",
        String::from_utf8_lossy(&criado.stderr)
    );
    let recibo_criacao = json(&criado);
    let novo = recibo_criacao["bloco"]["numero"].as_str().unwrap();
    assert_eq!(novo, "2196");
    let (incluido, trilha_inclusao) = executar_rastreando(
        &pasta,
        &[
            "--json",
            "bloco",
            "incluir",
            novo,
            "--documento",
            DOC,
            "--confirmar",
        ],
        None,
        Some(indice),
    );
    assert!(
        incluido.status.success(),
        "{}",
        String::from_utf8_lossy(&incluido.stderr)
    );
    let recibo_inclusao = json(&incluido);
    assert_eq!(recibo_inclusao["presente_antes"], false);
    assert_eq!(recibo_inclusao["presente_depois"], true);
    assert_eq!(recibo_inclusao["alterado"], true);
    let banco = Connection::open(pasta.0.join("anti-ies.sqlite3")).unwrap();
    let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
    let detalhe = bloco_detalhe::ler(&banco, &instalacao, CENARIO, Tipo::Assinatura, novo)
        .unwrap()
        .unwrap();
    assert_eq!(detalhe.total, 1);
    assert_eq!(detalhe.itens[0].documento.as_deref(), Some(DOC));
    Medicao {
        criar: trilha_criacao,
        incluir: trilha_inclusao,
        recibos: [recibo_criacao, recibo_inclusao].map(|mut recibo| {
            recibo.as_object_mut().unwrap().remove("requisicoes");
            recibo
        }),
    }
}

#[test]
fn criar_e_incluir_mede_primeira_descoberta_com_indice_frio_ou_desligado() {
    let desligado = medir(false);
    let frio = medir(true);
    eprintln!(
        "índice desligado: criar={} {:?}; incluir={} {:?}; total={}",
        desligado.criar.len(),
        desligado.criar,
        desligado.incluir.len(),
        desligado.incluir,
        desligado.criar.len() + desligado.incluir.len()
    );
    eprintln!(
        "índice frio: criar={} {:?}; incluir={} {:?}; total={}",
        frio.criar.len(),
        frio.criar,
        frio.incluir.len(),
        frio.incluir,
        frio.criar.len() + frio.incluir.len()
    );
    let criacao_esperada = [
        "GET procedimento_controlar",
        "GET bloco_assinatura_listar",
        "GET bloco_assinatura_cadastrar",
        "POST bloco_assinatura_cadastrar",
        "GET bloco_assinatura_listar",
    ];
    assert_eq!(desligado.criar, criacao_esperada);
    assert_eq!(frio.criar, criacao_esperada);
    for trilha in [&desligado.incluir, &frio.incluir] {
        assert_eq!(
            trilha
                .iter()
                .filter(|pedido| *pedido == "POST protocolo_pesquisa_rapida")
                .count(),
            1
        );
        assert_eq!(
            trilha
                .iter()
                .filter(|pedido| *pedido == "POST bloco_escolher")
                .count(),
            1
        );
    }
    assert_eq!((desligado.criar.len(), frio.criar.len()), (5, 5));
    assert_eq!((desligado.incluir.len(), frio.incluir.len()), (11, 9));
    assert!(frio.incluir.len() < desligado.incluir.len());
    assert_eq!(desligado.recibos, frio.recibos);
}
