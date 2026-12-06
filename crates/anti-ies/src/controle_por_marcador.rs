//! Visão por marcadores e retorno ao filtro anterior na bancada.
mod formulario;

use crate::{Estado, Resposta, escapar, protocolo_sintetico::INFRA_HASH};
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::instalacao::Instalacao;
use iesei::observacao::{FaixaObservada, TabelaObservada};
use rusqlite::{Connection, OptionalExtension, params};
use std::fmt::Write as _;

const ORIGEM: &str = "https://sei.test/sei";

#[derive(Clone, Copy)]
struct Escopo<'a> {
    origem: &'a str,
    cenario: &'a str,
    unidade: &'a str,
}

struct Item {
    id: String,
    nome: String,
    ativo: bool,
}

fn listar_itens(banco: &Connection, escopo: Escopo<'_>) -> Option<Vec<Item>> {
    let existe: bool = banco
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sim_caixa_marcador_escopo
             WHERE origem=?1 AND cenario=?2 AND unidade=?3)",
            params![escopo.origem, escopo.cenario, escopo.unidade],
            |r| r.get(0),
        )
        .ok()?;
    if !existe {
        return None;
    }
    let mut stmt = banco
        .prepare(
            "SELECT id_marcador,nome,ativo FROM sim_caixa_marcador_item
             WHERE origem=?1 AND cenario=?2 AND unidade=?3 ORDER BY id_marcador",
        )
        .ok()?;
    stmt.query_map(
        params![escopo.origem, escopo.cenario, escopo.unidade],
        |r| {
            Ok(Item {
                id: r.get(0)?,
                nome: r.get(1)?,
                ativo: r.get(2)?,
            })
        },
    )
    .ok()?
    .collect::<rusqlite::Result<Vec<_>>>()
    .ok()
}

const CAMPO: &str = "hdnIdMarcador110000001";
const CONTROLE: &str = "controlador.php?acao=procedimento_controlar";
const TAMANHO_PAGINA: usize = 10;

#[derive(Clone, Copy, Default)]
struct Paginas {
    recebidos: usize,
    gerados: usize,
}

struct Caixa {
    controle: ControleResumido,
    recebidos: Vec<Vec<String>>,
    gerados: Vec<Vec<String>>,
}

fn ids_de_marcadores(
    banco: &Connection,
    escopo: Escopo<'_>,
    categoria: &str,
    tabela: &TabelaObservada<Linha>,
) -> Option<Vec<Vec<String>>> {
    if tabela.total_declarado != Some(tabela.linhas.len()) {
        return None;
    }
    let mut stmt = banco
        .prepare(
            "SELECT id_marcador,id_processo FROM sim_caixa_marcador_processo
             WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND categoria=?4",
        )
        .ok()?;
    let membros = stmt
        .query_map(
            params![escopo.origem, escopo.cenario, escopo.unidade, categoria],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
        )
        .ok()?;
    let mut vinculos = vec![Vec::new(); tabela.linhas.len()];
    for membro in membros {
        let (marcador, processo) = membro.ok()?;
        let mut posicoes = tabela
            .linhas
            .iter()
            .enumerate()
            .filter(|(_, linha)| linha.id == processo);
        let (posicao, _) = posicoes.next()?;
        if posicoes.next().is_some() {
            return None;
        }
        vinculos[posicao].push(marcador);
    }
    Some(vinculos)
}

impl Caixa {
    fn total(&self, id: &str) -> usize {
        self.recebidos
            .iter()
            .chain(&self.gerados)
            .filter(|ids| ids.iter().any(|marcador| marcador == id))
            .count()
    }

    fn filtrar(&self, id: &str, paginas: Paginas) -> Option<ControleResumido> {
        let tabela = |origem: &TabelaObservada<Linha>, vinculos: &[Vec<String>], pagina: usize| {
            let total = vinculos
                .iter()
                .filter(|ids| ids.iter().any(|marcador| marcador == id))
                .count();
            if pagina >= total.div_ceil(TAMANHO_PAGINA).max(1) {
                return None;
            }
            let inicio = pagina.checked_mul(TAMANHO_PAGINA)?;
            let linhas: Vec<_> = origem
                .linhas
                .iter()
                .zip(vinculos)
                .filter(|(_, ids)| ids.iter().any(|marcador| marcador == id))
                .skip(inicio)
                .take(TAMANHO_PAGINA)
                .map(|(linha, _)| linha.clone())
                .collect();
            let faixa = FaixaObservada::nova(inicio + 1, inicio + linhas.len());
            TabelaObservada::nova(Some(total), faixa, linhas).ok()
        };
        Some(ControleResumido {
            recebidos: tabela(&self.controle.recebidos, &self.recebidos, paginas.recebidos)?,
            gerados: tabela(&self.controle.gerados, &self.gerados, paginas.gerados)?,
            ..self.controle.clone()
        })
    }
}

fn visao_marcadores(caixa: &Caixa, itens: &[Item]) -> String {
    let mut html = String::from(
        "<table id='tblMarcadores'><tr><th>Processos</th><th colspan='2'>Marcador</th></tr>",
    );
    for item in itens {
        let id = &item.id;
        let quantidade = caixa.total(id);
        let estado = if item.ativo { "" } else { " - DESATIVADO" };
        let _ = write!(
            html,
            "<tr><td><a onclick=\"filtrarMarcador('{id}')\">{quantidade}</a></td>\
             <td><img alt=''></td><td>{}{estado}</td></tr>",
            escapar(&item.nome)
        );
    }
    html.push_str("</table>");
    html
}

fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    escopo: Escopo<'_>,
    estado: (ControleResumido, &str),
) -> Result<Resposta, Estado> {
    let (controle, anterior) = estado;
    let insuficiente = Estado::DadosInsuficientes;
    let caixa = Caixa {
        recebidos: ids_de_marcadores(banco, escopo, "recebidos", &controle.recebidos)
            .ok_or(insuficiente)?,
        gerados: ids_de_marcadores(banco, escopo, "gerados", &controle.gerados)
            .ok_or(insuficiente)?,
        controle,
    };
    let itens = listar_itens(banco, escopo).ok_or(insuficiente)?;
    let mut modos = alvo
        .split_once('?')
        .into_iter()
        .flat_map(|(_, consulta)| consulta.split('&'))
        .filter_map(|par| par.strip_prefix("tipo_filtro="));
    let modo = modos.next();
    if modos.next().is_some() {
        return Err(Estado::RequisicaoInvalida);
    }
    let modo_marcadores = modo == Some("M");
    let (id, paginas) = match metodo {
        "GET" => (anterior, Paginas::default()),
        "POST" => {
            let campos = crate::processo_envio::pares(corpo).ok_or(Estado::RequisicaoInvalida)?;
            let id = crate::processo_envio::campo_unico(&campos, CAMPO)
                .filter(|id| id.is_empty() == modo_marcadores)
                .ok_or(Estado::RequisicaoInvalida)?;
            let paginas = if modo == Some("") {
                if id != anterior {
                    return Err(Estado::RequisicaoInvalida);
                }
                let indice = |campo| {
                    crate::processo_envio::campo_unico(&campos, campo)?
                        .parse()
                        .ok()
                };
                Paginas {
                    recebidos: indice("hdnRecebidosPaginaAtual")
                        .ok_or(Estado::RequisicaoInvalida)?,
                    gerados: indice("hdnGeradosPaginaAtual").ok_or(Estado::RequisicaoInvalida)?,
                }
            } else {
                Paginas::default()
            };
            (id, paginas)
        }
        _ => return Err(Estado::MetodoNaoPermitido),
    };
    let marcador = if id.is_empty() {
        None
    } else {
        Some(
            itens
                .iter()
                .find(|item| item.id == id)
                .ok_or(Estado::NaoEncontrado)?,
        )
    };
    let filtrado = if !modo_marcadores && marcador.is_some() {
        Some(caixa.filtrar(id, paginas).ok_or(insuficiente)?)
    } else {
        None
    };
    let mut html = if modo_marcadores {
        format!(
            "<html><body><a id='lnkInfraUnidade'>{}</a>{}</body></html>",
            escapar(escopo.unidade),
            visao_marcadores(&caixa, &itens)
        )
    } else {
        crate::controle_resumido::controle_html(
            filtrado.as_ref().unwrap_or(&caixa.controle),
            &caixa.controle,
            banco,
            instalacao,
            escopo.cenario,
        )
        .ok_or(insuficiente)?
        .replacen("<input id='hdnTipoVisualizacao' value='R'>", "", 1)
    };
    let mut extras = formulario::html(
        id,
        modo_marcadores.then_some(itens.as_slice()),
        filtrado.as_ref(),
        paginas,
    );
    if !modo_marcadores && let Some(marcador) = marcador {
        let _ = write!(
            extras,
            "<div id='divFiltroMarcador'><p>{}</p></div>",
            escapar(&marcador.nome)
        );
    }
    html = html.replacen("</body>", &format!("{extras}</body>"), 1);
    if metodo == "POST" {
        let atualizadas = banco
            .execute(
                "UPDATE sim_filtro_caixa_marcador SET id_marcador=?4
             WHERE origem=?1 AND cenario=?2 AND unidade=?3",
                params![escopo.origem, escopo.cenario, escopo.unidade, id],
            )
            .map_err(|_| insuficiente)?;
        if atualizadas != 1 {
            return Err(insuficiente);
        }
    }
    Ok(Resposta::html(html))
}

pub(crate) fn atender(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Option<Resposta> {
    if instalacao.url_base() != ORIGEM {
        return None;
    }
    let controle = banco_cassettes::ler(banco, instalacao, cenario).ok()??;
    let unidade = controle.unidade.clone();
    let escopo = Escopo {
        origem: ORIGEM,
        cenario,
        unidade: unidade.as_str(),
    };
    let anterior = banco
        .query_row(
            "SELECT id_marcador FROM sim_filtro_caixa_marcador
         WHERE origem=?1 AND cenario=?2 AND unidade=?3",
            params![escopo.origem, escopo.cenario, escopo.unidade],
            |linha| linha.get::<_, String>(0),
        )
        .optional()
        .ok()??;
    Some(
        responder(
            metodo,
            alvo,
            corpo,
            banco,
            instalacao,
            escopo,
            (controle, &anterior),
        )
        .unwrap_or_else(Resposta::nova),
    )
}
