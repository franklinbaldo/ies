//! Autocompletes publicados no mesmo formulário da pesquisa.
use super::avancados::{OpcoesAvancadas, PapelDoContato};
use super::erro_busca::ErroBuscaDeProcesso;
use super::filtros::{ErroFiltro, FiltrosDaPesquisa};
use crate::acao_do_sei::AcaoAjaxDoSei;
use crate::formulario_web::{ConsultaAjax, EfeitoAvaliado, TelaServida, localizar_formulario};
use crate::instalacao::Instalacao;
use crate::tela_html::{Elemento, HtmlServido, arvore, javascript::url_de_autocomplete};
use crate::transporte::{contagem::ContagemDeRequisicoes, sessao::CookieDaSessao};
use crate::visao_do_controle::EnvioDoControle;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Campo {
    nome: &'static str,
    visivel: &'static str,
    oculto: &'static str,
    objeto: &'static str,
    acao: AcaoAjaxDoSei,
}

const ASSUNTO: Campo = Campo {
    nome: "assunto",
    visivel: "txtAssunto",
    oculto: "hdnIdAssunto",
    objeto: "objAutoCompletarAssuntoRI1223",
    acao: AcaoAjaxDoSei::AssuntoAutoCompletarRi1223,
};
const ASSINANTE: Campo = Campo {
    nome: "assinante",
    visivel: "txtAssinante",
    oculto: "hdnIdAssinante",
    objeto: "objAutoCompletarUsuario",
    acao: AcaoAjaxDoSei::ContatoAutoCompletarUsuarioPesquisa,
};
const CONTATO: Campo = Campo {
    nome: "contato",
    visivel: "txtContato",
    oculto: "hdnIdContato",
    objeto: "objAutoCompletarInteressadoRI1225",
    acao: AcaoAjaxDoSei::ContatoAutoCompletarPesquisa,
};
const UNIDADE: Campo = Campo {
    nome: "unidade-geradora",
    visivel: "txtUnidade",
    oculto: "hdnIdUnidade",
    objeto: "objAutoCompletarUnidade",
    acao: AcaoAjaxDoSei::UnidadeAutoCompletarTodas,
};
const GERADOR: Campo = Campo {
    nome: "gerador",
    visivel: "txtUsuarioGerador1",
    oculto: "hdnIdUsuarioGerador1",
    objeto: "objAutoCompletarUsuarioGerador1",
    acao: AcaoAjaxDoSei::UsuarioAutoCompletarSigla,
};
const GERADORES: [Campo; 3] = [
    GERADOR,
    Campo {
        visivel: "txtUsuarioGerador2",
        oculto: "hdnIdUsuarioGerador2",
        objeto: "objAutoCompletarUsuarioGerador2",
        ..GERADOR
    },
    Campo {
        visivel: "txtUsuarioGerador3",
        oculto: "hdnIdUsuarioGerador3",
        objeto: "objAutoCompletarUsuarioGerador3",
        ..GERADOR
    },
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Selecao {
    campo: Campo,
    id: String,
    rotulo: String,
}

#[derive(Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct SelecaoGuardada {
    campo: String,
    id: String,
    rotulo: String,
}

impl Selecao {
    pub(crate) fn guardar(&self) -> SelecaoGuardada {
        SelecaoGuardada {
            campo: self.campo.oculto.to_owned(),
            id: self.id.clone(),
            rotulo: self.rotulo.clone(),
        }
    }
}

impl SelecaoGuardada {
    pub(crate) fn restaurar(&self) -> Option<Selecao> {
        let campo = match self.campo.as_str() {
            "hdnIdAssunto" => ASSUNTO,
            "hdnIdAssinante" => ASSINANTE,
            "hdnIdContato" => CONTATO,
            "hdnIdUnidade" => UNIDADE,
            "hdnIdUsuarioGerador1" => GERADORES[0],
            "hdnIdUsuarioGerador2" => GERADORES[1],
            "hdnIdUsuarioGerador3" => GERADORES[2],
            _ => return None,
        };
        (!self.id.is_empty() && !self.rotulo.is_empty()).then(|| Selecao {
            campo,
            id: self.id.clone(),
            rotulo: self.rotulo.clone(),
        })
    }
}

impl Selecao {
    pub(super) fn oculto(&self) -> &'static str {
        self.campo.oculto
    }
}

