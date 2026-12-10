use super::{ACAO, Erro, consultar};
use crate::acao_do_sei::AcaoDoSei;
use crate::indice_local::{ChaveDoLink, unidade_dos_links};
use crate::instalacao::Instalacao;
use crate::processo_concluir::escrita::Contador;
use crate::processo_concluir::tests_apoio::{
    ID, ORIGEM, UNIDADE, absoluta, ambiente, arvore, get, ok, rodar_com, url_arvore,
};
use crate::propriedades_processo::tests_apoio::acao_da_barra;
use crate::transporte::FalhaTransporte;

const CONTEXTO: &str = "infra_sistema=100000100&infra_unidade_atual=110000001";

fn link(hash: char) -> String {
    format!(
        "controlador.php?acao=andamento_situacao_gerenciar&acao_origem=procedimento_visualizar&acao_retorno=arvore_visualizar&id_procedimento={ID}&arvore=1&{CONTEXTO}&infra_hash={}",
        hash.to_string().repeat(64)
    )
}

fn tela() -> String {
    format!(
        r#"<div id="divInfraBarraLocalizacao">Gerenciar Ponto de Controle</div>
        <form id="frmGerenciarSituacao" method="post" action="controlador.php?acao=andamento_situacao_gerenciar&acao_origem=andamento_situacao_gerenciar&id_procedimento={ID}&arvore=1&{CONTEXTO}&infra_hash={hash}">
          <input type="hidden" name="hdnIdProtocolo" value="{ID}">
          <select id="selSituacao" name="selSituacao">
            <option value="null"></option><option value="1" selected>Iniciado</option>
          </select>
        </form>"#,
        hash = "c".repeat(64),
    )
}

#[test]
fn oferta_recusada_e_substituida_pelo_link_da_arvore() {
    let atual = link('b');
    let anterior = absoluta(&link('a'));
    let ((consulta, contagem, substituta), pedidos) = rodar_com(
        &ambiente(),
        vec![
            Ok((404, String::new(), None)),
            ok(arvore(&[UNIDADE], &[acao_da_barra(&atual)])),
            ok(tela()),
        ],
        |sessao, numero, indice, roteiro| {
            let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
            let geracao = crate::sessao_login::geracao_da_sessao(sessao.cookie.valor().unwrap());
            let unidade = unidade_dos_links(sessao.url_do_controle).unwrap();
            let chave = ChaveDoLink {
                geracao_sessao: &geracao,
                unidade: &unidade,
                acao: ACAO,
                alvo: ID,
            };
            indice.registrar_processo(&instalacao, numero.as_str(), ID);
            indice
                .registrar_link(&instalacao, chave, &anterior)
                .unwrap();
            indice
                .registrar_link(
                    &instalacao,
                    ChaveDoLink {
                        acao: AcaoDoSei::ProcedimentoVisualizar,
                        ..chave
                    },
                    &url_arvore(),
                )
                .unwrap();
            let mut rede = Contador::novo(roteiro);
            let consulta = consultar(sessao, numero, None, indice, &mut rede).unwrap();
            let nova = indice.link(&instalacao, chave).unwrap();
            (consulta, rede.feitas(), nova)
        },
    );
    assert_eq!(consulta.id, ID);
    assert_eq!(consulta.pontos.ponto_atual.as_deref(), Some("1"));
    assert_eq!(contagem, 3);
    assert!(
        pedidos == [get(&anterior), get(&url_arvore()), get(&absoluta(&atual))],
        "a trilha deve tentar a oferta vencida, consultar a árvore e ler a oferta atual"
    );
    assert!(substituta.url() == absoluta(&atual));
}

#[test]
fn http_403_na_oferta_guardada_encerra_leitura() {
    let guardada = absoluta(&link('a'));
    let ((consulta, contagem), pedidos) = rodar_com(
        &ambiente(),
        vec![Ok((403, String::new(), None))],
        |sessao, numero, indice, roteiro| {
            let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
            let geracao = crate::sessao_login::geracao_da_sessao(sessao.cookie.valor().unwrap());
            let unidade = unidade_dos_links(sessao.url_do_controle).unwrap();
            let chave = ChaveDoLink {
                geracao_sessao: &geracao,
                unidade: &unidade,
                acao: ACAO,
                alvo: ID,
            };
            indice.registrar_processo(&instalacao, numero.as_str(), ID);
            indice
                .registrar_link(&instalacao, chave, &guardada)
                .unwrap();
            let mut rede = Contador::novo(roteiro);
            let consulta = consultar(sessao, numero, None, indice, &mut rede);
            (consulta, rede.feitas())
        },
    );
    assert!(matches!(
        consulta,
        Err(Erro::Transporte(FalhaTransporte::Status(ref recusa))) if recusa.status == 403
    ));
    assert_eq!(contagem, 1);
    assert!(
        pedidos == [get(&guardada)],
        "a leitura deve terminar após a recusa"
    );
}
