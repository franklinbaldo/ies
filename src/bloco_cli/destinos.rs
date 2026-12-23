//! Destino de bloco (#876): prévia e confirmação exclusiva da bancada sintética.
pub(in crate::bloco_cli) mod ajax;
pub(in crate::bloco_cli) mod cadastro;
pub(in crate::bloco_cli) mod confirmacao;
mod submissao;

use super::{EnvioDoControle, EnvioHttps, FalhaLeitura, ReferenciasDaSessao, abertura::Abertura};
use crate::bloco::TipoBloco;
use crate::colheita_do_controle::Colheita;
use crate::formulario_web::{
    ConsultaAjax, EfeitoAvaliado, ErroSubmissaoFormulario, TelaServida, derivar_consulta_ajax,
};
use crate::indice_local::IndiceLocal;
use crate::processo_enviar::{FalhaDaConsulta, ler_resposta_da_consulta};
use crate::transporte::FalhaTransporte;
use crate::{Cli, configuracao, transporte};
use cadastro::UnidadeAtual;

const CONSULTA: ConsultaAjax = ConsultaAjax {
    acao_ajax: crate::acao_do_sei::AcaoAjaxDoSei::UnidadeAutoCompletarOutras,
    campos: &["palavras_pesquisa"],
    efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
        evidencia: "PEN3/UnB: POST consultivo; corpo derivado do Todos, não capturado",
    },
};

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(in crate::bloco_cli) enum ErroDestino {
    Leitura(#[from] FalhaLeitura),
    Transporte(#[from] FalhaTransporte),
    Cadastro(#[from] cadastro::ErroCadastro),
    Submissao(#[from] ErroSubmissaoFormulario),
    Consulta(#[from] FalhaDaConsulta),
    Releitura(#[from] confirmacao::ErroReleitura),
    Grupo(#[from] super::grupo::ErroGrupo),
    CharsetNaoSuportado,
    AutocompleteNaoDeclarado,
    DestinoNaoOferecido,
    DestinoAmbiguo,
    EstadoNaoGerado,
    InternoSemDestinos,
    DescricaoVazia,
    DestinoConflitante,
    AlteracaoAusente,
}

pub(in crate::bloco_cli) struct PedidoAlteracao<'a> {
    pub(in crate::bloco_cli) tipo: TipoBloco,
    pub(in crate::bloco_cli) para: &'a [String],
    pub(in crate::bloco_cli) retirar_para: &'a [String],
    pub(in crate::bloco_cli) descricao: Option<&'a str>,
    pub(in crate::bloco_cli) grupo: Option<&'a str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DesfechoDestino {
    SemMudanca,
    Previa,
    Alterado,
}

impl DesfechoDestino {
    fn mudaria(self) -> bool {
        !matches!(self, Self::SemMudanca)
    }

    fn alterado(self) -> bool {
        matches!(self, Self::Alterado)
    }
}

impl serde::Serialize for DesfechoDestino {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap as _;
        let mut map = serializer.serialize_map(Some(2))?;
        map.serialize_entry("mudaria", &self.mudaria())?;
        map.serialize_entry("alterado", &self.alterado())?;
        map.end()
    }
}

#[derive(serde::Serialize)]
struct Previa {
    bloco: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    tipo: Option<TipoBloco>,
    unidade: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    destino: Option<UnidadeAtual>,
    #[serde(skip_serializing_if = "Option::is_none")]
    destinos: Option<Vec<UnidadeAtual>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    retirar: Option<UnidadeAtual>,
    #[serde(skip_serializing_if = "Option::is_none")]
    retirar_destinos: Option<Vec<UnidadeAtual>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    descricao_atual: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    descricao: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    grupo_anterior: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    grupo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    atuais: Option<Vec<UnidadeAtual>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ja_associada: Option<bool>,
    #[serde(flatten)]
    desfecho: DesfechoDestino,
}

pub(in crate::bloco_cli) fn chave(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn normalizar_nl(s: &str) -> String {
    s.replace("\r\n", "\n").replace('\r', "\n")
}

pub(in crate::bloco_cli) fn escolher(
    para: &str,
    itens: &[(String, String)],
) -> Result<UnidadeAtual, ErroDestino> {
    let termo = chave(para);
    let mut exatos = itens.iter().filter(|(_, descricao)| {
        chave(descricao) == termo
            || descricao
                .split_once(" - ")
                .is_some_and(|(sigla, nome)| chave(sigla) == termo || chave(nome) == termo)
    });
    let (id, nome) = exatos.next().ok_or(ErroDestino::DestinoNaoOferecido)?;
    if exatos.next().is_some() {
        return Err(ErroDestino::DestinoAmbiguo);
    }
    Ok(UnidadeAtual {
        id: id.clone(),
        nome: nome.clone(),
    })
}

fn projetar(
    numero: &str,
    unidade: String,
    atuais: Vec<UnidadeAtual>,
    destino: UnidadeAtual,
) -> Previa {
    let existente = atuais.iter().find(|atual| atual.id == destino.id);
    let ja_associada = existente.is_some();
    let destino = existente.cloned().unwrap_or(destino);
    Previa {
        bloco: numero.to_owned(),
        tipo: None,
        unidade,
        destino: Some(destino),
        destinos: None,
        retirar: None,
        retirar_destinos: None,
        descricao_atual: None,
        descricao: None,
        grupo_anterior: None,
        grupo: None,
        atuais: Some(atuais),
        ja_associada: Some(ja_associada),
        desfecho: if ja_associada {
            DesfechoDestino::SemMudanca
        } else {
            DesfechoDestino::Previa
        },
    }
}

fn inserir_unico(lista: &mut Vec<UnidadeAtual>, item: UnidadeAtual) {
    if !lista.iter().any(|atual| atual.id == item.id) {
        lista.push(item);
    }
}

pub(in crate::bloco_cli) fn resolver_destinos_cadastro<V: EnvioDoControle>(
    envio: &mut V,
    instalacao: &crate::instalacao::Instalacao,
    tela: &TelaServida<'_>,
    cookie: &str,
    pedidos: &[String],
    atuais: &[UnidadeAtual],
) -> Result<Vec<UnidadeAtual>, ErroDestino> {
    let mut destinos = Vec::new();
    if pedidos.is_empty() {
        return Ok(destinos);
    }
    let declarada = ajax::url_publicada(tela.html).ok_or(ErroDestino::AutocompleteNaoDeclarado)?;
    for para in pedidos {
        let consulta = derivar_consulta_ajax(
            &CONSULTA,
            instalacao,
            tela,
            &declarada,
            &[("palavras_pesquisa", para.as_str())],
        )?;
        let itens = ler_resposta_da_consulta(envio.post(consulta, cookie)?)?;
        let escolhido = escolher(para, &itens)?;
        let efetivo = atuais
            .iter()
            .find(|atual| atual.id == escolhido.id)
            .cloned()
            .unwrap_or(escolhido);
        inserir_unico(&mut destinos, efetivo);
    }
    Ok(destinos)
}

fn executar_via<V: EnvioDoControle>(
    mut abertura: Abertura<'_, '_, V>,
    unidade_esperada: Option<&str>,
    numero: &str,
    pedido: PedidoAlteracao<'_>,
    confirmar: bool,
) -> Result<Previa, ErroDestino> {
    if pedido.para.is_empty()
        && pedido.retirar_para.is_empty()
        && pedido.descricao.is_none()
        && pedido.grupo.is_none()
    {
        return Err(ErroDestino::AlteracaoAusente);
    }
    if pedido.tipo == TipoBloco::Interno
        && (!pedido.para.is_empty() || !pedido.retirar_para.is_empty())
    {
        return Err(ErroDestino::InternoSemDestinos);
    }
    if pedido.descricao.is_some_and(|d| d.trim().is_empty()) {
        return Err(ErroDestino::DescricaoVazia);
    }
    let sessao = abertura.sessao;
    let (unidade, aberta) = abertura.lista(pedido.tipo, unidade_esperada)?;
    let super::abertura::ListaAberta {
        tela: tela_lista,
        lista,
        ..
    } = aberta;
    let cookie = sessao.cookie().valor()?;
    let url = lista
        .url_de_alteracao_tipada(&tela_lista.instalacao, &tela_lista.url, numero, pedido.tipo)
        .map_err(FalhaLeitura::from)?;
    // Política da bancada, não uma regra inferida para instalações SEI.
    if sessao.origem() == "https://sei.test/sei"
        && !lista.lista.itens.iter().any(|linha| {
            linha.numero == numero && linha.estado == crate::bloco_estado::EstadoDoBloco::Gerado
        })
    {
        return Err(ErroDestino::EstadoNaoGerado);
    }
    let resposta = abertura.envio.get(&url, cookie)?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&resposta.mime)
        .ok_or(ErroDestino::CharsetNaoSuportado)?;
    let html = transporte::decodificar_resposta(resposta)?;
    let atuais = cadastro::ler(&html, numero)?;
    let tela = TelaServida {
        url: &url,
        html: &html,
        codificacao,
    };
    let destinos = resolver_destinos_cadastro(
        abertura.envio,
        &tela_lista.instalacao,
        &tela,
        cookie,
        pedido.para,
        &atuais,
    )?;
    let mut retirados = Vec::new();
    if !pedido.retirar_para.is_empty() {
        let pares: Vec<(String, String)> = atuais
            .iter()
            .map(|a| (a.id.clone(), a.nome.clone()))
            .collect();
        for retirar_para in pedido.retirar_para {
            let alvo = escolher(retirar_para, &pares)?;
            if destinos.iter().any(|d| d.id == alvo.id) {
                return Err(ErroDestino::DestinoConflitante);
            }
            inserir_unico(&mut retirados, alvo);
        }
    }
    let legado_para_only = pedido.tipo == TipoBloco::Assinatura
        && pedido.para.len() == 1
        && pedido.retirar_para.is_empty()
        && pedido.descricao.is_none()
        && pedido.grupo.is_none();
    let mut previa = if legado_para_only {
        let unico = destinos.first().cloned().expect("para presente");
        projetar(numero, unidade, atuais, unico)
    } else {
        let descricao_atual = if pedido.descricao.is_some() {
            Some(cadastro::ler_confirmacao(&html, numero)?.descricao)
        } else {
            None
        };
        let (grupo_anterior, grupo_alvo) = if let Some(grupo_pedido) = pedido.grupo {
            let opcoes = super::grupo::ler_opcoes(&html)?;
            let atual = super::grupo::selecionado(&opcoes)
                .ok_or(super::grupo::ErroGrupo::SeletorDeGrupoAusente)?;
            let alvo = super::grupo::resolver(&opcoes, grupo_pedido)?;
            (Some(atual.id.clone()), Some(alvo.id.clone()))
        } else {
            (None, None)
        };
        let ja_associada = (!destinos.is_empty()).then(|| {
            destinos
                .iter()
                .all(|d| atuais.iter().any(|atual| atual.id == d.id))
        });
        let mudaria_para = destinos
            .iter()
            .any(|d| !atuais.iter().any(|atual| atual.id == d.id));
        let mudaria_retirar = !retirados.is_empty();
        let mudaria_descricao = pedido
            .descricao
            .zip(descricao_atual.as_ref())
            .is_some_and(|(nova, atual)| normalizar_nl(nova) != normalizar_nl(atual));
        let mudaria_grupo = grupo_anterior
            .as_ref()
            .zip(grupo_alvo.as_ref())
            .is_some_and(|(atual, alvo)| atual != alvo);
        let destino = if destinos.len() == 1 {
            Some(destinos[0].clone())
        } else {
            None
        };
        let destinos_campo = (destinos.len() > 1).then(|| destinos.clone());
        let retirar = if retirados.len() == 1 {
            Some(retirados[0].clone())
        } else {
            None
        };
        let retirar_campo = (retirados.len() > 1).then(|| retirados.clone());
        Previa {
            bloco: numero.to_owned(),
            tipo: Some(pedido.tipo),
            unidade,
            destino,
            destinos: destinos_campo,
            retirar,
            retirar_destinos: retirar_campo,
            descricao_atual,
            descricao: pedido.descricao.map(str::to_owned),
            grupo_anterior,
            grupo: grupo_alvo,
            atuais: (pedido.tipo != TipoBloco::Interno).then_some(atuais),
            ja_associada,
            desfecho: if mudaria_para || mudaria_retirar || mudaria_descricao || mudaria_grupo {
                DesfechoDestino::Previa
            } else {
                DesfechoDestino::SemMudanca
            },
        }
    };
    if confirmar && previa.desfecho.mudaria() {
        let mut esperado = cadastro::ler_confirmacao(&html, numero)?;
        for d in &destinos {
            if !esperado.destinos.iter().any(|a| a.id == d.id) {
                esperado.destinos.push(d.clone());
            }
        }
        for r in &retirados {
            esperado.destinos.retain(|a| a.id != r.id);
        }
        if let Some(nova) = pedido.descricao {
            esperado.descricao = nova.to_owned();
        }
        if let Some(ref grupo_id) = previa.grupo {
            esperado.grupo = grupo_id.clone();
        }
        let submissao = submissao::derivar(
            &tela_lista.instalacao,
            &tela,
            &previa.unidade,
            pedido.tipo,
            numero,
            &esperado,
        )?;
        let antes = confirmacao::ler_detalhe_tipado(
            &tela_lista.instalacao,
            &tela_lista.url,
            &lista,
            numero,
            pedido.tipo,
            cookie,
            abertura.envio,
        )?;
        confirmacao::enviar_e_conferir(
            abertura,
            &previa.unidade,
            pedido.tipo,
            numero,
            submissao,
            &esperado,
            &antes,
        )?;
        previa.desfecho = DesfechoDestino::Alterado;
    }
    Ok(previa)
}

pub(super) fn executar(
    cli: &Cli,
    numero: &str,
    pedido: PedidoAlteracao<'_>,
    confirmar: bool,
) -> anyhow::Result<()> {
    let arquivos = configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    if confirmar {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::BlocoAlterarDestino,
            sessao.origem(),
        )?;
    }
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let previa = executar_via(
        Abertura::nova(&sessao, &colheita, &mut EnvioHttps),
        cli.unidade.as_deref(),
        numero,
        pedido,
        confirmar,
    )?;
    if cli.json {
        println!("{}", serde_json::to_string_pretty(&previa)?);
    } else if confirmar {
        if let Some(destino) = &previa.destino
            && previa.retirar.is_none()
            && previa.retirar_destinos.is_none()
            && previa.descricao.is_none()
        {
            println!(
                "IES: bloco {} na unidade de origem {:?}: {} (ID {}); {}.",
                previa.bloco,
                previa.unidade,
                destino.nome,
                destino.id,
                if previa.desfecho.alterado() {
                    "destino acrescentado e conferido"
                } else {
                    "já associada; nada gravado"
                },
            );
        } else {
            println!(
                "IES: bloco {} ({}) na unidade de origem {:?}: {}.",
                previa.bloco,
                previa.tipo.unwrap_or(TipoBloco::Assinatura).rotulo(),
                previa.unidade,
                if previa.desfecho.alterado() {
                    "alterado e conferido"
                } else {
                    "já estava no estado pedido; nada gravado"
                },
            );
        }
    } else if let Some(destino) = &previa.destino
        && previa.retirar.is_none()
        && previa.retirar_destinos.is_none()
        && previa.descricao.is_none()
    {
        println!(
            "IES: prévia bloco {} na unidade de origem {:?}: {} (ID {}); {}; nenhuma alteração enviada.",
            previa.bloco,
            previa.unidade,
            destino.nome,
            destino.id,
            if previa.ja_associada == Some(true) {
                "já associada"
            } else {
                "acrescentaria"
            },
        );
    } else {
        println!(
            "IES: prévia bloco {} ({}) na unidade de origem {:?}: {}; nenhuma alteração enviada.",
            previa.bloco,
            previa.tipo.unwrap_or(TipoBloco::Assinatura).rotulo(),
            previa.unidade,
            if previa.desfecho.mudaria() {
                "aplicaria alterações"
            } else {
                "já está no estado pedido"
            },
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escolha_exata_nao_aceita_unico_parcial_nem_ambiguo() {
        let itens = vec![("007".into(), "ABC - Área".into())];
        for termo in ["ABC", "área", "ABC - Área"] {
            assert_eq!(escolher(termo, &itens).unwrap().id, "007");
        }
        assert!(matches!(
            escolher("AB", &itens),
            Err(ErroDestino::DestinoNaoOferecido)
        ));
        let mut dois = itens;
        dois.push(("7".into(), "ABC - Outra".into()));
        assert!(matches!(
            escolher("ABC", &dois),
            Err(ErroDestino::DestinoAmbiguo)
        ));
    }

    #[test]
    fn previa_preserva_rotulo_e_id_lexical() {
        let atuais = vec![UnidadeAtual {
            id: "007".into(),
            nome: "Anterior".into(),
        }];
        for (id, ja, nome) in [("007", true, "Anterior"), ("7", false, "Novo")] {
            let previa = projetar(
                "10",
                "ORIGEM".into(),
                atuais.clone(),
                UnidadeAtual {
                    id: id.into(),
                    nome: "Novo".into(),
                },
            );
            let destino = previa.destino.expect("destino");
            assert_eq!(destino.id, id);
            assert_eq!(destino.nome, nome);
            assert_eq!(previa.ja_associada, Some(ja));
            assert_eq!(previa.desfecho.mudaria(), !ja);
            assert!(!previa.desfecho.alterado());
            assert_eq!(previa.atuais, Some(atuais.clone()));
        }
    }
}