fn papeis_pedidos(opcoes: Option<&OpcoesAvancadas>) -> &[PapelDoContato] {
    opcoes
        .map(|o| o.papel_contato.as_slice())
        .filter(|p| !p.is_empty())
        .unwrap_or(&PapelDoContato::TODOS)
}

pub(super) fn contato_selecionado(
    selecoes: &[Selecao],
    opcoes: Option<&OpcoesAvancadas>,
) -> Option<super::fluxo::ContatoSelecionado> {
    let selecao = selecoes.iter().find(|s| s.campo == CONTATO)?;
    let pedidos = papeis_pedidos(opcoes);
    let papeis = PapelDoContato::TODOS
        .into_iter()
        .filter(|papel| pedidos.contains(papel))
        .map(|papel| match papel {
            PapelDoContato::Interessado => "interessado",
            PapelDoContato::Remetente => "remetente",
            PapelDoContato::Destinatario => "destinatario",
        })
        .collect();
    Some(super::fluxo::ContatoSelecionado {
        id: selecao.id.clone(),
        rotulo: selecao.rotulo.clone(),
        papeis,
    })
}

fn campos_do_formulario<'a>(
    tags: &[Elemento<'a>],
    campo: Campo,
) -> Result<(Elemento<'a>, Elemento<'a>), ErroFiltro> {
    let habilitado = |nome, tipo| {
        let controle = super::filtros::unico(tags, "input", nome)?;
        if controle.atributo("type") != Some(tipo)
            || controle.presente("disabled")
            || controle.presente("readonly")
        {
            return Err(ErroFiltro::CriterioNaoOferecidoPelaTela);
        }
        Ok(controle)
    };
    Ok((
        habilitado(campo.visivel, "text")?,
        habilitado(campo.oculto, "hidden")?,
    ))
}

fn ler_url(html: &HtmlServido, campo: Campo) -> Result<String, ErroBuscaDeProcesso> {
    let erro = || ErroBuscaDeProcesso::AutocompleteDaPesquisaInvalido {
        campo: campo.nome,
        motivo: "controle ou consulta não publicada",
    };
    let dom = arvore(html);
    let formulario = localizar_formulario(&dom, "frmPesquisaProtocolo").map_err(|_| erro())?;
    let tags: Vec<_> = formulario.descendentes().collect();
    campos_do_formulario(&tags, campo).map_err(|_| erro())?;
    let prefixo = format!(
        "{} = new infraAjaxAutoCompletar('{}','{}','",
        campo.objeto, campo.oculto, campo.visivel
    );
    url_de_autocomplete(&dom, &prefixo).ok_or_else(erro)
}

fn pedidos(filtros: FiltrosDaPesquisa<'_>) -> Vec<(Campo, &str)> {
    let mut pedidos = Vec::new();
    pedidos.extend(filtros.assunto.map(|texto| (ASSUNTO, texto)));
    if let Some(opcoes) = filtros.avancados {
        pedidos.extend(
            opcoes
                .unidade_geradora
                .as_deref()
                .map(|texto| (UNIDADE, texto)),
        );
        pedidos.extend(opcoes.assinante.as_deref().map(|texto| (ASSINANTE, texto)));
        pedidos.extend(opcoes.contato.as_deref().map(|texto| (CONTATO, texto)));
        pedidos.extend(
            GERADORES
                .into_iter()
                .zip(opcoes.gerador.iter().map(String::as_str)),
        );
    }
    pedidos
}

#[derive(Clone, Copy)]
pub(crate) enum CatalogoDaPesquisa {
    Assunto,
    Contato,
}

impl CatalogoDaPesquisa {
    pub(super) const TODOS: [Self; 2] = [Self::Assunto, Self::Contato];

    const fn campo(self) -> Campo {
        match self {
            Self::Assunto => ASSUNTO,
            Self::Contato => CONTATO,
        }
    }

    pub(super) const fn acao(self) -> AcaoAjaxDoSei {
        self.campo().acao
    }
}

pub(super) fn oferta_de_catalogo(
    tela: &TelaServida<'_>,
    unidade: &str,
    catalogo: CatalogoDaPesquisa,
) -> Result<crate::indice_local::OfertaDeAutocomplete, ErroBuscaDeProcesso> {
    let campo = catalogo.campo();
    Ok(crate::indice_local::OfertaDeAutocomplete {
        sigla: unidade.to_owned(),
        referer: tela.url.to_owned(),
        url_relativa: ler_url(tela.html, campo)?,
        codificacao: tela.codificacao,
        multiplo: campo == CONTATO
            && super::contato::publica_retorno_multiplo(tela.html, campo.visivel),
    })
}

