//! Consulta paginada dos destinos que a lupa publica para envio e assinatura.
use super::consulta::{Filtros, consulta_filtrada};
use super::{FalhaDaLupa, TransporteLupa, destino, destino_do_botao, obter};
use crate::acao_do_sei::AcaoDoSei;
use crate::indice_local::{UnidadeGuardada, chave_da_unidade};
use crate::instalacao::Instalacao;
use crate::tela_html::HtmlServido;
use crate::transporte::decodificar_resposta;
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

pub(crate) fn ler_destinos<T: TransporteLupa>(
    transporte: &mut T,
    controle_url: &str,
    origem: &str,
    cookie: &str,
    busca: &BuscaDeDestinos<'_>,
) -> Result<DestinosDaLupa, FalhaDaLupa> {
    let pagina_pedida = busca
        .pagina
        .checked_sub(1)
        .ok_or(FalhaDaLupa::Tela(ErroLupa::PaginaInvalida))?;
    let instalacao = Instalacao::interpretar(origem).ok_or(FalhaDaLupa::LinkForaDaInstalacao)?;
    let (acao_lista, acao_novo, acao_lupa) = busca.para.acoes();
    let mut requisicoes = 0;
    let (controle, _) = obter(transporte, controle_url, cookie, origem, &mut requisicoes)?;
    if let Some(esperada) = busca.unidade_esperada {
        let ativa = crate::controle_reconhecido::unidade_do_controle(&controle)
            .map_err(|_| FalhaDaLupa::UnidadeDoControleNaoReconhecida)?;
        if esperada != ativa {
            return Err(FalhaDaLupa::UnidadeDoControleDiferente);
        }
    }
    let lista = destino(&controle, controle_url, origem, acao_lista)?;
    let (listagem, _) = obter(transporte, &lista, cookie, origem, &mut requisicoes)?;
    let novo = destino_do_botao(&listagem, &lista, origem, "btnNovo", acao_novo)?;
    let (cadastro, _) = obter(transporte, &novo, cookie, origem, &mut requisicoes)?;
    let lupa = destino(&cadastro, &novo, origem, acao_lupa)?;
    let (html, mime) = obter(transporte, &lupa, cookie, origem, &mut requisicoes)?;
    let iniciais = filtros_da_tela(&html)?;
    let codigo = codigo_do_orgao(&iniciais.orgaos, busca.orgao)?;
    let post = consulta_filtrada(
        &instalacao,
        &lupa,
        &html,
        &mime,
        acao_lupa,
        Filtros {
            orgao: codigo,
            sigla: busca.sigla,
            descricao: busca.descricao,
            pagina: pagina_pedida,
        },
    )?;
    let resposta = transporte
        .post(post, cookie)
        .map_err(FalhaDaLupa::Transporte)?;
    requisicoes += 1;
    let html = decodificar_resposta(resposta.resposta).map_err(FalhaDaLupa::Transporte)?;
    let filtros = filtros_da_tela(&html)?;
    if filtros.orgao_selecionado != codigo
        || filtros.sigla != busca.sigla
        || filtros.descricao != busca.descricao
    {
        return Err(FalhaDaLupa::FormularioInesperado);
    }
    let pagina = ler_pagina(&html).map_err(FalhaDaLupa::Tela)?;
    conferir_pagina(&pagina, pagina_pedida)?;
    Ok(DestinosDaLupa {
        unidades: pagina.unidades,
        total: pagina.total,
        pagina: busca.pagina,
        paginas: pagina.paginas,
        orgaos: iniciais
            .orgaos
            .into_iter()
            .filter(|orgao| !orgao.codigo.is_empty() && orgao.codigo != "null")
            .map(|orgao| orgao.rotulo)
            .collect(),
        requisicoes,
    })
}

#[cfg(test)]
mod acervo;
