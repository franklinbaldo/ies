//! Consulta paginada dos destinos que a lupa publica para envio e assinatura.
use super::consulta::{Filtros, consulta_filtrada};
use super::{
    FalhaDaLupa, TransporteLupa, destino, destino_do_botao, obter, url_publicada_autorizada,
};
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::id_decimal;
use crate::indice_local::{UnidadeGuardada, chave_da_unidade};
use crate::instalacao::Instalacao;
use crate::tela_html::HtmlServido;
use crate::transporte::envio_post::decodificar_tela_get;
use crate::transporte::{FalhaTransporte, decodificar_resposta};
use crate::unidade_lupa::{ErroLupa, PaginaDaLupa, campo_unico, ler_pagina, texto_da_tag};

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub(crate) enum ParaDestino {
    Envio,
    Bloco,
}

impl ParaDestino {
    fn acoes(self) -> (AcaoDoSei, AcaoDoSei, AcaoDoSei) {
        use AcaoDoSei as A;
        match self {
            Self::Envio => (
                A::GrupoUnidadeListar,
                A::GrupoUnidadeCadastrar,
                A::UnidadeSelecionarEnvioProcesso,
            ),
            Self::Bloco => (
                A::BlocoAssinaturaListar,
                A::BlocoAssinaturaCadastrar,
                A::UnidadeSelecionarOutras,
            ),
        }
    }
}

pub(crate) struct BuscaDeDestinos<'a> {
    pub(crate) para: ParaDestino,
    pub(crate) orgao: &'a str,
    pub(crate) sigla: &'a str,
    pub(crate) descricao: &'a str,
    pub(crate) pagina: usize,
    pub(crate) unidade_esperada: Option<&'a str>,
}

pub(crate) struct DestinosDaLupa {
    pub(crate) unidades: Vec<UnidadeGuardada>,
    pub(crate) total: usize,
    pub(crate) pagina: usize,
    pub(crate) paginas: usize,
    pub(crate) orgaos: Vec<String>,
    pub(crate) requisicoes: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct TodosDestinosDaLupa {
    pub(crate) unidades: Vec<UnidadeGuardada>,
    pub(crate) total: usize,
    pub(crate) paginas: usize,
    pub(crate) orgaos: Vec<String>,
    pub(crate) requisicoes: usize,
}

struct Orgao {
    codigo: String,
    rotulo: String,
}

struct FiltrosDaTela {
    orgaos: Vec<Orgao>,
    orgao_selecionado: String,
    sigla: String,
    descricao: String,
}

fn filtros_da_tela(html: &HtmlServido) -> Result<FiltrosDaTela, FalhaDaLupa> {
    let dom = crate::tela_html::arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, "frmUnidadeLista")
        .map_err(FalhaDaLupa::FormularioAusente)?;
    let seletores: Vec<_> = form
        .elementos("select")
        .filter(|tag| tag.atributo("name") == Some("selOrgaoUnidade"))
        .collect();
    let [seletor] = seletores.as_slice() else {
        return Err(FalhaDaLupa::FormularioInesperado);
    };
    let mut orgaos = Vec::new();
    let mut selecionado = None;
    for opcao in seletor.elementos("option") {
        let codigo = opcao
            .atributo("value")
            .ok_or(FalhaDaLupa::FormularioInesperado)?;
        if opcao.presente("selected") && selecionado.replace(codigo.to_owned()).is_some() {
            return Err(FalhaDaLupa::FormularioInesperado);
        }
        orgaos.push(Orgao {
            codigo: codigo.to_owned(),
            rotulo: texto_da_tag(opcao),
        });
    }
    let primeiro = orgaos.first().ok_or(FalhaDaLupa::FormularioInesperado)?;
    Ok(FiltrosDaTela {
        orgao_selecionado: selecionado.unwrap_or_else(|| primeiro.codigo.clone()),
        orgaos,
        sigla: campo_unico(form, "txtSiglaUnidade").map_err(FalhaDaLupa::Tela)?,
        descricao: campo_unico(form, "txtDescricaoUnidade").map_err(FalhaDaLupa::Tela)?,
    })
}

