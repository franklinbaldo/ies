//! Formulário sintético de anotação; identidade lexical não é ID real do SEI.
use crate::{Estado, Resposta, escapar, processo_envio, protocolo_sintetico::INFRA_HASH};
use iesei::{bloco_detalhe, instalacao::Instalacao};
use rusqlite::Connection;

pub(crate) const ORIGEM: &str = "https://sei.test/sei";
pub(crate) const ACAO: &str = "rel_bloco_protocolo_alterar";

fn consulta(numero: &str, doc: &str) -> String {
    format!("controlador.php?acao={ACAO}&acao_origem={ACAO}&id_bloco_anotacao={numero}&id_bloco={numero}&id_protocolo={doc}&infra_hash={INFRA_HASH}")
}

pub(crate) fn link(numero: &str, doc: &str) -> String {
    format!("<a href='{}'>Anotar</a>", escapar(&consulta(numero, doc)))
}

fn identidade(alvo: &str) -> Option<(&str, &str)> {
    let (caminho, query) = alvo.split_once('?')?;
    let pares = processo_envio::pares(query)?;
    let campo = |nome| processo_envio::campo_unico(&pares, nome);
    let numero = campo("id_bloco")?;
    let doc = campo("id_protocolo")?;
    (caminho == "/sei/controlador.php"
        && pares.len() == 6
        && campo("acao") == Some(ACAO)
        && campo("acao_origem") == Some(ACAO)
        && campo("id_bloco_anotacao") == Some(numero)
        && campo("infra_hash") == Some(INFRA_HASH)
        && [numero, doc].iter().all(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())))
        .then_some((numero, doc))
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if instalacao.url_base() != ORIGEM {
        return Resposta::nova(Estado::AcessoNegado);
    }
    if !matches!(metodo, "GET" | "POST") {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some((numero, doc)) = identidade(alvo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if metodo == "GET" {
        let Ok(texto) = bloco_detalhe::anotacao_documento(banco, instalacao, cenario, numero, doc) else {
            return Resposta::nova(Estado::DadosInsuficientes);
        };
        let action = escapar(&consulta(numero, doc));
        // Uma quebra inicial é descartada pelo parser HTML do textarea.
        let texto = escapar(&texto).replace('\r', "&#13;");
        return Resposta::html(format!(
            "<html><body><form id='frmRelBlocoProtocoloCadastro' method='post' action='{action}'>\
             <input type='hidden' name='hdnIdProtocolo' value='{doc}'>\
             <input type='hidden' name='hdnIdBloco' value='{numero}'>\
             <textarea id='txtAnotacao' name='txtAnotacao' maxlength='2000'>\n{texto}</textarea>\
             <button type='submit' name='sbmAlterarRelBlocoProtocolo' value='Salvar'>Salvar</button>\
             </form></body></html>"
        ));
    }
    let Some(pares) = processo_envio::pares(corpo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let campo = |nome| processo_envio::campo_unico(&pares, nome);
    let Some(texto) = campo("txtAnotacao").and_then(processo_envio::decodificar_formulario) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if pares.len() != 4
        || campo("hdnIdProtocolo") != Some(doc)
        || campo("hdnIdBloco") != Some(numero)
        || campo("sbmAlterarRelBlocoProtocolo") != Some("Salvar")
        || texto.encode_utf16().count() > 2000
        || texto.contains('\0')
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    match bloco_detalhe::anotar_documento(banco, instalacao, cenario, numero, doc, &texto) {
        Ok(_) => Resposta::redirecionar(format!(
            "controlador.php?acao=rel_bloco_protocolo_listar&id_bloco={numero}&infra_hash={INFRA_HASH}"
        )),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iesei::bloco_detalhe::{Detalhe, Item, guardar, ler};
    use iesei::blocos::{self, Linha, Pagina, Tipo};

    #[test]
    fn formulario_anota_limpa_e_recusa_identidades_divergentes() {
        let mut banco = Connection::open_in_memory().unwrap();
        iesei::banco_cassettes::iniciar(&banco).unwrap();
        let origem = Instalacao::interpretar(ORIGEM).unwrap();
        blocos::guardar(&mut banco, &origem, "a", &Pagina {
            tipo: Tipo::Assinatura, total: 1, faixa: Some((1, 1)),
            linhas: vec![Linha { numero: "1".into(), estado: "Gerado".into(), descricao: String::new() }],
        }).unwrap();
        let detalhe = Detalhe { numero: "1".into(), tipo: Tipo::Assinatura, total: 2, faixa: Some((1, 2)),
            itens: ["007", "7"].map(|doc| Item { processo: "p".into(), documento: Some(doc.into()), tipo: None, anotacoes: "antes".into() }).to_vec() };
        guardar(&mut banco, &origem, "a", &detalhe).unwrap();
        let rota = format!("/sei/{}", consulta("1", "007"));
        let chamar = |metodo, rota: &str, corpo: &str| crate::rotas::responder(metodo, rota, corpo.as_bytes(), &banco, &origem, "a");
        let lista = format!("/sei/controlador.php?acao=rel_bloco_protocolo_listar&id_bloco=1&infra_hash={INFRA_HASH}");
        let antes = banco.total_changes();
        assert!(chamar("GET", &lista, "").corpo.contains("id_protocolo=007"));
        assert!(chamar("GET", &rota, "").corpo.contains("maxlength='2000'"));
        assert_eq!(banco.total_changes(), antes);
        let base = "hdnIdProtocolo=007&hdnIdBloco=1&sbmAlterarRelBlocoProtocolo=Salvar";
        assert_eq!(chamar("POST", &rota, base).estado, Estado::RequisicaoInvalida);
        assert_eq!(chamar("POST", &rota, &format!("{base}&txtAnotacao=&txtAnotacao=outro")).estado, Estado::RequisicaoInvalida);
        assert_eq!(chamar("POST", &rota, &format!("{}&txtAnotacao=novo", base.replace("007", "7"))).estado, Estado::RequisicaoInvalida);
        assert_eq!(banco.total_changes(), antes);
        for (valor, literal) in [("++caf%C3%A9+%26+%3C%2Ftextarea%3E++", "  café & </textarea>  "), ("", "")] {
            assert!(chamar("POST", &rota, &format!("{base}&txtAnotacao={valor}")).localizacao.is_some());
            let atual = ler(&banco, &origem, "a", Tipo::Assinatura, "1").unwrap().unwrap();
            assert_eq!(atual.itens[0].anotacoes, literal);
            assert_eq!(atual.itens[1], detalhe.itens[1]);
            assert!(chamar("GET", &rota, "").corpo.contains(&format!(">\n{}</textarea>", escapar(literal))));
            assert_eq!(chamar("GET", &lista, "").estado, Estado::Ok);
        }
    }
}