pub(super) fn sugerir<V: EnvioDoControle>(
    envio: &mut V,
    instalacao: &Instalacao,
    oferta: &crate::indice_local::OfertaDeAutocomplete,
    cookie: &CookieDaSessao,
    catalogo: CatalogoDaPesquisa,
    termo: &str,
    requisicoes: &mut ContagemDeRequisicoes,
) -> Result<Vec<super::contato::Sugestao>, ErroBuscaDeProcesso> {
    let campo = catalogo.campo();
    let (nomes, valores) = parametros(campo, "", oferta.multiplo && campo == CONTATO);
    super::contato::consultar_sugestoes_com_origem(
        envio,
        instalacao,
        crate::formulario_web::OrigemDaConsultaAjax {
            url: &oferta.referer,
            codificacao: oferta.codificacao,
        },
        cookie,
        super::contato::ConsultaPublicada {
            operacao: ConsultaAjax {
                acao_ajax: campo.acao,
                campos: nomes,
                efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
                    evidencia: "cadastro-busca-pen3",
                },
            },
            url: &oferta.url_relativa,
            pedido: termo,
            parametros: &valores,
        },
        requisicoes,
    )
}

pub(super) fn resolver<V: EnvioDoControle>(
    envio: &mut V,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    cookie: &CookieDaSessao,
    filtros: FiltrosDaPesquisa<'_>,
    requisicoes: &mut ContagemDeRequisicoes,
) -> Result<Vec<Selecao>, ErroBuscaDeProcesso> {
    pedidos(filtros)
        .into_iter()
        .map(|(campo, texto)| {
            let url = ler_url(tela.html, campo)?;
            let orgaos = if campo == UNIDADE {
                orgaos_da_consulta(tela.html, filtros.avancados)?
            } else {
                String::new()
            };
            let multiplos = matches!(campo, ASSINANTE | CONTATO)
                && super::contato::publica_retorno_multiplo(tela.html, campo.visivel);
            let (nomes, parametros) = parametros(campo, &orgaos, multiplos);
            let consulta = ConsultaAjax {
                acao_ajax: campo.acao,
                campos: nomes,
                efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
                    evidencia: "autocompletes da pesquisa nos cards documento-busca-autocompletar",
                },
            };
            let (id, rotulo) = super::contato::consultar(
                envio,
                instalacao,
                tela,
                cookie,
                super::contato::ConsultaPublicada {
                    operacao: consulta,
                    url: &url,
                    pedido: texto,
                    parametros: &parametros,
                },
                requisicoes,
            )
            .map_err(|erro| {
                let motivo = match erro {
                    ErroBuscaDeProcesso::ContatoNaoOferecido => "nenhuma opção sugerida",
                    ErroBuscaDeProcesso::ContatoAmbiguo => {
                        "informe o código, a sigla ou o nome exato"
                    }
                    ErroBuscaDeProcesso::ContatoConsultaRecusada => "consulta recusada",
                    ErroBuscaDeProcesso::ContatoRespostaNaoReconhecida => {
                        "resposta não reconhecida"
                    }
                    outro => return outro,
                };
                ErroBuscaDeProcesso::AutocompleteDaPesquisaInvalido {
                    campo: campo.nome,
                    motivo,
                }
            })?;
            Ok(Selecao { campo, id, rotulo })
        })
        .collect()
}

fn orgaos_da_consulta(
    html: &HtmlServido,
    avancados: Option<&OpcoesAvancadas>,
) -> Result<String, ErroBuscaDeProcesso> {
    use super::formulario_pesquisa::ErroPesquisaProtocolo;
    let dom = arvore(html);
    let form =
        localizar_formulario(&dom, "frmPesquisaProtocolo").map_err(ErroPesquisaProtocolo::from)?;
    let tags: Vec<_> = form.descendentes().collect();
    let pedidos = avancados.map_or(&[][..], |f| f.orgao_gerador.as_slice());
    super::regras_formulario::orgaos_selecionados(&tags, pedidos, false)
        .map(|orgaos| orgaos.join(","))
        .map_err(ErroPesquisaProtocolo::from)
        .map_err(Into::into)
}

