//! Alteração de um campo cadastral (#877).
//! Confirmação na bancada e no perfil público de assunto observado no PEN3.
use super::tela::{
    ALTERAR_CADASTRO, ajustar_assunto_pen3, espacos, normalizar_quebras, pares_de_alteracao,
};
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

#[path = "alteracao_assunto.rs"]
mod assunto;

const ORIGEM_ASSUNTOS_PEN3: &str = "https://sei.orgao3.tramita.processoeletronico.gov.br/sei";

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
enum ErroAlterar {
    OrigemNaoAutorizada,
    Abertura(#[from] ErroProcessoObter),
    Propriedades(#[from] ErroPropriedades),
    Interessado(#[from] crate::processo_criar_interessados::ErroInteressado),
    Assunto(#[from] assunto::ErroAssunto),
    AlteracaoNaoOferecida,
    Tela(#[from] FalhaDaTela),
    CharsetNaoSuportado,
    Formulario(#[from] ErroSubmissaoFormulario),
    ActionForaDaInstalacao,
    ActionRecusada(#[from] EnderecoRecusado),
    EscritaAindaNaoValidada,
    CadastroForaDoPerfilSintetico,
    AssuntoAusente,
    UltimoAssunto,
    RemocaoDeAssuntoProtegida,
    NaoConfirmadoPorDivergencia(Option<ErroSubmissaoFormulario>),
    NaoConfirmadoPorFalhaDeLeitura {
        envio: Option<ErroSubmissaoFormulario>,
        leitura: Box<ErroProcessoObter>,
    },
}

fn exigir_origem_de_confirmacao(origem: &str, campo: Campo<'_>) -> Result<(), ErroAlterar> {
    if origem == "https://sei.test/sei" || campo.perfil_assunto_pen3(origem) {
        Ok(())
    } else {
        Err(ErroAlterar::EscritaAindaNaoValidada)
    }
}

#[derive(Clone, Copy)]
enum Campo<'a> {
    Especificacao,
    Observacao,
    RetirarInteressado,
    IncluirInteressado(&'a str),
    IncluirAssunto(&'a str),
    RetirarAssunto,
}

impl Campo<'_> {
    fn perfil_assunto_pen3(self, origem: &str) -> bool {
        origem == ORIGEM_ASSUNTOS_PEN3
            && matches!(self, Self::IncluirAssunto(_) | Self::RetirarAssunto)
    }

    fn anterior(self, cadastro: &PropriedadesLidas, pedida: &str) -> String {
        match self {
            Self::Especificacao => cadastro.especificacao.clone(),
            Self::Observacao => normalizar_quebras(&cadastro.observacoes),
            Self::RetirarInteressado | Self::IncluirInteressado(_) => cadastro
                .interessados
                .iter()
                .find(|i| i.id == pedida)
                .map_or_else(String::new, |i| i.id.clone()),
            Self::IncluirAssunto(_) | Self::RetirarAssunto => cadastro
                .assuntos
                .iter()
                .find(|a| a.id == pedida)
                .map_or_else(String::new, |a| a.id.clone()),
        }
    }

    fn necessaria(self, anterior: &str, pedida: &str) -> bool {
        match self {
            Self::RetirarInteressado | Self::RetirarAssunto => !anterior.is_empty(),
            Self::IncluirInteressado(_) | Self::IncluirAssunto(_) => anterior.is_empty(),
            Self::Especificacao | Self::Observacao => anterior != pedida,
        }
    }

    fn atualizar(
        self,
        cadastro: &mut PropriedadesLidas,
        pedida: &str,
    ) -> Result<(), ErroPropriedades> {
        match self {
            Self::Especificacao => pedida.clone_into(&mut cadastro.especificacao),
            Self::Observacao => pedida.clone_into(&mut cadastro.observacoes),
            Self::RetirarInteressado => cadastro.interessados.retain(|i| i.id != pedida),
            Self::RetirarAssunto => cadastro.assuntos.retain(|a| a.id != pedida),
            Self::IncluirInteressado(nome) => cadastro.interessados.push(super::Interessado {
                id: pedida.to_owned(),
                nome: espacos(nome),
            }),
            Self::IncluirAssunto(rotulo) => cadastro
                .assuntos
                .push(super::tela::assunto_de_opcao(pedida, &espacos(rotulo))?),
        }
        Ok(())
    }
}

fn preparar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    nup: &str,
    id: &str,
    campo: Campo<'_>,
    pedida: &str,
    unidade: Option<&str>,
) -> Result<(PropriedadesLidas, SubmissaoDerivada), ErroAlterar> {
    let antes = ler_propriedades(tela.html, nup, id, FonteDasPropriedades::Alterar)?;
    if matches!(campo, Campo::RetirarAssunto) {
        if !antes.assuntos.iter().any(|a| a.id == pedida) {
            return Err(ErroAlterar::AssuntoAusente);
        }
        if antes.assuntos.iter().all(|a| a.id == pedida) {
            return Err(ErroAlterar::UltimoAssunto);
        }
        // Até interpretar a proteção publicada, recusar qualquer declaração de bloqueio.
        if tela.html.contains("arrAssuntosNegados.push") {
            return Err(ErroAlterar::RemocaoDeAssuntoProtegida);
        }
    }
    let mut pares = match campo {
        Campo::Especificacao => {
            pares_de_alteracao(tela.html, pedida, None, None, None, None, None)?
        }
        Campo::Observacao => pares_de_alteracao(
            tela.html,
            &antes.especificacao,
            Some(pedida),
            None,
            None,
            None,
            None,
        )?,
        Campo::RetirarInteressado => pares_de_alteracao(
            tela.html,
            &antes.especificacao,
            None,
            Some(pedida),
            None,
            None,
            None,
        )?,
        Campo::IncluirInteressado(nome) => pares_de_alteracao(
            tela.html,
            &antes.especificacao,
            None,
            None,
            Some((pedida, nome)),
            None,
            None,
        )?,
        Campo::IncluirAssunto(rotulo) => pares_de_alteracao(
            tela.html,
            &antes.especificacao,
            None,
            None,
            None,
            Some((pedida, rotulo)),
            None,
        )?,
        Campo::RetirarAssunto => pares_de_alteracao(
            tela.html,
            &antes.especificacao,
            None,
            None,
            None,
            None,
            Some(pedida),
        )?,
    };
    if campo.perfil_assunto_pen3(&instalacao.url_base()) {
        if antes.nivel_de_acesso != super::NivelDeAcesso::Publico
            || antes.id_hipotese_legal.is_some()
            || !antes.interessados.is_empty()
            || !antes.observacoes.is_empty()
        {
            return Err(ErroAlterar::CadastroForaDoPerfilSintetico);
        }
        let inclusao = matches!(campo, Campo::IncluirAssunto(_))
            && !antes.assuntos.iter().any(|a| a.id == pedida);
        ajustar_assunto_pen3(tela.html, inclusao.then_some(pedida), &mut pares)?;
    }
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
    pedida: String,
    necessaria: bool,
    confirmado: bool,
    alterado: bool,
    reconciliado_por_leitura: bool,
    requisicoes: u8,
}

// Uma escrita, sem retry; sucesso somente após leitura independente.
fn enviar_e_reler<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    numero: &NumeroProcesso,
    unidade: Option<&str>,
    indice: &IndiceLocal,
    rede: &mut Contador<'_, V>,
    submissao: SubmissaoDerivada,
    (id, esperado): (&str, &PropriedadesLidas),
) -> Result<bool, ErroAlterar> {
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
    let relido = match obter_processo(sessao, &requisicao, indice, rede) {
        Ok(relido) => relido,
        Err(leitura) => {
            return Err(ErroAlterar::NaoConfirmadoPorFalhaDeLeitura {
                envio: falha,
                leitura: Box::new(leitura),
            });
        }
    };
    if relido.arvore.processo.id != id
        || !matches!(relido.propriedades, Propriedades::Lidas(lidas) if lidas.as_ref() == esperado)
    {
        return Err(ErroAlterar::NaoConfirmadoPorDivergencia(falha));
    }
    Ok(falha.is_some())
}

fn prever<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    numero: &NumeroProcesso,
    alteracao: (Campo<'_>, &str),
    confirmar: bool,
    unidade: Option<&str>,
    indice: &IndiceLocal,
    envio: &mut V,
) -> Result<Previa, ErroAlterar> {
    let (campo, pedida) = alteracao;
    if confirmar {
        exigir_origem_de_confirmacao(sessao.origem, campo)?;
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
    // Conferir a identidade antes de consultar o autocomplete. A consulta passa
    // pelo mesmo Contador das outras requisições; o contador da criação não é somado.
    let resolvido = if matches!(campo, Campo::IncluirInteressado(_)) {
        let _ = ler_propriedades(
            tela.html,
            numero.as_str(),
            &id,
            FonteDasPropriedades::Alterar,
        )?;
        let mut consultas = 0;
        let mut contatos = crate::processo_criar_interessados::resolver(
            &mut rede,
            &instalacao,
            &tela,
            &acoes.cookie,
            &[pedida.to_owned()],
            &mut consultas,
        )?;
        Some(
            contatos
                .pop()
                .ok_or(crate::processo_criar_interessados::ErroInteressado::NaoOferecido)?,
        )
    } else if matches!(campo, Campo::IncluirAssunto(_)) {
        let _ = ler_propriedades(
            tela.html,
            numero.as_str(),
            &id,
            FonteDasPropriedades::Alterar,
        )?;
        Some(assunto::resolver(
            &mut rede,
            &instalacao,
            &tela,
            &acoes.cookie,
            pedida,
        )?)
    } else {
        None
    };
    let (campo, pedida) = match &resolvido {
        Some((id, rotulo)) if matches!(campo, Campo::IncluirAssunto(_)) => {
            (Campo::IncluirAssunto(rotulo), id.as_str())
        }
        Some((id, nome)) => (Campo::IncluirInteressado(nome.as_str()), id.as_str()),
        None => (campo, pedida),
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
        campo.atualizar(&mut esperado, pedida)?;
        reconciliado_por_leitura = enviar_e_reler(
            sessao,
            numero,
            unidade,
            indice,
            &mut rede,
            submissao,
            (&id, &esperado),
        )?;
    }
    Ok(Previa {
        id,
        anterior,
        pedida: pedida.to_owned(),
        necessaria,
        confirmado: confirmar,
        alterado: confirmar && necessaria,
        reconciliado_por_leitura,
        requisicoes: rede.feitas(),
    })
}

fn imprimir_humano(nup: &str, rotulo: &str, campo: Campo<'_>, previa: &Previa) {
    let necessaria = previa.necessaria;
    let pedida = &previa.pedida;
    if matches!(campo, Campo::RetirarInteressado) {
        if previa.alterado {
            println!("Processo {nup}: interessado retirado e relido.");
        } else if necessaria {
            println!("Prévia: retirar interessado {pedida:?}. Nenhuma escrita.");
        } else {
            println!("Interessado {pedida:?} ausente. Nenhuma escrita.");
        }
    } else if matches!(campo, Campo::RetirarAssunto) {
        if previa.alterado {
            println!("Processo {nup}: assunto retirado e relido.");
        } else {
            println!("Prévia: retirar assunto {pedida:?}. Nenhuma escrita.");
        }
    } else if matches!(campo, Campo::IncluirInteressado(_)) {
        if previa.alterado {
            println!("Processo {nup}: interessado incluído e relido.");
        } else if necessaria {
            println!("Prévia: incluir interessado {pedida:?}. Nenhuma escrita.");
        } else {
            println!("Interessado {pedida:?} já presente. Nenhuma escrita.");
        }
    } else if previa.alterado {
        println!("Processo {nup}: {rotulo} alterada e relida.");
    } else if previa.confirmado {
        println!("Processo {nup}: {rotulo} já igual, confirmada sem escrita.");
    } else if necessaria {
        println!(
            "Prévia de alteração no processo {}: {:?} → {:?}. Nenhuma escrita.",
            nup, previa.anterior, pedida
        );
    } else {
        println!("Processo {}: {rotulo} já igual. Nenhuma escrita.", nup);
    }
}

pub(crate) fn tentar_alterar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Processo(Processo {
        acao:
            Some(ProcessoAcao::Alterar {
                numero,
                especificacao,
                observacao,
                retirar_interessado,
                incluir_interessado,
                incluir_assunto,
                retirar_assunto,
                confirmar,
            }),
        ..
    }) = &cli.command
    else {
        return None;
    };
    let (campo, pedida, chave_anterior, chave_pedida, rotulo) = match (
        especificacao,
        observacao,
        retirar_interessado,
        incluir_interessado,
        incluir_assunto,
        retirar_assunto,
    ) {
        (Some(texto), None, None, None, None, None) => (
            Campo::Especificacao,
            texto.clone(),
            "especificacao_anterior",
            "especificacao_pedida",
            "especificação",
        ),
        (None, Some(texto), None, None, None, None) => (
            Campo::Observacao,
            normalizar_quebras(texto),
            "observacao_anterior",
            "observacao_pedida",
            "observação",
        ),
        (None, None, Some(id), None, None, None) => (
            Campo::RetirarInteressado,
            id.clone(),
            "interessado_anterior",
            "interessado_id",
            "retirada de interessado",
        ),
        (None, None, None, Some(nome), None, None) => (
            Campo::IncluirInteressado(nome.as_str()),
            nome.clone(),
            "interessado_anterior",
            "interessado_id",
            "inclusão de interessado",
        ),
        (None, None, None, None, Some(codigo), None) => (
            Campo::IncluirAssunto(codigo),
            codigo.clone(),
            "assunto_anterior",
            "assunto_id",
            "inclusão de assunto",
        ),
        (None, None, None, None, None, Some(id)) => (
            Campo::RetirarAssunto,
            id.clone(),
            "assunto_anterior",
            "assunto_id",
            "retirada de assunto",
        ),
        _ => return Some(Err(anyhow::anyhow!("Exige exatamente um campo cadastral"))),
    };
    let nup = numero.as_str();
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
            let necessaria = previa.necessaria;
            let pedida = &previa.pedida;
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
            } else {
                imprimir_humano(nup, rotulo, campo, &previa);
            }
            Ok(())
        },
    ))
}

// A confirmação do alvo usa identidade do formulário e da action, não o texto.
#[cfg(test)]
mod tests;
