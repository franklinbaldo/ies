//! Contagem (#184) da troca de unidade com a bancada HTTP sintética.
//! O Roteiro usa `testes_http::atender`: cada tentativa é registrada
//! antes de devolver sucesso, 302, falha de rede ou recusa do POST.
use super::*;
use crate::colheita_do_controle::Colheita;
use crate::instalacao::Instalacao;
use crate::transporte::sessao::CookieDaSessao;
use crate::unidade_trocar::tests_apoio::{
    ID_A, ID_B, ORIGEM, Pedido, Resposta, Roteiro, arquivo_de_cookie, controle, html,
    localizacao_com_aviso, localizacao_limpa, redireciona, tela, url_controle,
};

fn executar(
    sigla: &str,
    confirmar: bool,
    respostas: Vec<Resposta>,
) -> (Result<Troca, ErroTroca>, Vec<Pedido>, u32) {
    executar_com_colheita(sigla, confirmar, respostas, &Colheita::nenhuma())
}

fn executar_com_colheita(
    sigla: &str,
    confirmar: bool,
    respostas: Vec<Resposta>,
    colheita: &Colheita<'_>,
) -> (Result<Troca, ErroTroca>, Vec<Pedido>, u32) {
    let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
    let cookie = arquivo_de_cookie("contagem");
    let url = url_controle(ID_A);
    let sessao = SessaoDaTroca {
        url_do_controle: &url,
        instalacao: &instalacao,
        cookie: &CookieDaSessao::ler(&cookie),
    };
    let pedido = PedidoDeTroca {
        sigla,
        confirmar,
        unidade_esperada: None,
    };
    let mut contador = Contador {
        envio: Roteiro::novo(respostas),
        pedidos: ContagemDeRequisicoes::default(),
    };
    let resultado = trocar_unidade(&sessao, &pedido, colheita, &mut contador);
    let total = u32::try_from(contador.pedidos.total()).unwrap();
    let pedidos = contador.envio.pedidos;
    std::fs::remove_dir_all(cookie.parent().unwrap()).unwrap();
    (resultado, pedidos, total)
}

fn inicio() -> Vec<Resposta> {
    vec![html(controle("PR-A", ID_A)), html(tela())]
}

#[test]
fn get_200_ja_na_unidade_conta_uma_tentativa() {
    let (resultado, pedidos, total) = executar("PR-A", false, vec![html(controle("PR-A", ID_A))]);
    assert!(resultado.is_ok());
    assert_eq!(total, 1);
    assert_eq!(pedidos.len(), 1);
    assert_eq!(pedidos[0].metodo, "GET");
}

#[test]
fn dois_302_sao_dados_e_contam_cinco_tentativas_sem_redirect_automatico() {
    let mut respostas = inicio();
    respostas.extend([
        redireciona(localizacao_com_aviso("https", ID_B)),
        redireciona(localizacao_limpa("https", ID_B)),
        html(controle("PR-B", ID_B)),
    ]);
    let (resultado, pedidos, total) = executar("PR-B", true, respostas);
    assert!(resultado.unwrap().controle_novo.is_some());
    assert_eq!(total, 5); // saída de sucesso histórica
    assert_eq!(
        pedidos.iter().map(|p| p.metodo).collect::<Vec<_>>(),
        ["GET", "GET", "POST", "GET", "GET"]
    );
}

#[test]
fn falha_de_rede_no_segundo_get_conta_as_duas_tentativas() {
    let (resultado, pedidos, total) = executar(
        "PR-B",
        false,
        vec![html(controle("PR-A", ID_A)), Err(FalhaTransporte::Rede)],
    );
    assert!(matches!(
        resultado,
        Err(ErroTroca::Transporte(FalhaTransporte::Rede))
    ));
    assert_eq!(total, 2);
    assert_eq!(
        pedidos.iter().map(|p| p.metodo).collect::<Vec<_>>(),
        ["GET", "GET"]
    );
}

#[test]
fn post_recusado_conta_tres_tentativas_inclusive_o_envio() {
    let mut respostas = inicio();
    respostas.push(Ok((403, "Acesso negado".to_owned(), None)));
    let (resultado, pedidos, total) = executar("PR-B", true, respostas);
    assert!(matches!(resultado, Err(ErroTroca::NaoConfirmado { .. })));
    assert_eq!(total, 3);
    assert_eq!(
        pedidos.iter().map(|p| p.metodo).collect::<Vec<_>>(),
        ["GET", "GET", "POST"]
    );
}

