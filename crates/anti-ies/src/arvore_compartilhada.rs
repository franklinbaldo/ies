//! A árvore `procedimento_visualizar` apresenta o mesmo estado de documentos
//! internos e externos do processo. Hipótese sintética, sem executar JS.
use crate::{Estado, Resposta, documento_arvore, parametro_unico};
use iesei::documentos_simulados as interno;
use iesei::instalacao::Instalacao;
use iesei::pdf_externo as externo;
use rusqlite::Connection;

fn js(valor: &str) -> String {
    valor
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\'', "\\'")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('<', "\\u003c")
}

fn raiz(id: &str, numero: &str) -> String {
    let numero = js(numero);
    format!(
        r#"<html><head><script>
var Nos = new Array();
Nos[0] = new infraArvoreNo("PROCESSO","{id}",null,"controlador.php?acao=arvore_visualizar&id_procedimento={id}","ifrVisualizacao","{numero}","Processo simulado","svg/processo.svg","svg/processo.svg","svg/processo.svg",true,true,"noVisitado",null,"noVisitado","{numero}");
Nos[0].acoes = '';
Nos[0].src = '';
Nos[0].html = '';
</script></head><body><div id="divArvore"></div><form id="frmArvore"></form></body></html>"#
    )
}

fn icone_externo(nome: &str) -> &'static str {
    let ext = std::path::Path::new(nome)
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase);
    match ext.as_deref() {
        Some("html" | "htm") => "svg/documento_html.svg",
        Some("txt") => "svg/documento_txt.svg",
        _ => "svg/documento_pdf.svg",
    }
}

#[allow(clippy::too_many_arguments)]
fn no_documento(
    indice: usize,
    id: &str,
    id_processo: &str,
    id_anexo: &str,
    nome: &str,
    tipo: &str,
    numero: &str,
    mover: &str,
) -> String {
    // SEI 4.0.9 (UnB) rotula o externo com o número entre parênteses:
    // `Anexo (0012272)` no live de 09/11/2026 e na cassette
    // documento-mover-cancelar-unb.
    let rotulo = js(&format!("{tipo} ({numero})"));
    let numero = js(numero);
    let assinatura = crate::protocolo_sintetico::INFRA_HASH;
    let anexo = js(id_anexo);
    let icone = icone_externo(nome);
    format!(
        r#"Nos[{indice}] = new infraArvoreNo("DOCUMENTO","{id}","{id_processo}","about:blank","ifrVisualizacao","{rotulo}","{rotulo}","{icone}","{icone}","{icone}",true,false,null,null,"noVisitado","{numero}");
Nos[{indice}].acoes = '{mover}';
Nos[{indice}].src = 'controlador.php?acao=documento_download_anexo&acao_origem=procedimento_visualizar&id_anexo={anexo}&arvore=1&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={assinatura}';
Nos[{indice}].html = '';
"#
    )
}

// ZIP seletivo de PDFs externos; PDF seletivo em árvore apenas de externos.
fn projetar_links_exportacao(
    pagina: &mut String,
    id_processo: &str,
    inicio: usize,
    externos: usize,
    pdf_observado: bool,
) {
    let link = if pdf_observado {
        crate::processo_exportacao::link_pdf(id_processo)
    } else if inicio == 1 || externos != 0 {
        crate::processo_exportacao::links_da_barra(id_processo, inicio == 1 && externos != 0)
    } else {
        return;
    };
    *pagina = pagina.replacen("Nos[0].acoes = '", &format!("Nos[0].acoes = '{link}"), 1);
}