fn codigo_do_orgao<'a>(orgaos: &'a [Orgao], pedido: &str) -> Result<&'a str, FalhaDaLupa> {
    let pedido = chave_da_unidade(pedido.trim());
    if pedido.is_empty() || pedido == "todos" {
        return Ok("");
    }
    let mut achados = orgaos.iter().filter(|orgao| {
        !orgao.codigo.is_empty()
            && orgao.codigo != "null"
            && chave_da_unidade(&orgao.rotulo) == pedido
    });
    let unico = achados.next().ok_or(FalhaDaLupa::OrgaoNaoOferecido)?;
    if achados.next().is_some() {
        return Err(FalhaDaLupa::OrgaoNaoOferecido);
    }
    Ok(&unico.codigo)
}

fn conferir_pagina(pagina: &PaginaDaLupa, pedida: usize) -> Result<(), FalhaDaLupa> {
    let distintos: std::collections::HashSet<_> = pagina.unidades.iter().map(|u| &u.id).collect();
    if pagina.pagina != pedida
        || distintos.len() != pagina.unidades.len()
        || (pagina.paginas == 1 && pagina.total != pagina.unidades.len())
        || (pagina.total > 0 && pagina.unidades.is_empty())
    {
        return Err(FalhaDaLupa::Tela(ErroLupa::PaginasDivergentes));
    }
    Ok(())
}

fn escopo_da_lupa(
    tela: &HtmlServido,
    url: &str,
    instalacao: &Instalacao,
    acao: AcaoDoSei,
    unidade: &str,
) -> Option<()> {
    let dom = crate::tela_html::arvore(tela);
    if !crate::controle_contexto::unidade_publicada_compativel(&dom, unidade).ok()? {
        return None;
    }
    let form = crate::formulario_web::localizar_formulario(&dom, "frmUnidadeLista").ok()?;
    let action = form.atributo("action")?;
    let atual = crate::bloco::resolver_link(instalacao, url, action, acao, None).ok()?;
    mesmo_escopo(url, &atual).then_some(())
}

fn mesmo_escopo(url: &str, outra: &str) -> bool {
    ["infra_unidade_atual", "infra_sistema"]
        .into_iter()
        .all(|campo| {
            id_decimal(url, campo).is_ok_and(|esperado| id_decimal(outra, campo) == Ok(esperado))
        })
}

struct PaginaLida {
    instalacao: Instalacao,
    acao_lupa: AcaoDoSei,
    unidade_indexada: Option<String>,
    url: String,
    html: HtmlServido,
    mime: String,
    pagina: crate::unidade_lupa::PaginaDaLupa,
    codigo: String,
    orgaos: Vec<String>,
    requisicoes: usize,
}

pub(crate) fn ler_destinos<T: TransporteLupa>(
    transporte: &mut T,
    controle_url: &str,
    origem: &str,
    cookie: &str,
    busca: &BuscaDeDestinos<'_>,
    colheita: &Colheita<'_>,
) -> Result<DestinosDaLupa, FalhaDaLupa> {
    let pagina_pedida = busca
        .pagina
        .checked_sub(1)
        .ok_or(FalhaDaLupa::Tela(ErroLupa::PaginaInvalida))?;
    let lida = ler_uma_pagina(
        transporte,
        controle_url,
        origem,
        cookie,
        busca,
        colheita,
        pagina_pedida,
    )?;
    Ok(DestinosDaLupa {
        unidades: lida.pagina.unidades,
        total: lida.pagina.total,
        pagina: busca.pagina,
        paginas: lida.pagina.paginas,
        orgaos: lida.orgaos,
        requisicoes: lida.requisicoes,
    })
}