fn colheita_aquecida(indice: &IndiceLocal) -> Colheita<'_> {
    use crate::acao_do_sei::AcaoDoSei;
    use crate::tela_html::HtmlServido;
    use crate::unidade_trocar::tests_apoio::{COOKIE, url_da_troca};

    let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
    let url = url_controle(ID_A);
    let colheita = Colheita::do_cookie(indice, &instalacao, COOKIE, &url);
    colheita.colher(
        &HtmlServido::de_teste(&controle("PR-A", ID_A)),
        Some("text/html; charset=iso-8859-1"),
    );
    assert_eq!(
        colheita.link(AcaoDoSei::InfraTrocarUnidade, "PR-A"),
        Some(url_da_troca(ID_A))
    );
    colheita
}

#[test]
fn troca_com_menu_guardado_dispensa_o_get_do_controle() {
    use crate::unidade_trocar::tests_apoio::url_da_troca;

    for confirmar in [false, true] {
        let ambiente = crate::processo_concluir::tests_apoio::ambiente();
        let colheita = colheita_aquecida(&ambiente.indice);
        let retorno = || {
            [
                redireciona(localizacao_com_aviso("https", ID_B)),
                redireciona(localizacao_limpa("https", ID_B)),
                html(controle("PR-B", ID_B)),
            ]
        };
        let mut fria = inicio();
        let mut quente = vec![html(tela())];
        if confirmar {
            fria.extend(retorno());
            quente.extend(retorno());
        }
        let (resultado_frio, pedidos_frios, total_frio) = executar("PR-B", confirmar, fria);
        let (resultado_quente, pedidos_quentes, total_quente) =
            executar_com_colheita("PR-B", confirmar, quente, &colheita);
        let resultado_frio = resultado_frio.unwrap();
        let resultado_quente = resultado_quente.unwrap();
        assert_eq!(resultado_quente.antes, "PR-A");
        assert_eq!(resultado_quente.escolhida, resultado_frio.escolhida);
        assert_eq!(resultado_quente.oferecidas, resultado_frio.oferecidas);
        assert!(resultado_quente.controle_inicial.is_none());
        assert_eq!(resultado_quente.controle_novo.is_some(), confirmar);
        assert_eq!(pedidos_quentes[0].url, url_da_troca(ID_A));
        assert_eq!(pedidos_quentes, pedidos_frios[1..]);
        assert_eq!(
            (total_frio, total_quente),
            if confirmar { (5, 4) } else { (2, 1) }
        );
    }
}

#[test]
fn menu_recusado_ou_de_outra_unidade_volta_uma_vez_ao_controle() {
    use crate::acao_do_sei::AcaoDoSei;
    use crate::unidade_trocar::tests_apoio::{ID_C, url_da_troca};

    for recusa in [
        Ok((404, "Não encontrado".to_owned(), None)),
        html(tela().replace(ID_A, ID_C)),
    ] {
        let ambiente = crate::processo_concluir::tests_apoio::ambiente();
        let colheita = colheita_aquecida(&ambiente.indice);
        let mut respostas = vec![recusa];
        respostas.extend(inicio());
        let (resultado, pedidos, total) =
            executar_com_colheita("PR-B", false, respostas, &colheita);
        assert!(resultado.unwrap().controle_inicial.is_some());
        assert_eq!(total, 3);
        assert_eq!(
            pedidos.iter().map(|p| p.url.as_str()).collect::<Vec<_>>(),
            [url_da_troca(ID_A), url_controle(ID_A), url_da_troca(ID_A)]
        );
        assert!(pedidos.iter().all(|p| p.metodo == "GET"));
        assert!(
            colheita
                .link(AcaoDoSei::InfraTrocarUnidade, "PR-A")
                .is_none()
        );
    }
}

#[test]
fn menu_guardado_com_a_unidade_solicitada_mantem_uma_requisicao() {
    let ambiente = crate::processo_concluir::tests_apoio::ambiente();
    let colheita = colheita_aquecida(&ambiente.indice);
    let (resultado, trilha, total) =
        executar_com_colheita("PR-A", true, vec![html(tela())], &colheita);
    let resultado = resultado.unwrap();
    assert!(resultado.escolhida.is_none());
    assert!(resultado.controle_novo.is_none());
    assert_eq!(total, 1);
    assert_eq!(trilha[0].metodo, "GET");
}
