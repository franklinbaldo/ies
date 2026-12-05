//! Alteração exclusiva de especificação (#877).
//! Confirmação experimental restrita à bancada sintética.
use super::tela::{ALTERAR_ESPECIFICACAO, pares_de_especificacao};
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

fn preparar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    nup: &str,
    id: &str,
    pedida: &str,
    unidade: Option<&str>,
) -> Result<(PropriedadesLidas, SubmissaoDerivada), ErroAlterar> {
    let antes = ler_propriedades(tela.html, nup, id, FonteDasPropriedades::Alterar)?;
    let pares = pares_de_especificacao(tela.html, pedida)?;
    let refs: Vec<_> = pares.iter().map(|(n, v)| (*n, v.as_str())).collect();
    let submissao = derivar_submissao(&ALTERAR_ESPECIFICACAO, instalacao, tela, unidade, &refs)?;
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
    pedida: &str,
    confirmar: bool,
    unidade: Option<&str>,
    indice: &IndiceLocal,
    envio: &mut V,
) -> Result<Previa, ErroAlterar> {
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
        pedida,
        aberto.unidade.as_deref(),
    )?;
    let necessaria = antes.especificacao != pedida;
    let mut reconciliado_por_leitura = false;
    if confirmar
        && (antes.nivel_de_acesso != super::NivelDeAcesso::Publico
            || antes.id_hipotese_legal.is_some())
    {
        return Err(ErroAlterar::CadastroForaDoPerfilSintetico);
    }
    if confirmar && necessaria {
        let mut esperado = antes.clone();
        pedida.clone_into(&mut esperado.especificacao);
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
        anterior: antes.especificacao,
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
                confirmar,
            }),
        ..
    }) = &cli.command
    else {
        return None;
    };
    Some(crate::processo_concluir_cli::com_sessao(
        cli,
        |sessao, indice| {
            let previa = prever(
                sessao,
                numero,
                especificacao,
                *confirmar,
                cli.unidade.as_deref(),
                indice,
                &mut EnvioHttps,
            )?;
            let necessaria = previa.anterior != *especificacao;
            if cli.json {
                let mut valor = json!({
                    "numero": numero.as_str(),
                    "id_procedimento": previa.id,
                    "especificacao_anterior": previa.anterior,
                    "especificacao_pedida": especificacao,
                    "alteracao_necessaria": necessaria,
                    "alterado": previa.alterado,
                    "confirmado": previa.confirmado,
                    "reconciliado_por_leitura": previa.reconciliado_por_leitura,
                    "origem": "web",
                    "requisicoes": previa.requisicoes,
                });
                crate::indice_local::anexar_avisos(&mut valor, indice);
                println!("{valor}");
            } else if previa.alterado {
                println!(
                    "Processo {}: especificação alterada e relida.",
                    numero.as_str()
                );
            } else if previa.confirmado {
                println!(
                    "Processo {}: especificação já igual, confirmada sem escrita.",
                    numero.as_str()
                );
            } else if necessaria {
                println!(
                    "Prévia de alteração no processo {}: {:?} → {:?}. Nenhuma escrita.",
                    numero.as_str(),
                    previa.anterior,
                    especificacao
                );
            } else {
                println!(
                    "Processo {}: especificação já igual. Nenhuma escrita.",
                    numero.as_str()
                );
            }
            Ok(())
        },
    ))
}

