//! Adaptadores da CLI para listas de unidades.
//! Extraídos de main.rs para manter o limite de 20 KB após integrações
//! concorrentes; a capacidade mantém seu próprio fluxo de domínio.
use crate::nivel_de_detalhe::AlvoDasColunas;
use crate::{Cli, ListaDaUnidade, UnidadeAcao};

#[path = "unidade_grupos_email.rs"]
mod grupos_email;

#[path = "unidade_grupos_acompanhamento.rs"]
mod grupos_acompanhamento;
pub(crate) use grupos_acompanhamento::link_de_grupos_na_lista;
pub(crate) use grupos_acompanhamento::{GrupoAcompanhamento, criar as criar_grupo_acompanhamento};

#[path = "unidade_acompanhamentos.rs"]
mod acompanhamentos;
pub(crate) use acompanhamentos::link_para_indice as link_para_acompanhamentos;

pub(crate) use grupos_email::{GrupoEmail, obter as obter_grupo_email};

#[path = "unidade_prazos_cli.rs"]
mod prazos;

/// `ies unidade recebidos|gerados`: uma lista por categoria.
pub(crate) fn listar(
    cli: &Cli,
    lista: &ListaDaUnidade,
    categoria: crate::unidade_categoria::CategoriaLista,
) -> anyhow::Result<()> {
    if lista.todas {
        return crate::unidade_categoria::listar_todas(
            cli.unidade.as_deref(),
            cli.json,
            lista.saida.as_deref(),
            categoria,
        );
    }
    crate::unidade_categoria::listar_categoria(
        cli.unidade.as_deref(),
        cli.json,
        lista.saida.as_deref(),
        categoria,
        lista.pagina.map(usize::try_from).transpose()?,
    )
}

/// Exibe colunas ou encaminha sua definição, preservando o fluxo original.
pub(crate) fn colunas(
    cli: &Cli,
    definir: Option<&AlvoDasColunas>,
    confirmar: bool,
) -> anyhow::Result<()> {
    match definir {
        None => crate::unidade_colunas_cli::mostrar_colunas(cli.unidade.as_deref(), cli.json),
        Some(definir) => crate::unidade_colunas_definir_cli::definir_colunas(
            cli.unidade.as_deref(),
            cli.json,
            definir,
            confirmar,
        ),
    }
}

/// Data civil do acervo, conferida pelo clap antes de abrir a sessão.
#[derive(Debug, thiserror::Error)]
#[error("data civil inválida; use AAAA-MM-DD")]
pub(crate) struct DataDoAcervoInvalida;

pub(crate) fn data_do_acervo(
    s: &str,
) -> Result<crate::unidade_retornos::DataCivil, DataDoAcervoInvalida> {
    use crate::unidade_retornos::{DataCivil, MesAno};
    let (mes_ano, dia) = s.rsplit_once('-').ok_or(DataDoAcervoInvalida)?;
    let mes_ano = MesAno::ler_cli(mes_ano).ok_or(DataDoAcervoInvalida)?;
    if dia.len() != 2 || !dia.bytes().all(|b| b.is_ascii_digit()) {
        return Err(DataDoAcervoInvalida);
    }
    let dia = dia.parse().map_err(|_| DataDoAcervoInvalida)?;
    DataCivil::new(mes_ano.ano(), mes_ano.mes(), dia).ok_or(DataDoAcervoInvalida)
}

