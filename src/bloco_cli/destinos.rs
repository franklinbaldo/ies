//! Alteração de bloco (#876): descrição e destinos em assinatura, reunião e interno.
mod ajax;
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
use cadastro::{CadastroConfirmacao, UnidadeAtual};

const CONSULTA: ConsultaAjax = ConsultaAjax {
    acao_ajax: crate::acao_do_sei::AcaoAjaxDoSei::UnidadeAutoCompletarOutras,
    campos: &["palavras_pesquisa"],
    efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
        evidencia: "PEN3/UnB: POST consultivo; corpo derivado do Todos, não capturado",
    },
};

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
enum ErroDestino {
    Leitura(#[from] FalhaLeitura),
    Transporte(#[from] FalhaTransporte),
    Cadastro(#[from] cadastro::ErroCadastro),
    Submissao(#[from] ErroSubmissaoFormulario),
    Consulta(#[from] FalhaDaConsulta),
    Releitura(#[from] confirmacao::ErroReleitura),
    CharsetNaoSuportado,
    AutocompleteNaoDeclarado,
    DestinoNaoOferecido,
    DestinoAmbiguo,
    EstadoNaoGerado,
    InternoSemDestinos,
    DescricaoInvalida,
    DestinoConflitante,
}

pub(super) struct PedidoAlteracaoBloco<'a> {
    pub(super) tipo: TipoBloco,
    pub(super) numero: &'a str,
    pub(super) descricao: Option<&'a str>,
    pub(super) para: &'a [String],
    pub(super) remover_para: &'a [String],
    pub(super) confirmar: bool,
}

#[derive(serde::Serialize)]
struct PreviaLegada {
    bloco: String,
    unidade: String,
    destino: UnidadeAtual,
    atuais: Vec<UnidadeAtual>,
    ja_associada: bool,
    mudaria: bool,
    alterado: bool,
}

#[derive(serde::Serialize)]
struct PreviaEstendida {
    bloco: String,
    tipo: TipoBloco,
    unidade: String,
    descricao_anterior: String,
    descricao: String,
    atuais: Vec<UnidadeAtual>,
    destinos: Vec<UnidadeAtual>,
    destinos_acrescentados: Vec<UnidadeAtual>,
    destinos_removidos: Vec<UnidadeAtual>,
    mudaria: bool,
    alterado: bool,
}

enum ResultadoAlteracao {
    Legado(PreviaLegada),
    Estendido(PreviaEstendida),
}

impl ResultadoAlteracao {
    fn mudaria(&self) -> bool {
        match self {
            Self::Legado(p) => p.mudaria,
            Self::Estendido(p) => p.mudaria,
        }
    }

    fn alterado(&self) -> bool {
        match self {
            Self::Legado(p) => p.alterado,
            Self::Estendido(p) => p.alterado,
        }
    }
}

fn chave(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn normalizar_quebras(texto: &str) -> String {
    texto.replace("\r\n", "\n").replace('\r', "\n")
}

fn escolher(para: &str, itens: &[(String, String)]) -> Result<UnidadeAtual, ErroDestino> {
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

fn escolher_existente(
    termo: &str,
    atuais: &[UnidadeAtual],
) -> Result<Option<UnidadeAtual>, ErroDestino> {
    let chave_termo = chave(termo);
    let mut exatos = atuais.iter().filter(|atual| {
        atual.id == termo
            || chave(&atual.nome) == chave_termo
            || atual
                .nome
                .split_once(" - ")
                .is_some_and(|(sigla, nome)| chave(sigla) == chave_termo || chave(nome) == chave_termo)
    });
    let Some(primeiro) = exatos.next() else {
        return Ok(None);
    };
    if exatos.next().is_some() {
        return Err(ErroDestino::DestinoAmbiguo);
    }
    Ok(Some(primeiro.clone()))
}

fn projetar(
    numero: &str,
    unidade: String,
    atuais: Vec<UnidadeAtual>,
    destino: UnidadeAtual,
) -> PreviaLegada {
    let existente = atuais.iter().find(|atual| atual.id == destino.id);
    let ja_associada = existente.is_some();
    let destino = existente.cloned().unwrap_or(destino);
    PreviaLegada {
        bloco: numero.to_owned(),
        unidade,
        destino,
        atuais,
        ja_associada,
        mudaria: !ja_associada,
        alterado: false,
    }
}

fn validar_pedido(pedido: &PedidoAlteracaoBloco<'_>) -> Result<(), ErroDestino> {
    if pedido.tipo == TipoBloco::Interno
        && (!pedido.para.is_empty() || !pedido.remover_para.is_empty())
    {
        return Err(ErroDestino::InternoSemDestinos);
    }
    if let Some(descricao) = pedido.descricao
        && (descricao.trim().is_empty() || descricao.as_bytes().contains(&0))
    {
        return Err(ErroDestino::DescricaoInvalida);
    }
    Ok(())
}

fn consultar_destinos<V: EnvioDoControle>(
    envio: &mut V,
    instalacao: &crate::instalacao::Instalacao,
    tela: &TelaServida<'_>,
    cookie: &str,
    termos: &[String],
) -> Result<Vec<UnidadeAtual>, ErroDestino> {
    if termos.is_empty() {
        return Ok(Vec::new());
    }
    let declarada = ajax::url_publicada(tela.html).ok_or(ErroDestino::AutocompleteNaoDeclarado)?;
    let mut resolvidos = Vec::with_capacity(termos.len());
    for termo in termos {
        let consulta = derivar_consulta_ajax(
            &CONSULTA,
            instalacao,
            tela,
            &declarada,
            &[("palavras_pesquisa", termo.as_str())],
        )?;
        let itens = ler_resposta_da_consulta(envio.post(consulta, cookie)?)?;
        let escolhido = escolher(termo, &itens)?;
        if !resolvidos.iter().any(|u: &UnidadeAtual| u.id == escolhido.id) {
            resolvidos.push(escolhido);
        }
    }
    Ok(resolvidos)
}

fn planejar_estendido(
    pedido: &PedidoAlteracaoBloco<'_>,
    unidade: String,
    atual: &CadastroConfirmacao,
    candidatos_para: Vec<UnidadeAtual>,
) -> Result<(PreviaEstendida, CadastroConfirmacao), ErroDestino> {
    let atuais_aparados: Vec<UnidadeAtual> = atual
        .destinos
        .iter()
        .map(|d| UnidadeAtual {
            id: d.id.clone(),
            nome: d.nome.trim().to_owned(),
        })
        .collect();
    let mut removidos = Vec::new();
    for termo in pedido.remover_para {
        if let Some(achado) = escolher_existente(termo, &atuais_aparados)?
            && !removidos.iter().any(|r: &UnidadeAtual| r.id == achado.id)
        {
            removidos.push(achado);
        }
    }
    if candidatos_para
        .iter()
        .any(|novo| removidos.iter().any(|rem| rem.id == novo.id))
    {
        return Err(ErroDestino::DestinoConflitante);
    }
    let mut acrescentados = Vec::new();
    for candidato in candidatos_para {
        if !atuais_aparados.iter().any(|a| a.id == candidato.id) {
            acrescentados.push(candidato);
        }
    }
    let mut destinos_literais: Vec<UnidadeAtual> = atual
        .destinos
        .iter()
        .filter(|d| !removidos.iter().any(|r| r.id == d.id))
        .cloned()
        .collect();
    for novo in &acrescentados {
        destinos_literais.push(novo.clone());
    }
    let destinos_aparados: Vec<UnidadeAtual> = destinos_literais
        .iter()
        .map(|d| UnidadeAtual {
            id: d.id.clone(),
            nome: d.nome.trim().to_owned(),
        })
        .collect();
    let desc_anterior = normalizar_quebras(&atual.descricao);
    let desc_pedida = pedido
        .descricao
        .map_or_else(|| desc_anterior.clone(), normalizar_quebras);
    let mudou_desc = desc_pedida != desc_anterior;
    let mudou_destinos = !acrescentados.is_empty() || !removidos.is_empty();
    let mudaria = mudou_desc || mudou_destinos;
    let esperado = CadastroConfirmacao {
        campo_descricao: atual.campo_descricao,
        descricao: desc_pedida.clone(),
        grupo: atual.grupo.clone(),
        destinos: destinos_literais,
    };
    let previa = PreviaEstendida {
        bloco: pedido.numero.to_owned(),
        tipo: pedido.tipo,
        unidade,
        descricao_anterior: desc_anterior,
        descricao: desc_pedida,
        atuais: atuais_aparados,
        destinos: destinos_aparados,
        destinos_acrescentados: acrescentados,
        destinos_removidos: removidos,
        mudaria,
        alterado: false,
    };
    Ok((previa, esperado))
}

fn executar_via<V: EnvioDoControle>(
    mut abertura: Abertura<'_, '_, V>,
    unidade_esperada: Option<&str>,
    pedido: &PedidoAlteracaoBloco<'_>,
) -> Result<ResultadoAlteracao, ErroDestino> {
    validar_pedido(pedido)?;
    let sessao = abertura.sessao;
    let (unidade, aberta) = abertura.lista(pedido.tipo, unidade_esperada)?;
    let super::abertura::ListaAberta {
        tela: tela_lista,
        lista,
        ..
    } = aberta;
    let cookie = sessao.cookie().valor()?;
    let url = lista
        .url_de_alteracao_tipada(&tela_lista.instalacao, &tela_lista.url, pedido.numero, pedido.tipo)
        .map_err(FalhaLeitura::from)?;
    // Política da bancada, não uma regra inferida para instalações SEI.
    if sessao.origem() == "https://sei.test/sei"
        && !lista.lista.itens.iter().any(|linha| {
            linha.numero == pedido.numero
                && linha.estado == crate::bloco_estado::EstadoDoBloco::Gerado
        })
    {
        return Err(ErroDestino::EstadoNaoGerado);
    }
    let resposta = abertura.envio.get(&url, cookie)?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&resposta.mime)
        .ok_or(ErroDestino::CharsetNaoSuportado)?;
    let html = transporte::decodificar_resposta(resposta)?;
    let tela = TelaServida {
        url: &url,
        html: &html,
        codificacao,
    };
    let modo_legado = pedido.tipo == TipoBloco::Assinatura
        && pedido.descricao.is_none()
        && pedido.remover_para.is_empty()
        && pedido.para.len() == 1;
    if modo_legado {
        let atuais = cadastro::ler(&html, pedido.numero)?;
        let candidatos = consultar_destinos(
            abertura.envio,
            &tela_lista.instalacao,
            &tela,
            cookie,
            pedido.para,
        )?;
        let escolhido = candidatos
            .into_iter()
            .next()
            .ok_or(ErroDestino::DestinoNaoOferecido)?;
        let mut previa = projetar(pedido.numero, unidade, atuais, escolhido);
        if pedido.confirmar && previa.mudaria {
            let mut esperado = cadastro::ler_confirmacao(&html, pedido.numero)?;
            esperado.destinos.push(previa.destino.clone());
            let submissao = submissao::derivar(
                &tela_lista.instalacao,
                &tela,
                &previa.unidade,
                pedido.numero,
                pedido.tipo,
                &esperado,
            )?;
            let antes = confirmacao::ler_detalhe_tipado(
                &tela_lista.instalacao,
                &tela_lista.url,
                &lista,
                pedido.numero,
                pedido.tipo,
                cookie,
                abertura.envio,
            )?;
            confirmacao::enviar_e_conferir(
                abertura,
                &previa.unidade,
                pedido.tipo,
                pedido.numero,
                submissao,
                &esperado,
                &antes,
            )?;
            previa.alterado = true;
        }
        return Ok(ResultadoAlteracao::Legado(previa));
    }

    let atual_cadastro = cadastro::ler_confirmacao(&html, pedido.numero)?;
    let candidatos_para = consultar_destinos(
        abertura.envio,
        &tela_lista.instalacao,
        &tela,
        cookie,
        pedido.para,
    )?;
    let (mut previa, esperado) =
        planejar_estendido(pedido, unidade, &atual_cadastro, candidatos_para)?;
    if pedido.confirmar && previa.mudaria {
        let submissao = submissao::derivar(
            &tela_lista.instalacao,
            &tela,
            &previa.unidade,
            pedido.numero,
            pedido.tipo,
            &esperado,
        )?;
        let antes = confirmacao::ler_detalhe_tipado(
            &tela_lista.instalacao,
            &tela_lista.url,
            &lista,
            pedido.numero,
            pedido.tipo,
            cookie,
            abertura.envio,
        )?;
        confirmacao::enviar_e_conferir(
            abertura,
            &previa.unidade,
            pedido.tipo,
            pedido.numero,
            submissao,
            &esperado,
            &antes,
        )?;
        previa.alterado = true;
    }
    Ok(ResultadoAlteracao::Estendido(previa))
}

pub(super) fn executar(cli: &Cli, pedido: PedidoAlteracaoBloco<'_>) -> anyhow::Result<()> {
    validar_pedido(&pedido)?;
    let arquivos = configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    if pedido.confirmar {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::BlocoAlterarDestino,
            sessao.origem(),
        )?;
    }
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let resultado = executar_via(
        Abertura::nova(&sessao, &colheita, &mut EnvioHttps),
        cli.unidade.as_deref(),
        &pedido,
    )?;
    if cli.json {
        match &resultado {
            ResultadoAlteracao::Legado(previa) => {
                println!("{}", serde_json::to_string_pretty(previa)?);
            }
            ResultadoAlteracao::Estendido(previa) => {
                println!("{}", serde_json::to_string_pretty(previa)?);
            }
        }
    } else {
        match &resultado {
            ResultadoAlteracao::Legado(previa) if pedido.confirmar => {
                println!(
                    "IES: bloco {} na unidade de origem {:?}: {} (ID {}); {}.",
                    previa.bloco,
                    previa.unidade,
                    previa.destino.nome,
                    previa.destino.id,
                    if previa.alterado {
                        "destino acrescentado e conferido"
                    } else {
                        "já associada; nada gravado"
                    },
                );
            }
            ResultadoAlteracao::Legado(previa) => {
                println!(
                    "IES: prévia bloco {} na unidade de origem {:?}: {} (ID {}); {}; nenhuma alteração enviada.",
                    previa.bloco,
                    previa.unidade,
                    previa.destino.nome,
                    previa.destino.id,
                    if previa.ja_associada {
                        "já associada"
                    } else {
                        "acrescentaria"
                    },
                );
            }
            ResultadoAlteracao::Estendido(previa) => {
                let acao = if resultado.alterado() {
                    "alteração confirmada e conferida"
                } else if !resultado.mudaria() {
                    "sem alterações necessárias; nada gravado"
                } else {
                    "prévia; nenhuma alteração enviada"
                };
                println!(
                    "IES: bloco {} ({}) na unidade de origem {:?}: {} (destinos finais: {}, acrescentados: {}, removidos: {}).",
                    previa.bloco,
                    previa.tipo.rotulo(),
                    previa.unidade,
                    acao,
                    previa.destinos.len(),
                    previa.destinos_acrescentados.len(),
                    previa.destinos_removidos.len(),
                );
            }
        }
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
            assert_eq!(previa.destino.id, id);
            assert_eq!(previa.destino.nome, nome);
            assert_eq!(previa.ja_associada, ja);
            assert_eq!(previa.mudaria, !ja);
            assert!(!previa.alterado);
            assert_eq!(previa.atuais, atuais);
        }
    }

    #[test]
    fn interno_recusa_destinos_antes_de_rede() {
        let pedido = PedidoAlteracaoBloco {
            tipo: TipoBloco::Interno,
            numero: "10",
            descricao: None,
            para: &["DEST".to_owned()],
            remover_para: &[],
            confirmar: false,
        };
        assert!(matches!(
            validar_pedido(&pedido),
            Err(ErroDestino::InternoSemDestinos)
        ));
    }

    #[test]
    fn planejar_estendido_combina_descricao_acrescimo_e_remocao() {
        let atual = CadastroConfirmacao {
            campo_descricao: "txaDescricao",
            descricao: "Antiga".into(),
            grupo: "null".into(),
            destinos: vec![
                UnidadeAtual {
                    id: "1".into(),
                    nome: "U1 - Unidade 1".into(),
                },
                UnidadeAtual {
                    id: "2".into(),
                    nome: "U2 - Unidade 2".into(),
                },
            ],
        };
        let para_args = vec!["U3".to_owned()];
        let rem_args = vec!["U1".to_owned()];
        let pedido = PedidoAlteracaoBloco {
            tipo: TipoBloco::Reuniao,
            numero: "50",
            descricao: Some("Nova"),
            para: &para_args,
            remover_para: &rem_args,
            confirmar: false,
        };
        let (previa, esperado) = planejar_estendido(
            &pedido,
            "ORIG".into(),
            &atual,
            vec![UnidadeAtual {
                id: "3".into(),
                nome: "U3 - Unidade 3".into(),
            }],
        )
        .unwrap();
        assert!(previa.mudaria);
        assert_eq!(previa.descricao_anterior, "Antiga");
        assert_eq!(previa.descricao, "Nova");
        assert_eq!(previa.destinos_removidos.len(), 1);
        assert_eq!(previa.destinos_removidos[0].id, "1");
        assert_eq!(previa.destinos_acrescentados.len(), 1);
        assert_eq!(previa.destinos_acrescentados[0].id, "3");
        assert_eq!(esperado.destinos.len(), 2);
        assert_eq!(esperado.destinos[0].id, "2");
        assert_eq!(esperado.destinos[1].id, "3");
    }
}