// A confirmação do alvo usa identidade do formulário e da action, não o texto.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::formulario_web::tests::{instalacao, tela_iso};
    use crate::processo_concluir::tests_apoio as bancada;
    use crate::propriedades_processo::tests_apoio::{
        acao_da_barra, link_das_propriedades, tela_das_propriedades, tela_restrita,
    };
    use crate::tela_html::HtmlServido;

    const NUP: &str = "00001.000001/2026-01";

    fn preparar_html(html: &str) -> Result<PropriedadesLidas, ErroAlterar> {
        let html = HtmlServido::de_teste(html);
        let url = format!(
            "https://sei.exemplo.gov.br/sei/{}",
            link_das_propriedades(AcaoDoSei::ProcedimentoAlterar, "10")
        );
        preparar(
            &instalacao(),
            &tela_iso(&url, &html),
            NUP,
            "10",
            "Nova",
            None,
        )
        .map(|(lidas, _)| lidas)
    }

    #[test]
    fn confirmacao_so_na_bancada() {
        assert!(exigir_origem_sintetica("https://sei.test/sei").is_ok());
        for origem in [
            "https://sei.exemplo.gov.br/sei",
            "https://sei.treinamento.unb.br/sei",
            "https://sei.test/sei/extra",
        ] {
            for pedida in ["Nova", "Especificação sintética & teste"] {
                let amb = bancada::ambiente();
                let (r, pedidos) =
                    bancada::rodar_com(&amb, vec![], |sessao, nup, indice, roteiro| {
                        let url = sessao.url_do_controle.replace(bancada::ORIGEM, origem);
                        let sessao = SessaoDoProcesso {
                            url_do_controle: &url,
                            origem,
                            cookie: sessao.cookie,
                        };
                        prever(&sessao, nup, pedida, true, None, indice, roteiro)
                    });
                assert!(matches!(r, Err(ErroAlterar::EscritaAindaNaoValidada)));
                assert_eq!(pedidos.len(), 0);
            }
        }
    }

    #[test]
    fn confirmacao_recusa_perfil_fora_da_bancada_antes_do_post() {
        let html = tela_das_propriedades(NUP, "10");
        let sem_interessados = |tela: &str| {
            tela.replace(
                "<option value=\"301\">Pessoa Sintetica A</option>\n<option value=\"302\">Entidade Sintetica B</option>",
                "",
            )
        };
        let sem_observacao =
            |tela: &str| tela.replace("Observação sintética</textarea>", "</textarea>");
        let restrita = sem_interessados(&sem_observacao(&tela_restrita(NUP, "10")));
        let so_nivel = restrita.replace(
            "<option value=\"7\" selected=\"selected\">Hipotese Sintetica (Art. 1)</option>",
            "",
        );
        let so_hipotese = restrita
            .replace(
                "value=\"1\" checked=\"checked\" class",
                "value=\"1\"  class",
            )
            .replace("value=\"0\" class", "value=\"0\" checked=\"checked\" class");
        for (tela, perfil) in [
            (sem_observacao(&html), (true, false, false, false)),
            (sem_interessados(&html), (false, true, false, false)),
            (so_nivel, (false, false, true, false)),
            (so_hipotese, (false, false, false, true)),
        ] {
            let lidas = preparar_html(&tela).unwrap();
            assert_eq!(
                (
                    !lidas.interessados.is_empty(),
                    !lidas.observacoes.is_empty(),
                    lidas.nivel_de_acesso != super::super::NivelDeAcesso::Publico,
                    lidas.id_hipotese_legal.is_some(),
                ),
                perfil
            );
            let fora_do_perfil = perfil.2 || perfil.3;
            let especificacoes = if fora_do_perfil {
                vec!["Nova", lidas.especificacao.as_str()]
            } else {
                vec![lidas.especificacao.as_str()]
            };
            for pedida in especificacoes {
                let amb = bancada::ambiente();
                let arvore = bancada::arvore(
                    &[bancada::UNIDADE],
                    &[acao_da_barra(&link_das_propriedades(
                        AcaoDoSei::ProcedimentoAlterar,
                        "10",
                    ))],
                );
                let mut respostas = bancada::abertura(arvore);
                respostas.push(bancada::ok(tela.clone()));
                let (r, pedidos) =
                    bancada::rodar_com(&amb, respostas, |sessao, nup, indice, roteiro| {
                        let origem = "https://sei.test/sei";
                        let url = sessao.url_do_controle.replace(bancada::ORIGEM, origem);
                        let sessao = SessaoDoProcesso {
                            url_do_controle: &url,
                            origem,
                            cookie: sessao.cookie,
                        };
                        prever(&sessao, nup, pedida, true, None, indice, roteiro)
                    });
                if fora_do_perfil {
                    assert!(matches!(r, Err(ErroAlterar::CadastroForaDoPerfilSintetico)));
                } else {
                    let previa = r.unwrap();
                    assert!(previa.confirmado);
                    assert!(!previa.alterado);
                }
                assert!(pedidos.iter().all(|p| p.metodo == "GET"));
                assert!(
                    pedidos
                        .last()
                        .unwrap()
                        .url
                        .contains("acao=procedimento_alterar&")
                );
            }
        }
    }

    #[test]
    fn previa_confere_identidade_e_action() {
        let html = tela_das_propriedades(NUP, "10");
        assert!(preparar_html(&html).is_ok());
        let outra_action = html.replacen("id_procedimento=10&", "id_procedimento=11&", 1);
        assert!(matches!(
            preparar_html(&outra_action),
            Err(ErroAlterar::ActionRecusada(
                EnderecoRecusado::DeOutroProcesso
            ))
        ));
        let outro = tela_das_propriedades(NUP, "11");
        assert!(matches!(
            preparar_html(&outro),
            Err(ErroAlterar::Propriedades(
                ErroPropriedades::IdDasPropriedadesDiferenteDoAberto
            ))
        ));
    }

    #[test]
    fn previa_recusa_individual() {
        let html = tela_das_propriedades(NUP, "10").replace(
            "name=\"hdnSinIndividual\" value=\"N\"",
            "name=\"hdnSinIndividual\" value=\"S\"",
        );
        assert!(matches!(
            preparar_html(&html),
            Err(ErroAlterar::Propriedades(
                ErroPropriedades::CadastroIndividualNaoSuportado
            ))
        ));
    }
}