pub(crate) fn ler_todos_destinos<T: TransporteLupa>(
    transporte: &mut T,
    controle_url: &str,
    origem: &str,
    cookie: &str,
    busca: &BuscaDeDestinos<'_>,
    colheita: &Colheita<'_>,
) -> Result<TodosDestinosDaLupa, FalhaDaLupa> {
    let mut atual = ler_uma_pagina(transporte, controle_url, origem, cookie, busca, colheita, 0)?;
    let total = atual.pagina.total;
    let paginas = atual.pagina.paginas;
    let mut lidas = Vec::with_capacity(paginas);
    lidas.push(atual.pagina);
    for indice in 1..paginas {
        if indice >= 10_000 {
            return Err(FalhaDaLupa::ExcessoDePaginas);
        }
        let post = consulta_filtrada(
            &atual.instalacao,
            &atual.url,
            &atual.html,
            &atual.mime,
            atual.acao_lupa,
            Filtros {
                orgao: &atual.codigo,
                sigla: busca.sigla,
                descricao: busca.descricao,
                pagina: indice,
            },
        )?;
        let proxima_url = post.url().to_owned();
        let resposta = transporte
            .post(post, cookie)
            .map_err(FalhaDaLupa::Transporte)?;
        atual.requisicoes += 1;
        let proximo_mime = resposta.resposta.mime.clone();
        let proximo_html =
            decodificar_resposta(resposta.resposta).map_err(FalhaDaLupa::Transporte)?;
        if let Some(unidade) = &atual.unidade_indexada
            && escopo_da_lupa(
                &proximo_html,
                &proxima_url,
                &atual.instalacao,
                atual.acao_lupa,
                unidade,
            )
            .is_none()
        {
            colheita.esquecer_link_lido(atual.acao_lupa, unidade, &atual.url);
            return Err(FalhaDaLupa::FormularioInesperado);
        }
        let filtros = filtros_da_tela(&proximo_html)?;
        if filtros.orgao_selecionado != atual.codigo
            || filtros.sigla != busca.sigla
            || filtros.descricao != busca.descricao
        {
            return Err(FalhaDaLupa::FormularioInesperado);
        }
        let lida = ler_pagina(&proximo_html).map_err(FalhaDaLupa::Tela)?;
        conferir_pagina(&lida, indice)?;
        if lida.total != total || lida.paginas != paginas {
            return Err(FalhaDaLupa::Tela(ErroLupa::PaginasDivergentes));
        }
        lidas.push(lida);
        atual.url = proxima_url;
        atual.html = proximo_html;
        atual.mime = proximo_mime;
    }
    let unidades = crate::unidade_lupa::reunir_paginas(lidas).map_err(FalhaDaLupa::Tela)?;
    Ok(TodosDestinosDaLupa {
        unidades,
        total,
        paginas,
        orgaos: atual.orgaos,
        requisicoes: atual.requisicoes,
    })
}