type ParametrosAjax<'a> = (&'static [&'static str], Vec<(&'static str, &'a str)>);

fn parametros(campo: Campo, orgaos: &str, multiplos: bool) -> ParametrosAjax<'_> {
    match campo.acao {
        AcaoAjaxDoSei::AssuntoAutoCompletarRi1223 => (&["palavras_pesquisa"], Vec::new()),
        AcaoAjaxDoSei::UnidadeAutoCompletarTodas => (
            &["palavras_pesquisa", "id_orgao"],
            vec![("id_orgao", orgaos)],
        ),
        AcaoAjaxDoSei::ContatoAutoCompletarPesquisa if multiplos => (
            &["palavras_pesquisa", "retorno_multiplo"],
            vec![("retorno_multiplo", "1")],
        ),
        AcaoAjaxDoSei::ContatoAutoCompletarPesquisa => (&["palavras_pesquisa"], Vec::new()),
        AcaoAjaxDoSei::ContatoAutoCompletarUsuarioPesquisa if multiplos => (
            &[
                "palavras_pesquisa",
                "sin_usuario_interno",
                "sin_usuario_externo",
                "retorno_multiplo",
            ],
            vec![
                ("sin_usuario_interno", "S"),
                ("sin_usuario_externo", "S"),
                ("retorno_multiplo", "1"),
            ],
        ),
        AcaoAjaxDoSei::ContatoAutoCompletarUsuarioPesquisa => (
            &[
                "palavras_pesquisa",
                "sin_usuario_interno",
                "sin_usuario_externo",
            ],
            vec![("sin_usuario_interno", "S"), ("sin_usuario_externo", "S")],
        ),
        AcaoAjaxDoSei::UsuarioAutoCompletarSigla => {
            (&["palavras_pesquisa", "inativos"], vec![("inativos", "1")])
        }
        _ => unreachable!("ação sem campo de autocomplete da pesquisa"),
    }
}

pub(super) fn campos(
    tags: &[Elemento<'_>],
    selecoes: &[Selecao],
    opcoes: Option<&OpcoesAvancadas>,
    conferir_eco: bool,
) -> Result<Vec<(&'static str, String)>, ErroFiltro> {
    let mut pares = Vec::new();
    for Selecao { campo, id, rotulo } in selecoes {
        let (visivel, oculto) = campos_do_formulario(tags, *campo)?;
        if conferir_eco
            && (visivel.atributo("value") != Some(rotulo.as_str())
                || oculto.atributo("value") != Some(id.as_str()))
        {
            return Err(ErroFiltro::EcoDoAutocompleteDivergente);
        }
        pares.push((campo.visivel, rotulo.clone()));
        if !conferir_eco {
            pares.push((campo.oculto, id.clone()));
        }
        if *campo == CONTATO {
            let papeis = papeis_pedidos(opcoes);
            for papel in PapelDoContato::TODOS {
                let nome = papel.campo();
                let caixa = super::filtros::unico(tags, "input", nome)?;
                let valor = super::filtros::valor_da_caixa(tags, nome)?;
                let pedido = papeis.contains(&papel);
                if conferir_eco && caixa.presente("checked") != pedido {
                    return Err(ErroFiltro::EcoDoAutocompleteDivergente);
                }
                if pedido {
                    pares.push((nome, valor));
                }
            }
        }
    }
    Ok(pares)
}

pub(super) fn conferir_eco(
    html: &HtmlServido,
    filtros: FiltrosDaPesquisa<'_>,
) -> Result<(), ErroBuscaDeProcesso> {
    if filtros.selecoes.is_empty() {
        return Ok(());
    }
    let dom = arvore(html);
    let formulario = localizar_formulario(&dom, "frmPesquisaProtocolo")
        .map_err(|_| ErroFiltro::EcoDoAutocompleteDivergente)
        .map_err(super::formulario_pesquisa::ErroPesquisaProtocolo::from)?;
    let tags: Vec<_> = formulario.descendentes().collect();
    campos(&tags, filtros.selecoes, filtros.avancados, true)
        .map_err(super::formulario_pesquisa::ErroPesquisaProtocolo::from)?;
    Ok(())
}

#[cfg(test)]
mod testes;
