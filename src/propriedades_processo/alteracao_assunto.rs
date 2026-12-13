//! Autocomplete de classificação por assunto exibido no cadastro da UnB.
use crate::formulario_web::{ConsultaAjax, EfeitoAvaliado, TelaServida, derivar_consulta_ajax};
use crate::instalacao::Instalacao;
use crate::resposta_ajax::{ErroXml, RespostaAjax};
use crate::transporte::{FalhaTransporte, decodificar_resposta_xml};
use crate::visao_do_controle::EnvioDoControle;

const PREFIXO: &str =
    "objAutoCompletarAssuntoRI1223 = new infraAjaxAutoCompletar('hdnIdAssunto','txtAssunto','";
const AUTOCOMPLETAR: ConsultaAjax = ConsultaAjax {
    acao_ajax: crate::acao_do_sei::AcaoAjaxDoSei::AssuntoAutoCompletarRi1223,
    campos: &["palavras_pesquisa"],
    efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
        evidencia: "cassette processo-alterar-unb, índices 30 e 33: listas de assuntos",
    },
};

#[derive(Debug, Clone, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum ErroAssunto {
    AutocompletarNaoDeclarado,
    Derivacao(#[from] crate::formulario_web::ErroSubmissaoFormulario),
    Transporte(#[from] FalhaTransporte),
    Xml(#[from] ErroXml),
    RespostaNaoReconhecida,
    CodigoNaoOferecido,
    CodigoAmbiguo,
}

fn url_publicada(html: &crate::tela_html::HtmlServido) -> Result<&str, ErroAssunto> {
    let mut urls = html
        .lines()
        .filter_map(|linha| linha.trim().strip_prefix(PREFIXO))
        .filter_map(|resto| resto.strip_suffix("');"));
    match (urls.next(), urls.next()) {
        (Some(url), None) if url.starts_with("controlador_ajax.php?") => Ok(url),
        _ => Err(ErroAssunto::AutocompletarNaoDeclarado),
    }
}

fn escolher(codigo: &str, xml: &str) -> Result<(String, String), ErroAssunto> {
    let resposta = RespostaAjax::ler(xml)?;
    let raizes = resposta.elementos("itens");
    let [raiz] = raizes.as_slice() else {
        return Err(ErroAssunto::RespostaNaoReconhecida);
    };
    let mut encontrado = None;
    for item in raiz.descendentes("item") {
        let id = item
            .atributo("id")
            .ok_or(ErroAssunto::RespostaNaoReconhecida)?;
        let rotulo = item
            .atributo("descricao")
            .ok_or(ErroAssunto::RespostaNaoReconhecida)?;
        let assunto = super::super::tela::assunto_de_opcao(id, rotulo)
            .map_err(|_| ErroAssunto::RespostaNaoReconhecida)?;
        if assunto.codigo == codigo
            && encontrado
                .replace((id.to_owned(), rotulo.to_owned()))
                .is_some()
        {
            return Err(ErroAssunto::CodigoAmbiguo);
        }
    }
    encontrado.ok_or(ErroAssunto::CodigoNaoOferecido)
}

pub(crate) fn resolver(
    envio: &mut impl EnvioDoControle,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    cookie: &str,
    codigo: &str,
) -> Result<(String, String), ErroAssunto> {
    let consulta = derivar_consulta_ajax(
        &AUTOCOMPLETAR,
        instalacao,
        tela,
        url_publicada(tela.html)?,
        &[("palavras_pesquisa", codigo)],
    )?;
    let resposta = envio.post(consulta, cookie)?;
    escolher(codigo, &decodificar_resposta_xml(resposta.resposta)?)
}

fn literal_aspas(texto: &str) -> Option<(&str, &str)> {
    let aspa = texto.bytes().next()?;
    if aspa != b'\'' && aspa != b'"' {
        return None;
    }
    let resto = &texto[1..];
    let fim = resto.find(aspa as char)?;
    Some((&resto[..fim], &resto[fim + 1..]))
}

fn extrair_id_objeto(obj: &str) -> Option<&str> {
    let inner = obj.trim().strip_prefix('{')?.strip_suffix('}')?.trim();
    let idx = inner.find("id_assunto")?;
    let depois = inner[idx + "id_assunto".len()..].trim_start();
    let apos_colon = depois.strip_prefix(':')?.trim_start();
    let (id, _) = literal_aspas(apos_colon)?;
    Some(id)
}

fn extrair_id_entrada(expr: &str) -> Option<&str> {
    let t = expr.trim();
    if let Some((id, resto)) = literal_aspas(t)
        && resto.trim().is_empty()
    {
        return Some(id);
    }
    extrair_id_objeto(t)
}

/// Verifica se o ID pedido consta de `arrAssuntosNegados` (formato indexado
/// `arrAssuntosNegados[0] = {id_assunto:'...'}` ou `.push(...)`). Declarações
/// com forma desconhecida falham fechadas.
pub(super) fn assunto_bloqueado_na_tela(html: &str, id_assunto: &str) -> bool {
    const NOME: &str = "arrAssuntosNegados";
    let bytes = html.as_bytes();
    let mut inicio = 0;
    while let Some(rel) = html[inicio..].find(NOME) {
        let pos = inicio + rel;
        inicio = pos + NOME.len();
        if pos > 0 {
            let ant = bytes[pos - 1];
            if ant.is_ascii_alphanumeric() || ant == b'_' {
                continue;
            }
        }
        let resto = html[inicio..].trim_start();
        if let Some(apos_push) = resto.strip_prefix(".push") {
            let apos_push = apos_push.trim_start();
            let Some(dentro) = apos_push.strip_prefix('(') else {
                return true;
            };
            let Some((arg, _)) = dentro.split_once(')') else {
                return true;
            };
            let Some(negado) = extrair_id_entrada(arg) else {
                return true;
            };
            if negado == id_assunto {
                return true;
            }
        } else if let Some(apos_colchete) = resto.strip_prefix('[') {
            let Some((indice, apos_fecha)) = apos_colchete.split_once(']') else {
                return true;
            };
            let apos_eq = apos_fecha.trim_start();
            let Some(rhs) = apos_eq.strip_prefix('=') else {
                continue;
            };
            if rhs.starts_with('=') {
                continue;
            }
            if indice.trim().is_empty() || !indice.trim().bytes().all(|b| b.is_ascii_digit()) {
                return true;
            }
            let rhs = rhs.split([';', '\n']).next().unwrap_or(rhs);
            let Some(negado) = extrair_id_entrada(rhs) else {
                return true;
            };
            if negado == id_assunto {
                return true;
            }
        } else if let Some(rhs) = resto.strip_prefix('=')
            && !rhs.starts_with('=')
        {
            let rhs = rhs.split([';', '\n']).next().unwrap_or(rhs).trim();
            if rhs != "Array()" && rhs != "[]" {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod testes {
    use super::super::{Campo, preparar};
    use super::*;
    use crate::cassette::acervo::gravacao;
    use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate, html_da_resposta};
    use crate::consulta_do_controlador::ConsultaDoControlador;
    use crate::formulario_web::localizar_formulario;
    use crate::propriedades_processo::{
        Assunto, FonteDasPropriedades, PropriedadesLidas, ler_propriedades,
        tela::{assunto_de_opcao, espacos},
    };
    use crate::tela_html::{HtmlServido, arvore};
    use std::path::{Path, PathBuf};

    #[test]
    fn codigo_exato_conserva_id_lexical_e_recusa_ambiguidade() {
        let xml = "<itens><item id='022' descricao='000.02 - Primeiro'/></itens>";
        assert!(matches!(escolher("000.02", xml), Ok((id, _)) if id == "022"));
        assert!(matches!(
            escolher("000.2", xml),
            Err(ErroAssunto::CodigoNaoOferecido)
        ));
        let xml = "<itens><item id='022' descricao='000.02 - Primeiro'/><item id='22' descricao='000.02 - Segundo'/></itens>";
        assert!(matches!(
            escolher("000.02", xml),
            Err(ErroAssunto::CodigoAmbiguo)
        ));
    }

    #[test]
    fn bloqueio_de_assunto_distingue_id_protegido_de_outros_assuntos() {
        let html_pen1 = "<script>\nvar arrAssuntosNegados = Array();\narrAssuntosNegados[0] = {id_assunto:'377',sigla_unidade:'TESTE_1_2'};\nif (itens[i].value == arrAssuntosNegados[j].id_assunto) {}\n</script>";
        assert!(assunto_bloqueado_na_tela(html_pen1, "377"));
        assert!(!assunto_bloqueado_na_tela(html_pen1, "21"));

        let html_push = "<script>arrAssuntosNegados.push('377');</script>";
        assert!(assunto_bloqueado_na_tela(html_push, "377"));
        assert!(!assunto_bloqueado_na_tela(html_push, "21"));

        let html_desconhecido = "<script>arrAssuntosNegados.push(variavelDinamica());</script>";
        assert!(assunto_bloqueado_na_tela(html_desconhecido, "21"));
    }

    #[test]
    #[ignore = "requer o ZIP original conferido em IES_ACERVO_CACHE"]
    fn replay_assunto_alterar_unb_no_acervo() {
        let raiz = Path::new(env!("CARGO_MANIFEST_DIR"));
        let card = raiz.join("cassettes/unb/processo-alterar-unb--01a51d712e73.md");
        let cache =
            PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("diretório de cassettes"));
        let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
        let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
        let respostas = gravacao::respostas(&captura.json);
        let mut passos = Vec::new();
        for resposta in &respostas {
            match (
                resposta.passo,
                resposta.operacao,
                resposta.metodo,
                resposta.status,
            ) {
                (29 | 32, "procedimento_alterar", "GET", 200) => {
                    let html =
                        HtmlServido::de_teste(&html_da_resposta(resposta.interacao).unwrap());
                    assert!(url_publicada(&html).is_ok());
                    passos.push(resposta.passo);
                }
                (30 | 33, "assunto_auto_completar_RI1223", "POST", 200) => {
                    let _ = ler_oferecido(resposta);
                    passos.push(resposta.passo);
                }
                _ => {}
            }
        }
        assert_eq!(passos, [29, 30, 32, 33]);
        let instalacao = gravacao::instalacao(&captura.json).unwrap();
        conferir_alteracao_observada(&respostas, &instalacao);
    }

    fn ler_oferecido(resposta: &gravacao::Resposta<'_>) -> Assunto {
        let xml = HtmlServido::do_corpo(
            &gravacao::corpo(resposta.interacao),
            &gravacao::mime(resposta.interacao),
        )
        .unwrap();
        let dados = RespostaAjax::ler(&xml).unwrap();
        let itens = dados.elementos("item");
        let [item] = itens.as_slice() else {
            panic!("esperado exatamente um assunto publicado");
        };
        let rotulo = item.atributo("descricao").unwrap();
        let (codigo, _) = rotulo.split_once(" - ").unwrap();
        let (id, rotulo) = escolher(codigo, &xml).unwrap();
        assert!(Some(id.as_str()) == item.atributo("id"));
        assunto_de_opcao(&id, &espacos(&rotulo)).unwrap()
    }

    fn cadastro(resposta: &gravacao::Resposta<'_>, (nup, id): (&str, &str)) -> PropriedadesLidas {
        assert_eq!(
            (resposta.operacao, resposta.metodo, resposta.status),
            ("procedimento_alterar", "GET", 200)
        );
        assert!(gravacao::id_procedimento(resposta.interacao).as_deref() == Some(id));
        let html = HtmlServido::de_teste(&html_da_resposta(resposta.interacao).unwrap());
        ler_propriedades(&html, nup, id, FonteDasPropriedades::Alterar).unwrap()
    }

    fn post_redireciona(resposta: &gravacao::Resposta<'_>, id: &str) {
        assert_eq!(
            (resposta.operacao, resposta.metodo, resposta.status),
            ("procedimento_alterar", "POST", 302)
        );
        assert!(gravacao::id_procedimento(resposta.interacao).as_deref() == Some(id));
        let location = gravacao::localizacao(resposta.interacao).expect("Location publicado");
        let (_, consulta) = location.split_once('?').expect("consulta publicada");
        let alvo = ConsultaDoControlador::ler(consulta).expect("consulta válida");
        assert!(alvo.unico("acao") == Ok("arvore_visualizar"));
        assert!(alvo.unico("id_procedimento") == Ok(id));
        assert!(resposta.interacao["request"].get("body_base64").is_none());
    }

    fn conferir_alteracao_observada(respostas: &[gravacao::Resposta<'_>], instalacao: &Instalacao) {
        let tela_antes = &respostas[32];
        let id = gravacao::id_procedimento(tela_antes.interacao).unwrap();
        let html = HtmlServido::de_teste(&html_da_resposta(tela_antes.interacao).unwrap());
        let dom = arvore(&html);
        let form = localizar_formulario(&dom, "frmProcedimentoCadastro").unwrap();
        let nup = form
            .com_id("hdnProtocoloFormatado")
            .next()
            .unwrap()
            .atributo("value")
            .unwrap();
        let identidade = (nup, id.as_str());
        let antes = cadastro(tela_antes, identidade);
        assert_eq!(antes.assuntos.len(), 1);

        let consulta = &respostas[33];
        assert_eq!(
            (consulta.operacao, consulta.metodo, consulta.status),
            ("assunto_auto_completar_RI1223", "POST", 200)
        );
        let oferecido = ler_oferecido(consulta);
        assert!(
            antes
                .assuntos
                .iter()
                .all(|assunto| assunto.id != oferecido.id)
        );

        post_redireciona(&respostas[34], &id);
        let mut esperado = antes.clone();
        esperado.assuntos.push(oferecido.clone());
        for passo in [35, 37, 39] {
            assert!(cadastro(&respostas[passo], identidade) == esperado);
        }
        let rotulo = format!("{} - {}", oferecido.codigo, oferecido.descricao);
        conferir_derivacao(
            instalacao,
            identidade,
            tela_antes,
            (Campo::IncluirAssunto(&rotulo), &oferecido.id),
            &cadastro(&respostas[35], identidade),
        );

        // A operação inversa no mesmo cenário restabelece o cadastro anterior.
        post_redireciona(&respostas[40], &id);
        let relido = cadastro(&respostas[41], identidade);
        assert!(relido == antes);
        conferir_derivacao(
            instalacao,
            identidade,
            &respostas[39],
            (Campo::RetirarAssunto, &oferecido.id),
            &relido,
        );
    }

    fn conferir_derivacao(
        instalacao: &Instalacao,
        (nup, id): (&str, &str),
        resposta: &gravacao::Resposta<'_>,
        (campo, alvo): (Campo<'_>, &str),
        relido: &PropriedadesLidas,
    ) {
        let mime = gravacao::mime(resposta.interacao);
        let html = HtmlServido::do_corpo(&gravacao::corpo(resposta.interacao), &mime).unwrap();
        let codificacao = crate::pagina_do_controle::codificacao_da_tela(&mime).unwrap();
        assert_eq!(
            codificacao,
            crate::formulario_web::CodificacaoDaTela::Iso88591
        );
        let tela = TelaServida {
            url: resposta.interacao["response"]["url"].as_str().unwrap(),
            html: &html,
            codificacao,
        };
        let (antes, derivada) = preparar(instalacao, &tela, nup, id, campo, alvo, None).unwrap();
        let (_, sem_alteracao) = preparar(
            instalacao,
            &tela,
            nup,
            id,
            Campo::Especificacao,
            &antes.especificacao,
            None,
        )
        .unwrap();

        let corpo = std::str::from_utf8(derivada.corpo()).unwrap();
        let original = std::str::from_utf8(sem_alteracao.corpo()).unwrap();
        let (assuntos, outros): (Vec<_>, Vec<_>) = corpo
            .split('&')
            .partition(|par| par.starts_with("hdnAssuntos="));
        assert!(
            outros
                == original
                    .split('&')
                    .filter(|par| !par.starts_with("hdnAssuntos="))
                    .collect::<Vec<_>>()
        );

        // A lista relida é o oráculo para o campo derivado. O POST original não foi gravado.
        let lista_relida = relido
            .assuntos
            .iter()
            .map(|assunto| format!("{}±{} - {}", assunto.id, assunto.codigo, assunto.descricao))
            .collect::<Vec<_>>()
            .join("¥");
        let bytes: Vec<_> = lista_relida
            .chars()
            .map(|c| u8::try_from(u32::from(c)).unwrap())
            .collect();
        let codificado = form_urlencoded::byte_serialize(&bytes).collect::<String>();
        let esperado = format!("hdnAssuntos={codificado}");
        assert!(assuntos == [esperado.as_str()]);
    }
}
