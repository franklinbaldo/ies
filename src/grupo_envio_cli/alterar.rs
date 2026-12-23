//! Alteração da composição de grupos de envio na bancada sintética.
//! A confirmação recebe a prévia realmente aprovada, não uma prévia refeita.
//! O controle de concorrência do servidor sintético não é garantia do SEI.
use super::{
    ErroGrupo, Grupo, Membro, abrir_lista_com_colheita, alterar_leitura,
    conferir_unidade_publicada, reuso::reler_lista_publicada,
};
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    consulta_do_controlador, derivar_submissao, enviar_submissao_via, valor_da_lupa,
};
use crate::transporte::{decodificar_resposta, sessao::ReferenciasDaSessao};
use crate::visao_do_controle::{EnvioDoControle, TelaAtual};
use anyhow::Context;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

const ALTERAR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::GrupoUnidadeAlterar,
    formulario: "frmGrupoCadastro",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmAlterarGrupoUnidade"),
    campos_ocultos_exigidos: &["hdnIdGrupoUnidade", "hdnUnidades", "aiesFotoGrupoAnterior"],
    campos_ocultos_reescritos: &["hdnUnidades"],
    campos_usuario: &["txtNome", "txaDescricao"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::GrupoEnvioAlteradoNaUnidade,
    },
};