/// Projeta o que foi efetivamente cadastrado, não o upload temporário.
/// Quando há snapshot de versões, mantém intactos os nós e seus links.
pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
) -> Resposta {
    if metodo != "GET" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some(id_processo) = parametro_unico(alvo, "id_procedimento") else {
        return documento_arvore::responder(metodo, alvo, banco, origem, cenario);
    };
    let processo = match externo::processo(banco, origem, cenario, id_processo) {
        Ok(Some(processo)) => processo,
        Ok(None) => {
            return documento_arvore::responder(metodo, alvo, banco, origem, cenario);
        }
        Err(_) => return Resposta::nova(Estado::DadosInsuficientes),
    };
    let documento = match documento_arvore::identidade_documental(alvo, true) {
        Ok(documento) => documento,
        Err(estado) => return Resposta::nova(estado),
    };
    // A ausência de uma seleção não equivale a duas seleções iguais.
    // Use o validador existente antes de projetar a árvore inteira.
    let protocolo = match crate::documento_versoes::parametro(alvo, "id_protocolo") {
        Ok(protocolo) => protocolo,
        Err(estado) => return Resposta::nova(estado),
    };
    // Campos distintos não podem escolher silenciosamente o primeiro,
    // mesmo quando a árvore é composta com um PDF registrado no SQLite.
    if documento.is_some() && protocolo.is_some() && documento != protocolo {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let selecionado = documento.or(protocolo);
    let original =
        selecionado.map(|_| documento_arvore::responder(metodo, alvo, banco, origem, cenario));
    let Ok(internos) = interno::documentos(banco, origem, cenario, id_processo) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let Ok(externos) = externo::documentos(banco, origem, cenario, id_processo) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let cadastrado = selecionado.is_some_and(|id| {
        internos.iter().any(|doc| doc.id.to_string() == id)
            || externos.iter().any(|doc| doc.id_publico() == id)
    });
    if original
        .as_ref()
        .is_some_and(|resposta| resposta.estado != Estado::Ok && !cadastrado)
    {
        // O leitor de versões não conhece PDFs externos. Quando o mesmo
        // SQLite comprova que o PDF pertence a OUTRO processo, recusar
        // a identidade cruzada em vez de cair no 503 da rota de versões.
        // Sem registro do PDF, conservar 503: desconhecido não é ausente.
        if let Some(id) = selecionado {
            match externo::processo_do_documento_publico(banco, origem, cenario, id) {
                Ok(Some(proprietario)) if proprietario != id_processo => {
                    return Resposta::nova(Estado::NaoEncontrado);
                }
                Err(_) => return Resposta::nova(Estado::DadosInsuficientes),
                _ => {}
            }
        }
        return original.expect("resposta presente");
    }

    // A navegação de tramitação já contém versões e internos com seus links.
    // Sem snapshot de navegação, reutilizamos sua projeção de nós, sem
    // duplicar identidades e sem descartar versões anteriores ao PDF.
    // Ao selecionar o PDF, preserve também a barra e a situação da raiz
    // já publicadas pela navegação de tramitação para o mesmo processo.
    let alvo_sem_selecao = selecionado.map(|_| {
        let caminho = alvo.split_once('?').map_or(alvo, |(caminho, _)| caminho);
        format!("{caminho}?acao=procedimento_visualizar&id_procedimento={id_processo}")
    });
    let base = crate::processo_envio::navegacao(
        metodo,
        alvo_sem_selecao.as_deref().unwrap_or(alvo),
        banco,
        origem,
        cenario,
    );
    if base.as_ref().is_some_and(|r| r.estado != Estado::Ok) {
        return base.expect("resposta presente");
    }
    let tem_nos = base.is_some();
    let mut pagina = base.map_or_else(|| raiz(id_processo, &processo.nup), |r| r.corpo);
    // O índice pertence à projeção do estado do SQLite, não à sintaxe do
    // JavaScript recém-renderizado. Pastas e processos anexados também
    // ocupam índices; o gerador da navegação já conhece todos eles.
    let (mut novos, inicio) = if tem_nos {
        match crate::processo_envio::nos_e_proximo_indice(banco, origem, cenario, id_processo) {
            Ok((_, proximo)) => (String::new(), proximo),
            Err(estado) => return Resposta::nova(estado),
        }
    } else {
        match documento_arvore::nos_com_proximo_indice(banco, origem, cenario, id_processo) {
            Ok(nos) => nos,
            Err(estado) => return Resposta::nova(estado),
        }
    };
    if tem_nos {
        let pdf_observado =
            crate::processo_exportacao::pdf_integral_oferecido(banco, origem, cenario, id_processo);
        projetar_links_exportacao(
            &mut pagina,
            id_processo,
            inicio,
            externos.len(),
            pdf_observado,
        );
    }
    for (deslocamento, documento) in externos.into_iter().enumerate() {
        // Espaço numérico separado: rowids internos e externos são independentes.
        let id = documento.id_publico();
        let mover = match crate::documento_mover::link(banco, origem, cenario, &id, id_processo) {
            Ok(link) => link,
            Err(estado) => return Resposta::nova(estado),
        };
        novos.push_str(&no_documento(
            inicio + deslocamento,
            &id,
            id_processo,
            &documento.id.to_string(),
            &documento.nome,
            &documento.tipo,
            &documento.numero_sei,
            &mover,
        ));
    }
    let Some(posicao) = pagina.find("</script>") else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    pagina.insert_str(posicao, &novos);
    Resposta::html(pagina)
}
