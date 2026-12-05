//! Alteração de um campo cadastral (#877).
//! Confirmação experimental restrita à bancada sintética.
use super::tela::{ALTERAR_CADASTRO, normalizar_quebras, pares_de_alteracao};
use super::{ErroPropriedades, FonteDasPropriedades, PropriedadesLidas, ler_propriedades};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::EnderecoRecusado;
use crate::arvore_processo::{conferir_endereco_relativo, ler_link_das_propriedades};
use crate::formulario_web::{
    ErroSubmissaoFormulario, SubmissaoDerivada, TelaServida, derivar_submissao,
    enviar_submissao_via,
};
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::processo::NumeroProcesso;
use crate::processo_concluir::escrita::{Contador, FalhaDaTela, leitura, obter_tela};
use crate::processo_obter::{
    EnvioDoProcesso, ErroProcessoObter, Propriedades, SessaoDoProcesso, abrir_para_escrever,
    obter_processo,
};
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use crate::{Cli, Domain, Processo, ProcessoAcao};
use serde_json::json;

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
enum ErroAlterar {
    OrigemNaoAutorizada,
    Abertura(#[from] ErroProcessoObter),
    Propriedades(#[from] ErroPropriedades),
    AlteracaoNaoOferecida,
    Tela(#[from] FalhaDaTela),
    CharsetNaoSuportado,
    Formulario(#[from] ErroSubmissaoFormulario),
    ActionForaDaInstalacao,
    ActionRecusada(#[from] EnderecoRecusado),
    EscritaAindaNaoValidada,
    CadastroForaDoPerfilSintetico,
    NaoConfirmadoPorDivergencia(Option<ErroSubmissaoFormulario>),
    NaoConfirmadoPorFalhaDeLeitura {
        envio: Option<ErroSubmissaoFormulario>,
        leitura: Box<ErroProcessoObter>,
    },
}

fn exigir_origem_sintetica(origem: &str) -> Result<(), ErroAlterar> {
    if origem == "https://sei.test/sei" {
        Ok(())
    } else {
        Err(ErroAlterar::EscritaAindaNaoValidada)
    }
}

#[derive(Clone, Copy)]
enum Campo {
    Especificacao,
    Observacao,
    RetirarInteressado,
}

impl Campo {
    fn anterior(self, cadastro: &PropriedadesLidas, pedida: &str) -> String {
        match self {
            Self::Especificacao => cadastro.especificacao.clone(),
            Self::Observacao => normalizar_quebras(&cadastro.observacoes),
            Self::RetirarInteressado => cadastro
                .interessados
                .iter()
                .find(|i| i.id == pedida)
                .map_or_else(String::new, |i| i.id.clone()),
        }
    }

    fn necessaria(self, anterior: &str, pedida: &str) -> bool {
        match self {
            Self::RetirarInteressado => !anterior.is_empty(),
            _ => anterior != pedida,
        }
    }

    fn atualizar(self, cadastro: &mut PropriedadesLidas, pedida: &str) {
        match self {
            Self::Especificacao => pedida.clone_into(&mut cadastro.especificacao),
            Self::Observacao => pedida.clone_into(&mut cadastro.observacoes),
            Self::RetirarInteressado => cadastro.interessados.retain(|i| i.id != pedida),
        }
    }
}

fn preparar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    nup: &str,
    id: &str,
    campo: Campo,
    pedida: &str,
    unidade: Option<&str>,
) -> Result<(PropriedadesLidas, SubmissaoDerivada), ErroAlterar> {
    let antes = ler_propriedades(tela.html, nup, id, FonteDasPropriedades::Alterar)?;
    let pares = match campo {
        Campo::Especificacao => pares_de_alteracao(tela.html, pedida, None, None)?,
        Campo::Observacao => {
            pares_de_alteracao(tela.html, &antes.especificacao, Some(pedida), None)?
        }
        Campo::RetirarInteressado => {
            pares_de_alteracao(tela.html, &antes.especificacao, None, Some(pedida))?
        }
    };
    let refs: Vec<_> = pares.iter().map(|(n, v)| (*n, v.as_str())).collect();
    let submissao = derivar_submissao(&ALTERAR_CADASTRO, instalacao, tela, unidade, &refs)?;
    let action = submissao
        .url()
        .strip_prefix(&format!("{}/", instalacao.url_base()))
        .ok_or(ErroAlterar::ActionForaDaInstalacao)?;
    conferir_endereco_relativo(instalacao, action, AcaoDoSei::ProcedimentoAlterar, id)?;
    Ok((antes, submissao))
}

struct Previa {
    id: String,
    anterior: String,
    confirmado: bool,
    alterado: bool,
    reconciliado_por_leitura: bool,
    requisicoes: u8,
}

fn prever<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    numero: &NumeroProcesso,
    alteracao: (Campo, &str),
    confirmar: bool,
    unidade: Option<&str>,
    indice: &IndiceLocal,
    envio: &mut V,
) -> Result<Previa, ErroAlterar> {
    let (campo, pedida) = alteracao;
    if confirmar {
        exigir_origem_sintetica(sessao.origem)?;
    }
    let instalacao =
        Instalacao::interpretar(sessao.origem).ok_or(ErroAlterar::OrigemNaoAutorizada)?;
    let mut rede = Contador::novo(envio);
    let (aberto, acoes) =
        abrir_para_escrever(sessao, &leitura(numero, unidade, true), indice, &mut rede)?;
    let id = aberto.arvore.processo.id;
    let link = ler_link_das_propriedades(&instalacao, &acoes.html_da_arvore, &id)?
        .filter(|link| link.fonte == FonteDasPropriedades::Alterar)
        .ok_or(ErroAlterar::AlteracaoNaoOferecida)?;
    let (html, mime) = obter_tela(&mut rede, &acoes.cookie, link.as_str())?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&mime)
        .ok_or(ErroAlterar::CharsetNaoSuportado)?;
    let tela = TelaServida {
        url: link.as_str(),
        html: &html,
        codificacao,
    };
    let (antes, submissao) = preparar(
        &instalacao,
        &tela,
        numero.as_str(),
        &id,
        campo,
        pedida,
        aberto.unidade.as_deref(),
    )?;
    let anterior = campo.anterior(&antes, pedida);
    let necessaria = campo.necessaria(&anterior, pedida);
    let mut reconciliado_por_leitura = false;
    if confirmar
        && (antes.nivel_de_acesso != super::NivelDeAcesso::Publico
            || antes.id_hipotese_legal.is_some())
    {
        return Err(ErroAlterar::CadastroForaDoPerfilSintetico);
    }
    if confirmar && necessaria {
        let mut esperado = antes.clone();
        campo.atualizar(&mut esperado, pedida);
        // O retorno do POST é intermediário; não seguir Location nem repetir.
        let mut tentou = false;
        let resposta = enviar_submissao_via(submissao, sessao.cookie, |submissao, cookie| {
            tentou = true;
            rede.post(submissao, cookie)
        });
        let falha = match resposta {
            Err(erro) if !tentou => return Err(ErroAlterar::Formulario(erro)),
            Err(erro) => Some(erro),
            Ok(_) => None,
        };
        let mut requisicao = leitura(numero, unidade, true);
        requisicao.propriedades = true;
        let relido = match obter_processo(sessao, &requisicao, indice, &mut rede) {
            Ok(relido) => relido,
            Err(leitura) => {
                return Err(ErroAlterar::NaoConfirmadoPorFalhaDeLeitura {
                    envio: falha,
                    leitura: Box::new(leitura),
                });
            }
        };
        if relido.arvore.processo.id != id
            || !matches!(relido.propriedades, Propriedades::Lidas(lidas) if *lidas == esperado)
        {
            return Err(ErroAlterar::NaoConfirmadoPorDivergencia(falha));
        }
        reconciliado_por_leitura = falha.is_some();
    }
    Ok(Previa {
        id,
        anterior,
        confirmado: confirmar,
        alterado: confirmar && necessaria,
        reconciliado_por_leitura,
        requisicoes: rede.feitas(),
    })
}

pub(crate) fn tentar_alterar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Processo(Processo {
        acao:
            Some(ProcessoAcao::Alterar {
                numero,
                especificacao,
                observacao,
                retirar_interessado,
                confirmar,
            }),
        ..
    }) = &cli.command
    else {
        return None;
    };
    let (campo, pedida, chave_anterior, chave_pedida, rotulo) =
        match (especificacao, observacao, retirar_interessado) {
            (Some(texto), None, None) => (
                Campo::Especificacao,
                texto.clone(),
                "especificacao_anterior",
                "especificacao_pedida",
                "especificação",
            ),
            (None, Some(texto), None) => (
                Campo::Observacao,
                normalizar_quebras(texto),
                "observacao_anterior",
                "observacao_pedida",
                "observação",
            ),
            (None, None, Some(id)) => (
                Campo::RetirarInteressado,
                id.clone(),
                "interessado_anterior",
                "interessado_id",
                "retirada de interessado",
            ),
            _ => return Some(Err(anyhow::anyhow!("Exige exatamente um campo cadastral"))),
        };
    Some(crate::processo_concluir_cli::com_sessao(
        cli,
        |sessao, indice| {
            let previa = prever(
                sessao,
                numero,
                (campo, &pedida),
                *confirmar,
                cli.unidade.as_deref(),
                indice,
                &mut EnvioHttps,
            )?;
            let necessaria = campo.necessaria(&previa.anterior, &pedida);
            if cli.json {
                let mut valor = json!({
                    "numero": numero.as_str(),
                    "id_procedimento": previa.id,
                    (chave_anterior): previa.anterior,
                    (chave_pedida): pedida,
                    "alteracao_necessaria": necessaria,
                    "alterado": previa.alterado,
                    "confirmado": previa.confirmado,
                    "reconciliado_por_leitura": previa.reconciliado_por_leitura,
                    "origem": "web",
                    "requisicoes": previa.requisicoes,
                });
                crate::indice_local::anexar_avisos(&mut valor, indice);
                println!("{valor}");
            } else if matches!(campo, Campo::RetirarInteressado) {
                if previa.alterado {
                    println!(
                        "Processo {}: interessado retirado e relido.",
                        numero.as_str()
                    );
                } else if necessaria {
                    println!("Prévia: retirar interessado {pedida:?}. Nenhuma escrita.");
                } else {
                    println!("Interessado {pedida:?} ausente. Nenhuma escrita.");
                }
            } else if previa.alterado {
                println!("Processo {}: {rotulo} alterada e relida.", numero.as_str());
            } else if previa.confirmado {
                println!(
                    "Processo {}: {rotulo} já igual, confirmada sem escrita.",
                    numero.as_str()
                );
            } else if necessaria {
                println!(
                    "Prévia de alteração no processo {}: {:?} → {:?}. Nenhuma escrita.",
                    numero.as_str(),
                    previa.anterior,
                    pedida
                );
            } else {
                println!(
                    "Processo {}: {rotulo} já igual. Nenhuma escrita.",
                    numero.as_str()
                );
            }
            Ok(())
        },
    ))
}

// A confirmação do alvo usa identidade do formulário e da action, não o texto.
#[cfg(test)]
mod tests;
