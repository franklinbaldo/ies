//! Mede criação, preparação do destino, inclusão e disponibilização no mesmo banco.
use super::*;
use crate::testes_ciencia_processo::executar_rastreando;
use iesei::grupos_envio::{self, Escopo, Membro};

struct Medicao {
    trilhas: [Vec<String>; 6],
    aquecimento: Vec<String>,
    recibos: [Value; 6],
    estado_bloco: String,
    destinos: Vec<(String, String)>,
}

fn medir(indice: bool, aquecer_lista: bool) -> Medicao {
    let pasta = Pasta::nova();
    preparar(&pasta);
    let caminho = pasta.0.join("anti-ies.sqlite3");
    let (banco, instalacao) = estado(&caminho, true, 0, false);
    grupos_envio::semear(
        &banco,
        Escopo {
            instalacao: &instalacao,
            cenario: CENARIO,
            unidade: "TESTE",
        },
        &[Membro {
            id: "110000002".into(),
            nome: "Unidade Receptora".into(),
        }],
    )
    .unwrap();

    let aquecimento = if aquecer_lista {
        let (listado, trilha) = executar_rastreando(
            &pasta,
            &[
                "--json",
                "--unidade",
                "TESTE",
                "bloco",
                "listar",
                "--tipo",
                "assinatura",
            ],
            None,
            Some(indice),
        );
        assert!(
            listado.status.success(),
            "{}",
            String::from_utf8_lossy(&listado.stderr)
        );
        assert_eq!(
            json(&listado)["lista"]["itens"].as_array().unwrap().len(),
            1
        );
        trilha
    } else {
        Vec::new()
    };

    let (criado, criar) = executar_rastreando(
        &pasta,
        &[
            "--json",
            "bloco",
            "criar",
            "--descricao",
            "Jornada completa",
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

    let (alterado, alterar) = executar_rastreando(
        &pasta,
        &[
            "--json",
            "--unidade",
            "TESTE",
            "bloco",
            "alterar",
            novo,
            "--para",
            "Unidade Receptora",
            "--confirmar",
        ],
        None,
        Some(indice),
    );
    assert!(
        alterado.status.success(),
        "{}",
        String::from_utf8_lossy(&alterado.stderr)
    );
    let recibo_alteracao = json(&alterado);

    let (incluido, incluir) = executar_rastreando(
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

    let (listado, listar) = executar_rastreando(
        &pasta,
        &[
            "--json",
            "--unidade",
            "TESTE",
            "bloco",
            "listar",
            "--tipo",
            "assinatura",
        ],
        None,
        Some(indice),
    );
    assert!(
        listado.status.success(),
        "{}",
        String::from_utf8_lossy(&listado.stderr)
    );
    assert!(
        json(&listado)["lista"]["itens"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["numero"] == novo)
    );
    let (previa, previa_trilha) = executar_rastreando(
        &pasta,
        &[
            "--json",
            "--unidade",
            "TESTE",
            "bloco",
            "disponibilizar",
            novo,
        ],
        None,
        Some(indice),
    );
    assert!(
        previa.status.success(),
        "{}",
        String::from_utf8_lossy(&previa.stderr)
    );
    let recibo_previa = json(&previa);
    let (confirmado, confirmar) = executar_rastreando(
        &pasta,
        &[
            "--json",
            "--unidade",
            "TESTE",
            "bloco",
            "disponibilizar",
            novo,
            "--confirmar",
        ],
        None,
        Some(indice),
    );
    assert!(
        confirmado.status.success(),
        "{}",
        String::from_utf8_lossy(&confirmado.stderr)
    );
    let recibo_confirmacao = json(&confirmado);

    let banco = Connection::open(caminho).unwrap();
    let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
    let estado_bloco: String = banco
        .query_row(
            "SELECT estado FROM sim_bloco_linha WHERE origem=?1 AND cenario=?2 AND tipo='assinatura' AND numero=?3",
            rusqlite::params![ORIGEM, CENARIO, novo],
            |row| row.get(0),
        )
        .unwrap();
    let detalhe = bloco_detalhe::ler(&banco, &instalacao, CENARIO, Tipo::Assinatura, novo)
        .unwrap()
        .unwrap();
    assert_eq!(detalhe.total, 1);
    assert_eq!(detalhe.itens[0].documento.as_deref(), Some(DOC));
    let destinos = iesei::bloco_destino_sintetico::ler(&banco, &instalacao, CENARIO, novo)
        .unwrap()
        .unwrap()
        .destinos
        .into_iter()
        .map(|destino| (destino.id, destino.nome))
        .collect();
    let recibos = [
        recibo_criacao,
        recibo_alteracao,
        recibo_inclusao,
        json(&listado),
        recibo_previa,
        recibo_confirmacao,
    ]
    .map(|mut recibo| {
        if let Some(objeto) = recibo.as_object_mut() {
            objeto.remove("requisicoes");
        }
        recibo
    });
    Medicao {
        trilhas: [criar, alterar, incluir, listar, previa_trilha, confirmar],
        aquecimento,
        recibos,
        estado_bloco,
        destinos,
    }
}

#[test]
fn criar_preparar_destino_incluir_e_disponibilizar_com_indice_frio_ou_desligado() {
    let desligado = medir(false, false);
    let frio = medir(true, false);
    let lista_aquecida = medir(true, true);
    eprintln!("índice desligado: {:?}", desligado.trilhas);
    eprintln!("índice frio: {:?}", frio.trilhas);
    eprintln!(
        "lista aquecida: {:?}; trilha de aquecimento: {:?}",
        lista_aquecida.trilhas, lista_aquecida.aquecimento
    );
    let totais = |m: &Medicao| m.trilhas.iter().map(Vec::len).collect::<Vec<_>>();
    let total_desligado: usize = totais(&desligado).iter().sum();
    let total_frio: usize = totais(&frio).iter().sum();
    eprintln!(
        "etapas desligado={:?}, total={total_desligado}; frio={:?}, total={total_frio}",
        totais(&desligado),
        totais(&frio)
    );
    assert_eq!(totais(&desligado), vec![5, 10, 11, 2, 5, 10]);
    assert_eq!(totais(&frio), vec![5, 8, 9, 1, 4, 8]);
    assert_eq!(totais(&lista_aquecida), vec![4, 8, 9, 1, 4, 8]);
    assert_eq!(lista_aquecida.aquecimento.len(), 2);
    assert_eq!(
        lista_aquecida.aquecimento,
        ["GET procedimento_controlar", "GET bloco_assinatura_listar"]
    );
    let total_aquecida: usize = totais(&lista_aquecida).iter().sum();
    let total_aquecimento = lista_aquecida.aquecimento.len();
    assert_eq!(total_aquecimento + total_aquecida, 36);
    for medicao in [&desligado, &frio, &lista_aquecida] {
        for (etapa, (trilha, acao)) in medicao
            .trilhas
            .iter()
            .zip([
                "bloco_assinatura_cadastrar",
                "bloco_assinatura_alterar",
                "bloco_escolher",
                "bloco_assinatura_listar",
                "bloco_assinatura_disponibilizar_sintetico",
                "bloco_assinatura_disponibilizar_sintetico",
            ])
            .enumerate()
        {
            let posts: Vec<_> = trilha.iter().filter(|p| p.starts_with("POST ")).collect();
            let mutadores: Vec<_> = posts.iter().filter(|p| p.contains(acao)).collect();
            let mutadores_esperados = match etapa {
                3 | 4 => 0,
                _ => 1,
            };
            assert_eq!(mutadores.len(), mutadores_esperados, "{acao}: {trilha:?}");
            if etapa == 2 {
                assert_eq!(
                    posts
                        .iter()
                        .filter(|p| p.contains("protocolo_pesquisa_rapida"))
                        .count(),
                    1,
                    "{trilha:?}"
                );
            }
        }
    }
    assert_eq!(desligado.recibos, frio.recibos);
    assert_eq!(desligado.recibos, lista_aquecida.recibos);
    assert_eq!(desligado.estado_bloco, "Disponibilizado");
    assert_eq!(desligado.recibos[5]["disponibilizado"], true);
    assert_eq!(frio.estado_bloco, desligado.estado_bloco);
    assert_eq!(lista_aquecida.estado_bloco, desligado.estado_bloco);
    assert_eq!(
        desligado.destinos,
        [("110000002".into(), "Unidade Receptora".into())]
    );
    assert_eq!(frio.destinos, desligado.destinos);
    assert_eq!(lista_aquecida.destinos, desligado.destinos);
    assert!(total_frio < total_desligado);
}