const ALTERAR_REAL: OperacaoDeFormulario = OperacaoDeFormulario {
    campos_ocultos_exigidos: &["hdnInfraTipoPagina", "hdnIdGrupoUnidade", "hdnUnidades"],
    ..ALTERAR
};

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Plano {
    origem: String,
    unidade: String,
    antes: Grupo,
    depois: Grupo,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum EstadoDaPrevia {
    Previa,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PreviaAprovada {
    #[expect(dead_code, reason = "Campo exigido pela validação da desserialização")]
    estado: EstadoDaPrevia,
    plano: Plano,
}

/// A aprovação é um arquivo JSON explícito, não um booleano nem prova criptográfica.
pub(super) fn ler_previa(caminho: &std::path::Path) -> anyhow::Result<Plano> {
    use std::io::Read as _;
    let mut bytes = Vec::new();
    std::fs::File::open(caminho)?
        .take(20_001)
        .read_to_end(&mut bytes)?;
    anyhow::ensure!(bytes.len() <= 20_000, "Prévia excede limite");
    let previa: PreviaAprovada =
        serde_json::from_slice(&bytes).context("Arquivo não contém prévia")?;
    Ok(previa.plano)
}

fn foto(plano: &Plano) -> String {
    let g = &plano.antes;
    iesei::grupos_envio::foto(
        &plano.origem,
        &plano.unidade,
        &g.id,
        &g.nome,
        &g.descricao,
        g.unidades.iter().map(|m| (m.id.as_str(), m.nome.as_str())),
    )
}

/// Adições já resolvidas pela oferta da tela; remoções por ID lexical.
/// Não substitui silenciosamente rótulo retido ou remove identidade ausente.
fn projetar(
    antes: &Grupo,
    nome: Option<&str>,
    descricao: Option<&str>,
    remover: &[String],
    adicionar: &[Membro],
) -> anyhow::Result<Grupo> {
    let mut tiradas = HashSet::new();
    for id in remover {
        anyhow::ensure!(
            tiradas.insert(id.as_str()) && antes.unidades.iter().any(|m| &m.id == id),
            "Remoção inválida"
        );
    }
    let mut unidades: Vec<_> = antes
        .unidades
        .iter()
        .filter(|m| !tiradas.contains(m.id.as_str()))
        .map(|m| Membro {
            id: m.id.clone(),
            nome: m.nome.clone(),
        })
        .collect();
    let mut adicionados = HashSet::new();
    for m in adicionar {
        anyhow::ensure!(
            adicionados.insert(m.id.as_str()) && !tiradas.contains(m.id.as_str()),
            "Adição ambígua"
        );
        if let Some(retido) = unidades.iter().find(|a| a.id == m.id) {
            anyhow::ensure!(retido == m, "Rótulo retido divergente");
        } else {
            unidades.push(Membro {
                id: m.id.clone(),
                nome: m.nome.clone(),
            });
        }
    }
    Ok(Grupo {
        id: antes.id.clone(),
        nome: nome.unwrap_or(&antes.nome).into(),
        descricao: descricao.unwrap_or(&antes.descricao).into(),
        unidades,
    })
}

fn projetar_substituicao(
    antes: &Grupo,
    nome: Option<&str>,
    descricao: Option<&str>,
    membros: &[Membro],
) -> anyhow::Result<Grupo> {
    let mut ids = HashSet::new();
    let mut unidades = Vec::with_capacity(membros.len());
    for m in membros {
        anyhow::ensure!(ids.insert(m.id.as_str()), "Lista de membros ambígua");
        if let Some(retido) = antes.unidades.iter().find(|a| a.id == m.id) {
            anyhow::ensure!(retido == m, "Rótulo retido divergente");
        }
        unidades.push(Membro {
            id: m.id.clone(),
            nome: m.nome.clone(),
        });
    }
    Ok(Grupo {
        id: antes.id.clone(),
        nome: nome.unwrap_or(&antes.nome).into(),
        descricao: descricao.unwrap_or(&antes.descricao).into(),
        unidades,
    })
}

fn validar_pares(membros: &[Membro]) -> anyhow::Result<()> {
    let mut ids = HashSet::new();
    for m in membros {
        anyhow::ensure!(
            !m.id.is_empty()
                && !m.nome.trim().is_empty()
                && !m.id.contains(['±', '¥', '\0', '\r', '\n'])
                && !m.nome.contains(['¥', '\0', '\r', '\n'])
                && ids.insert(m.id.as_str()),
            "Lista não representável"
        );
    }
    Ok(())
}

/// Perfil estrito sintético: recusa NUL/CR na descrição, não reescreve LF.
/// Teto pertence ao leitor HTTP ordinário, nunca ao protocolo real SEI.
fn preparar(
    instalacao: &crate::instalacao::Instalacao,
    tela: &TelaServida<'_>,
    plano: &Plano,
) -> anyhow::Result<SubmissaoDerivada> {
    let sintetico = instalacao.url_base() == "https://sei.test/sei";
    anyhow::ensure!(
        alterar_leitura::ler_literal(tela.html, &plano.antes.id)? == plano.antes,
        "Fotografia da tela divergente"
    );
    alterar_leitura::validar_submissao(tela.html, &plano.depois.nome)?;
    if sintetico {
        anyhow::ensure!(
            alterar_leitura::foto_servida(tela.html)? == foto(plano),
            "Comparador sintético diverge da fotografia literal"
        );
    }
    anyhow::ensure!(
        !plano.depois.nome.contains('\0') && !plano.depois.descricao.contains(['\0', '\r']),
        "Texto não representável"
    );
    validar_pares(&plano.depois.unidades)?;
    let unidades = valor_da_lupa(
        plano
            .depois
            .unidades
            .iter()
            .map(|m| (m.id.as_str(), m.nome.as_str())),
    );
    let operacao = if sintetico { &ALTERAR } else { &ALTERAR_REAL };
    let post = derivar_submissao(
        operacao,
        instalacao,
        tela,
        Some(&plano.unidade),
        &[
            ("txtNome", &plano.depois.nome),
            ("txaDescricao", &plano.depois.descricao),
            ("hdnUnidades", &unidades),
        ],
    )?;
    let (_, query) = post
        .url()
        .split_once('?')
        .ok_or(ErroGrupo::ConsultaInesperada)?;
    let consulta = ConsultaDoControlador::ler(query)?;
    let ids: Vec<_> = consulta.valores("id_grupo_unidade").collect();
    anyhow::ensure!(
        ids.is_empty() || ids == [plano.antes.id.as_str()],
        "Identidade divergente na action"
    );
    if sintetico {
        anyhow::ensure!(
            post.corpo().len() <= 8192,
            "Corpo excede transporte sintético"
        );
    }
    Ok(post)
}

fn destino_alteracao(linha: &super::Linha, url: &str, origem: &str) -> anyhow::Result<String> {
    let [href] = linha.alteracao.as_slice() else {
        return Err(ErroGrupo::ConsultaNaoOferecida.into());
    };
    let (_, query) = href.split_once('?').ok_or(ErroGrupo::ConsultaInesperada)?;
    anyhow::ensure!(
        ConsultaDoControlador::ler(query)?.unico("id_grupo_unidade")? == linha.item.id,
        "Link de alteração aponta outro grupo"
    );
    Ok(crate::unidade_lupa::destino_de_candidatos(
        vec![href.clone()],
        url,
        origem,
        AcaoDoSei::GrupoUnidadeAlterar,
    )?)
}

fn reler<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    plano: &Plano,
    anterior: &TelaAtual,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> anyhow::Result<Grupo> {
    let unidade = &plano.unidade;
    let instalacao = crate::instalacao::Instalacao::interpretar(sessao.origem())
        .ok_or(crate::transporte::FalhaTransporte::OrigemNaoAutorizada)?;
    let lista = reler_lista_publicada(sessao, colheita, anterior, unidade, envio)?;
    let (pagina, linhas, pos) = super::todas::localizar_na_lista(
        &instalacao,
        sessao,
        unidade,
        lista,
        &plano.antes.id,
        colheita,
        envio,
    )?;
    // Novo GET pelo link publicado: a consulta geral não promete preservar LF.
    let consulta = destino_alteracao(&linhas[pos], &pagina.url, sessao.origem())?;
    let html = decodificar_resposta(envio.get(&consulta, sessao.cookie().valor()?)?)?;
    conferir_unidade_publicada(&html, unidade)?;
    Ok(alterar_leitura::ler_literal(&html, &plano.antes.id)?)
}

#[derive(Serialize)]
#[serde(tag = "estado", rename_all = "snake_case")]
pub(super) enum Resultado {
    NadaAFazer { plano: Plano },
    Previa { plano: Plano },
    Alterado { plano: Plano, grupo: Grupo },
}

/// Resolução de adições é leitura AJAX separada na mesma tela observada.
#[allow(clippy::too_many_arguments)]
pub(super) fn alterar_via<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade_esperada: Option<&str>,
    colheita: &Colheita<'_>,
    id: &str,
    pedido: &Pedido<'_>,
    aprovado: Option<&Plano>,
    confirmar: bool,
    envio: &mut V,
) -> anyhow::Result<Resultado> {
    let confirmar_escrita = confirmar || aprovado.is_some();
    if confirmar_escrita {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::GrupoEnvioAlterar,
            sessao.origem(),
        )?;
    }
    let (unidade, instalacao, lista) =
        abrir_lista_com_colheita(sessao, unidade_esperada, colheita, envio)?;
    let (lista, linhas, pos) = super::todas::localizar_na_lista(
        &instalacao,
        sessao,
        &unidade,
        lista,
        id,
        colheita,
        envio,
    )?;
    let url = destino_alteracao(&linhas[pos], &lista.url, sessao.origem())?;
    let resposta = envio.get(&url, sessao.cookie().valor()?)?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&resposta.mime)
        .context("Charset não suportado")?;
    let html = decodificar_resposta(resposta)?;
    conferir_unidade_publicada(&html, &unidade)?;
    let tela = TelaServida {
        url: &url,
        html: &html,
        codificacao,
    };
    let antes = alterar_leitura::ler_literal(&html, id)?;
    let depois = if let Some(membros) = pedido.membros {
        let resolvidos = super::criar::membros::resolver(
            &instalacao,
            &tela,
            sessao.cookie().valor()?,
            membros,
            envio,
        )?;
        projetar_substituicao(&antes, pedido.nome, pedido.descricao, &resolvidos)?
    } else {
        let novos = super::criar::membros::resolver(
            &instalacao,
            &tela,
            sessao.cookie().valor()?,
            pedido.adicionar,
            envio,
        )?;
        projetar(
            &antes,
            pedido.nome,
            pedido.descricao,
            pedido.remover,
            &novos,
        )?
    };
    let plano = Plano {
        origem: instalacao.url_base().clone(),
        unidade,
        antes,
        depois,
    };
    if let Some(esperado) = aprovado {
        anyhow::ensure!(
            esperado == &plano,
            "Prévia obsoleta; nenhuma alteração enviada"
        );
    }
    if plano.antes == plano.depois {
        return Ok(Resultado::NadaAFazer { plano });
    }
    let post = preparar(&instalacao, &tela, &plano)?;
    if !confirmar_escrita {
        return Ok(Resultado::Previa { plano });
    }
    // Consumir uma única vez; o Location nunca é navegado.
    let incerto = "Alteração não confirmada; confira antes de repetir";
    let resposta =
        enviar_submissao_via(post, sessao.cookie(), |p, c| envio.post(p, c)).context(incerto)?;
    let RespostaDoEnvio::Redirecionamento(redir) = resposta else {
        anyhow::bail!(incerto);
    };
    let local = redir.localizacao().context(incerto)?;
    let (sem_frag, frag) = local
        .split_once('#')
        .map_or((local, None), |(u, f)| (u, Some(f)));
    anyhow::ensure!(
        !sem_frag.contains('\\')
            && local.bytes().all(|b| (33..=126).contains(&b))
            && frag.is_none_or(|f| f == format!("ID-{}", plano.antes.id)),
        "{incerto}"
    );
    let query = consulta_do_controlador(sem_frag, redir.url_do_envio()).context(incerto)?;
    let consulta = ConsultaDoControlador::ler(query).context(incerto)?;
    anyhow::ensure!(
        consulta.acao().ok() == Some("grupo_unidade_listar"),
        "{incerto}"
    );
    let grupo = reler(sessao, &plano, &lista, colheita, envio).context(incerto)?;
    anyhow::ensure!(grupo == plano.depois, "{incerto}");
    Ok(Resultado::Alterado { plano, grupo })
}