/// `ies unidade <ação>`: encaminha cada ação ao seu fluxo.
pub(crate) fn executar(cli: &Cli, acao: &UnidadeAcao) -> anyhow::Result<()> {
    let unidade = cli.unidade.as_deref();
    match acao {
        UnidadeAcao::Listar { atualizar } => {
            crate::unidade_pesquisar_cli::listar(cli.json, unidade, *atualizar)
        }
        UnidadeAcao::ListarDestinos(opcoes) => crate::unidade_lupa::executar_destinos(cli, opcoes),
        UnidadeAcao::Pesquisar { termo } => {
            crate::unidade_pesquisar_cli::pesquisar(cli.json, unidade, termo)
        }
        UnidadeAcao::Painel => crate::unidade_painel::executar(cli),
        UnidadeAcao::Desempenho {
            de,
            ate,
            concluidos,
            orgao,
            tipos,
            detalhar,
            pagina,
            todas,
        } => crate::unidade_desempenho::executar(
            unidade,
            cli.json,
            crate::unidade_desempenho::ConsultaDesempenho {
                periodo: crate::unidade_desempenho::Periodo {
                    de: *de,
                    ate: *ate,
                    concluidos: *concluidos,
                },
                orgao: orgao.as_deref(),
                tipos,
                detalhar: *detalhar,
                pagina: *pagina,
                todas: *todas,
            },
        ),
        UnidadeAcao::ListarPrazos { pagina, todas } => {
            prazos::executar(unidade, cli.json, *pagina, *todas)
        }
        UnidadeAcao::ListarReaberturas {
            pagina,
            todas,
            efetivadas,
        } => crate::unidade_reaberturas::executar(unidade, cli.json, *pagina, *todas, *efetivadas),
        UnidadeAcao::ListarFavoritos { pagina, todas } => {
            crate::unidade_favoritos::executar(unidade, cli.json, *pagina, *todas)
        }
        UnidadeAcao::ListarGruposFavorito { pagina, todas } => {
            crate::favoritos::grupos::listar(unidade, cli.json, *pagina, *todas)
        }
        UnidadeAcao::ListarGruposEmail { pagina, todas } => {
            grupos_email::executar(unidade, cli.json, *pagina, *todas)
        }
        UnidadeAcao::ListarAcompanhamentos {
            pagina,
            todas,
            grupo,
        } => acompanhamentos::executar(unidade, cli.json, *pagina, *todas, grupo.as_deref()),
        UnidadeAcao::ListarGruposAcompanhamento { pagina, todas } => {
            grupos_acompanhamento::executar(unidade, cli.json, *pagina, *todas)
        }
        UnidadeAcao::ListarGruposBloco { pagina, todas } => {
            crate::grupos_bloco_cli::executar(unidade, cli.json, *pagina, *todas)
        }
        UnidadeAcao::Atual => crate::unidade_atual_cli::mostrar_unidade_atual(unidade, cli.json),
        UnidadeAcao::ListarLixeira { pagina, todas } => {
            crate::unidade_lixeira::executar(cli, *pagina, *todas)
        }
        UnidadeAcao::Recebidos(lista) => listar(
            cli,
            lista,
            crate::unidade_categoria::CategoriaLista::Recebidos,
        ),
        UnidadeAcao::Gerados(lista) => listar(
            cli,
            lista,
            crate::unidade_categoria::CategoriaLista::Gerados,
        ),
        UnidadeAcao::Estatisticas {
            de,
            ate,
            orgao,
            detalhar,
        } => crate::unidade_estatisticas::consultar(
            unidade,
            cli.json,
            *de,
            *ate,
            orgao.as_deref(),
            *detalhar,
        ),
        UnidadeAcao::Acervo { em, saida } => {
            crate::unidade_acervo::listar(unidade, cli.json, *em, saida.as_deref())
        }
        UnidadeAcao::Retornos { mes } => {
            crate::unidade_retornos_cli::listar(unidade, cli.json, *mes)
        }
        UnidadeAcao::ListarAtribuicoes {
            usuario,
            pagina,
            todas,
        } => crate::unidade_atribuicoes::executar(
            unidade,
            cli.json,
            usuario.as_deref(),
            *pagina,
            *todas,
        ),
        UnidadeAcao::Sobrestados { pagina, todas } => {
            if *todas {
                crate::unidade_sobrestados::listar_todas(unidade, cli.json)
            } else {
                crate::unidade_sobrestados::listar(unidade, cli.json, *pagina)
            }
        }
        UnidadeAcao::ListarGruposContatos { pagina, todas } => {
            crate::unidade_grupos_contatos::listar(unidade, cli.json, *pagina, *todas)
        }
        UnidadeAcao::ListarProcessos {
            saida,
            pagina,
            todas,
        } => {
            use crate::visao_do_controle::AlcanceDaDetalhada;
            let alcance = if *todas {
                AlcanceDaDetalhada::Todas
            } else {
                pagina
                    .map(usize::try_from)
                    .transpose()?
                    .map_or(AlcanceDaDetalhada::Lembrada, AlcanceDaDetalhada::Pagina)
            };
            crate::unidade_lista_cli::listar_processos_da_unidade(
                unidade,
                cli.json,
                saida.as_deref(),
                alcance,
            )
        }
        UnidadeAcao::ListarTextosPadrao { pagina, todas } => {
            crate::unidade_textos_padrao::executar(unidade, cli.json, *pagina, *todas)
        }
        UnidadeAcao::Colunas { definir, confirmar } => colunas(cli, definir.as_ref(), *confirmar),
        UnidadeAcao::Trocar { sigla, confirmar } => {
            crate::unidade_trocar_cli::trocar(sigla, *confirmar, unidade, cli.json)
        }
    }
}