fn ler_uma_pagina<T: TransporteLupa>(
    transporte: &mut T,
    controle_url: &str,
    origem: &str,
    cookie: &str,
    busca: &BuscaDeDestinos<'_>,
    colheita: &Colheita<'_>,
    pagina_pedida: usize,
) -> Result<PaginaLida, FalhaDaLupa> {
    let instalacao = Instalacao::interpretar(origem).ok_or(FalhaDaLupa::LinkForaDaInstalacao)?;
    let (acao_lista, acao_novo, acao_lupa) = busca.para.acoes();
    let mut requisicoes = 0;
    let guardada = colheita
        .tentar_lista(
            acao_lupa,
            busca.unidade_esperada,
            |url| {
                if !url_publicada_autorizada(url, origem, acao_lupa) {
                    return Err(FalhaTransporte::OrigemNaoAutorizada);
                }
                requisicoes += 1;
                let resposta = transporte.get(url, cookie)?;
                let (html, mime) = decodificar_tela_get(&instalacao, url, resposta.resposta)?;
                Ok((url.to_owned(), html, mime))
            },
            |tela, unidade| {
                escopo_da_lupa(&tela.1, &tela.0, &instalacao, acao_lupa, unidade)?;
                Some(tela)
            },
        )
        .map_err(FalhaDaLupa::Transporte)?;
    let (unidade_indexada, escopo_confirmado, (mut lupa, mut html, mut mime)) =
        if let Some((unidade, tela)) = guardada {
            (Some(unidade), true, tela)
        } else {
            let (controle, mime_controle) =
                obter(transporte, controle_url, cookie, origem, &mut requisicoes)?;
            let ativa = crate::controle_reconhecido::unidade_do_controle(&controle).ok();
            if let Some(esperada) = busca.unidade_esperada {
                let nome = ativa
                    .as_deref()
                    .ok_or(FalhaDaLupa::UnidadeDoControleNaoReconhecida)?;
                if esperada != nome {
                    return Err(FalhaDaLupa::UnidadeDoControleDiferente);
                }
            }
            colheita.colher(&controle, Some(&mime_controle));
            let lista = destino(&controle, controle_url, origem, acao_lista)?;
            let (listagem, _) = obter(transporte, &lista, cookie, origem, &mut requisicoes)?;
            let novo = destino_do_botao(&listagem, &lista, origem, "btnNovo", acao_novo)?;
            let (cadastro, _) = obter(transporte, &novo, cookie, origem, &mut requisicoes)?;
            let lupa = destino(&cadastro, &novo, origem, acao_lupa)?;
            let (html, mime) = obter(transporte, &lupa, cookie, origem, &mut requisicoes)?;
            let escopo_confirmado = ativa.is_some_and(|unidade| {
                let confirmado = mesmo_escopo(controle_url, &lupa)
                    && escopo_da_lupa(&html, &lupa, &instalacao, acao_lupa, &unidade).is_some();
                if confirmado {
                    colheita.guardar_menu_contextual(acao_lupa, &lupa, &unidade);
                }
                confirmado
            });
            (None, escopo_confirmado, (lupa, html, mime))
        };
    let iniciais = filtros_da_tela(&html)?;
    let codigo = codigo_do_orgao(&iniciais.orgaos, busca.orgao)?.to_owned();
    let orgaos: Vec<String> = iniciais
        .orgaos
        .iter()
        .filter(|orgao| !orgao.codigo.is_empty() && orgao.codigo != "null")
        .map(|orgao| orgao.rotulo.clone())
        .collect();
    let confere_filtros = |filtros: &FiltrosDaTela| {
        filtros.orgao_selecionado == codigo
            && filtros.sigla == busca.sigla
            && filtros.descricao == busca.descricao
    };
    let publicada = (escopo_confirmado && confere_filtros(&iniciais))
        .then(|| ler_pagina(&html).ok())
        .flatten()
        .filter(|pagina| conferir_pagina(pagina, pagina_pedida).is_ok());
    let pagina = if let Some(pagina) = publicada {
        pagina
    } else {
        let post = consulta_filtrada(
            &instalacao,
            &lupa,
            &html,
            &mime,
            acao_lupa,
            Filtros {
                orgao: &codigo,
                sigla: busca.sigla,
                descricao: busca.descricao,
                pagina: pagina_pedida,
            },
        )?;
        let nova_url = post.url().to_owned();
        let resposta = transporte
            .post(post, cookie)
            .map_err(FalhaDaLupa::Transporte)?;
        requisicoes += 1;
        let novo_mime = resposta.resposta.mime.clone();
        let novo_html = decodificar_resposta(resposta.resposta).map_err(FalhaDaLupa::Transporte)?;
        if let Some(unidade) = &unidade_indexada
            && escopo_da_lupa(&novo_html, &nova_url, &instalacao, acao_lupa, unidade).is_none()
        {
            colheita.esquecer_link_lido(acao_lupa, unidade, &lupa);
            return Err(FalhaDaLupa::FormularioInesperado);
        }
        if !confere_filtros(&filtros_da_tela(&novo_html)?) {
            return Err(FalhaDaLupa::FormularioInesperado);
        }
        let pagina = ler_pagina(&novo_html).map_err(FalhaDaLupa::Tela)?;
        conferir_pagina(&pagina, pagina_pedida)?;
        lupa = nova_url;
        html = novo_html;
        mime = novo_mime;
        pagina
    };
    Ok(PaginaLida {
        instalacao,
        acao_lupa,
        unidade_indexada,
        url: lupa,
        html,
        mime,
        pagina,
        codigo,
        orgaos,
        requisicoes,
    })
}

#[cfg(test)]
mod acervo;