pub(super) struct Pedido<'a> {
    pub(super) nome: Option<&'a str>,
    pub(super) descricao: Option<&'a str>,
    pub(super) membros: Option<&'a [String]>,
    pub(super) remover: &'a [String],
    pub(super) adicionar: &'a [String],
}

#[cfg(test)]
mod tests {
    use super::*;
    fn membro(id: &str, nome: &str) -> Membro {
        Membro {
            id: id.into(),
            nome: nome.into(),
        }
    }
    fn grupo() -> Grupo {
        Grupo {
            id: "007".into(),
            nome: "A  B".into(),
            descricao: "  x\n y  ".into(),
            unidades: vec![membro("021", "X  Y"), membro("21", "Z±W")],
        }
    }
    #[test]
    fn plano_nome_so_preserva_e_limpeza_explicita() {
        let g = grupo();
        let novo = projetar(&g, Some("Novo"), None, &[], &[]).unwrap();
        assert_eq!(novo.descricao, g.descricao);
        assert_eq!(novo.unidades, g.unidades);
        assert_eq!(novo.id, g.id);
        assert_eq!(projetar(&g, None, None, &[], &[]).unwrap(), g);
        assert_eq!(
            projetar(&g, None, Some(""), &[], &[]).unwrap().descricao,
            ""
        );
    }
    #[test]
    fn membros_lexicais_sem_adulteracao() {
        let g = grupo();
        let novo = projetar(&g, None, None, &["21".into()], &[membro("003", "V")]).unwrap();
        assert_eq!(novo.unidades, [membro("021", "X  Y"), membro("003", "V")]);
        assert!(projetar(&g, None, None, &["0021".into()], &[]).is_err());
        assert!(projetar(&g, None, None, &[], &[membro("021", "X Y")]).is_err());
        assert!(projetar(&g, None, None, &["21".into()], &[membro("21", "Z±W")]).is_err());
        assert!(validar_pares(&g.unidades).is_ok());
        assert!(validar_pares(&[membro("021", "X¥Y")]).is_err());
    }
    #[test]
    fn substituicao_completa_preserva_id_e_recusa_divergencia() {
        let g = grupo();
        let novo =
            projetar_substituicao(&g, Some("Renomeado"), None, &[membro("21", "Z±W")]).unwrap();
        assert_eq!(novo.nome, "Renomeado");
        assert_eq!(novo.descricao, g.descricao);
        assert_eq!(novo.unidades, [membro("21", "Z±W")]);
        assert!(projetar_substituicao(&g, None, None, &[membro("21", "Outro")]).is_err());
        assert!(
            projetar_substituicao(&g, None, None, &[membro("21", "Z±W"), membro("21", "Z±W")])
                .is_err()
        );
    }
}
