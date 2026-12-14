//! CLI de `ies bloco incluir BLOCO --documento DOC | --processo NUP [--confirmar]`
//! (#381; contracts/cli/bloco-incluir.md). Prévia e confirmação documental,
//! prévia processual, confirmação idempotente e inclusão exclusivamente sintética.
//! Erros sobem até o `main` (#695).
use crate::bloco::TipoBloco;
use crate::bloco_cli::{
    FalhaLeitura, Leitura, ler_bloco_por_numero_via_tipos, ler_detalhe_tipado_via,
};
use crate::bloco_incluir::{
    DesfechoDaInclusao, PedidoDaInclusao, PreviaDocumental, prever_documento,
};
use crate::colheita_do_controle::Colheita;
use crate::documento::NumeroDocumento;
use crate::indice_local::{self, IndiceLocal};
use crate::processo::NumeroProcesso;
use crate::processo_concluir::escrita::{Contador, leitura};
use crate::processo_obter::SessaoDoProcesso;
use crate::processo_obter::abrir_para_escrever_com_controle;
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::EnvioHttps;
use crate::{Cli, configuracao};
use serde_json::json;

#[path = "bloco_incluir/processo_sintetico.rs"]
mod processo_sintetico;

#[derive(Debug, thiserror::Error)]
#[error("Informe um documento ou um processo para incluir no bloco")]
struct AlvoDaInclusaoAusente;

pub(crate) fn executar(
    cli: &Cli,
    bloco: &str,
    documentos: &[NumeroDocumento],
    processo: Option<&str>,
    disponibilizar: bool,
    confirmar: bool,
) -> anyhow::Result<()> {
    if let Some(nup) = processo {
        anyhow::ensure!(
            !disponibilizar,
            "--disponibilizar exige --documento (bloco de assinatura)"
        );
        return incluir_processo(cli, bloco, nup, confirmar);
    }
    if documentos.is_empty() {
        return Err(AlvoDaInclusaoAusente.into());
    }
    let arquivos = configuracao::arquivos_de_acesso()?;
    let referencias =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    if confirmar {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::BlocoIncluirDocumento,
            referencias.origem(),
        )?;
    }
    let sessao = SessaoDoProcesso {
        url_do_controle: referencias.url_do_controle(),
        origem: referencias.origem(),
        cookie: referencias.cookie(),
    };
    let indice = IndiceLocal::da_configuracao(&arquivos);
    if let [documento] = documentos
        && !disponibilizar
    {
        let previa = prever_documento(
            &sessao,
            &referencias,
            cli.unidade.as_deref(),
            &PedidoDaInclusao {
                bloco,
                documento,
                confirmar,
            },
            &indice,
            &mut EnvioHttps,
        )?;
        publicar(cli.json, &previa, &indice);
        return Ok(());
    }
    let previa = crate::bloco_incluir::prever_lote(
        &sessao,
        &referencias,
        cli.unidade.as_deref(),
        &crate::bloco_incluir::PedidoEmLote {
            bloco,
            documentos,
            disponibilizar,
            confirmar,
        },
        &indice,
        &mut EnvioHttps,
    )?;
    publicar_lote(cli.json, &previa, &indice);
    Ok(())
}

fn publicar_lote(
    json_mode: bool,
    previa: &crate::bloco_incluir::PreviaDocumentalEmLote,
    indice: &IndiceLocal,
) {
    if json_mode {
        let alvo = if let [unico] = previa.documentos.as_slice() {
            json!({ "documento": unico.documento })
        } else {
            let lista: Vec<&str> = previa
                .documentos
                .iter()
                .map(|d| d.documento.as_str())
                .collect();
            json!({ "documentos": lista })
        };
        let mut valor = json!({
            "bloco": previa.bloco,
            "tipo_bloco": "assinatura",
            "alvo": alvo,
            "documentos": previa.documentos,
            "disponibilizar": previa.disponibilizar,
            "disponibilizado_antes": previa.disponibilizado_antes,
            "disponibilizado_depois": previa.disponibilizado_depois,
            "presente_antes": previa.presente_antes,
            "confirmado": previa.confirmado,
            "alterado": previa.alterado,
            "presente_depois": previa.presente_depois,
            "requisicoes": previa.requisicoes,
        });
        crate::indice_local::anexar_avisos(&mut valor, indice);
        println!("{valor}");
        return;
    }
    let lista = previa
        .documentos
        .iter()
        .map(|d| d.documento.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    if previa.alterado {
        if previa.disponibilizar {
            println!(
                "IES: documento(s) {lista} incluído(s) e bloco {} disponibilizado (confirmado após leitura).",
                previa.bloco
            );
        } else {
            println!(
                "IES: documento(s) {lista} incluído(s) no bloco {} (confirmado após leitura).",
                previa.bloco
            );
        }
    } else if previa.presente_antes {
        if previa.disponibilizar {
            println!(
                "IES: documento(s) {lista} já estão no bloco {} e bloco já disponibilizado (sem alteração).",
                previa.bloco
            );
        } else {
            println!(
                "IES: documento(s) {lista} já estão no bloco {} (sem alteração).",
                previa.bloco
            );
        }
    } else if previa.disponibilizar {
        println!(
            "IES: prévia do bloco {}; pretende incluir {} documento(s) ({lista}) e disponibilizar o bloco. Nenhum POST; repita com --confirmar.",
            previa.bloco,
            previa.documentos.len()
        );
    } else {
        println!(
            "IES: prévia do bloco {}; pretende incluir {} documento(s) ({lista}). Nenhum POST; repita com --confirmar.",
            previa.bloco,
            previa.documentos.len()
        );
    }
    indice_local::avisar_no_texto(indice);
}

fn publicar(json_mode: bool, previa: &PreviaDocumental, indice: &IndiceLocal) {
    if json_mode {
        let mut valor = json!({
                "bloco": previa.bloco,
                "tipo_bloco": "assinatura",
                "alvo": {"documento": previa.documento},
                "confirmado": previa.desfecho.confirmado(),
                "alterado": previa.desfecho.alterado(),
                "presente_antes": previa.desfecho.presente_antes(),
                "presente_depois": previa.desfecho.presente_depois(),
                "origem": "web",
                "requisicoes": previa.requisicoes,
        });
        indice_local::anexar_avisos(&mut valor, indice);
        println!("{valor}");
        return;
    }
    indice_local::avisar_no_texto(indice);
    if previa.desfecho.alterado() {
        println!(
            "Documento {} incluído e conferido no bloco de assinatura {}. Requisições: {}",
            previa.documento, previa.bloco, previa.requisicoes
        );
    } else if previa.desfecho.presente_antes() {
        println!(
            "Documento {} já está no bloco de assinatura {}; nenhuma alteração necessária. Requisições: {}",
            previa.documento, previa.bloco, previa.requisicoes
        );
    } else {
        let antes = if previa.desfecho.presente_antes() {
            "já está no bloco; nada a incluir"
        } else {
            "não está no bloco"
        };
        println!(
            "Prévia: documento {} no bloco de assinatura {}: {antes}. Para incluir, repita com --confirmar. Requisições: {}",
            previa.documento, previa.bloco, previa.requisicoes
        );
    }
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
enum ErroInclusaoProcessual {
    TipoInadequado,
    PertencimentoNaoComprovado,
    IdentidadeDoProcessoDivergente,
    UnidadeDaAberturaDivergente,
    BlocoNaoGerado,
    #[error("A barra do processo não oferece inclusão em bloco")]
    AcaoNaoOferecidaNaBarra,
    #[error("A inclusão de um processo ausente está disponível apenas na bancada sintética")]
    InclusaoDeProcessoIndisponivel,
}

fn incluir_processo(
    cli: &Cli,
    bloco: &str,
    nup_bruto: &str,
    confirmar: bool,
) -> anyhow::Result<()> {
    let nup = NumeroProcesso::novo(nup_bruto)?;
    let arquivos = configuracao::arquivos_de_acesso()?;
    let referencias =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let sessao = SessaoDoProcesso {
        url_do_controle: referencias.url_do_controle(),
        origem: referencias.origem(),
        cookie: referencias.cookie(),
    };
    let mut envio = EnvioHttps;
    let mut rede = Contador::novo(&mut envio);
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &referencias);
    let tipos_de_processo = [TipoBloco::Interno, TipoBloco::Reuniao];
    let lido = ler_bloco_por_numero_via_tipos(
        &referencias,
        cli.unidade.as_deref(),
        bloco,
        &tipos_de_processo,
        &colheita,
        &mut rede,
    );
    let lido = match lido {
        Ok(lido) => lido,
        Err(FalhaLeitura::Bloco(crate::bloco::ErroBloco::BlocoNaoEncontradoNaPagina)) => {
            match ler_detalhe_tipado_via(
                &referencias,
                cli.unidade.as_deref(),
                TipoBloco::Assinatura,
                bloco,
                &colheita,
                &mut rede,
            ) {
                Ok(_) => return Err(ErroInclusaoProcessual::TipoInadequado.into()),
                Err(FalhaLeitura::Bloco(
                    crate::bloco::ErroBloco::BlocoNaoEncontradoNaPagina
                    | crate::bloco::ErroBloco::LinkDeBlocosAusente,
                )) => {}
                Err(erro) => return Err(erro.into()),
            }
            return Err(crate::bloco::ErroBloco::BlocoNaoEncontradoNaPagina.into());
        }
        Err(erro) => return Err(erro.into()),
    };
    let Leitura::Detalhe(detalhe) = lido.leitura else {
        return Err(crate::bloco_cli::FalhaLeitura::HtmlDeBlocosInvalido.into());
    };
    if !matches!(detalhe.tipo, TipoBloco::Interno | TipoBloco::Reuniao) {
        return Err(ErroInclusaoProcessual::TipoInadequado.into());
    }
    let mut desfecho = desfecho_sem_escrita(&detalhe, &nup, false)?;
    if desfecho.presente_antes() {
        desfecho = desfecho_sem_escrita(&detalhe, &nup, confirmar)?;
    } else if confirmar && detalhe.estado != crate::bloco_estado::EstadoDoBloco::Gerado {
        return Err(ErroInclusaoProcessual::BlocoNaoGerado.into());
    }
    if !desfecho.presente_antes() {
        let (aberto, acoes) = abrir_para_escrever_com_controle(
            &sessao,
            &leitura(
                &nup,
                if confirmar {
                    Some(&lido.unidade)
                } else {
                    cli.unidade.as_deref()
                },
                confirmar,
            ),
            &indice,
            &mut rede,
            lido.controle,
        )?;
        if aberto.arvore.processo.nup != nup.as_str() {
            return Err(ErroInclusaoProcessual::IdentidadeDoProcessoDivergente.into());
        }
        if !crate::arvore_processo::ler_oferta_de_bloco(&acoes.html_da_arvore)? {
            return Err(ErroInclusaoProcessual::AcaoNaoOferecidaNaBarra.into());
        }
        if confirmar {
            if aberto.unidade.as_deref() != Some(lido.unidade.as_str()) {
                return Err(ErroInclusaoProcessual::UnidadeDaAberturaDivergente.into());
            }
            processo_sintetico::confirmar(
                &referencias,
                &colheita,
                &processo_sintetico::Destino {
                    bloco: &detalhe,
                    unidade: &lido.unidade,
                    nup: &nup,
                    url_lista: lido.url_lista.as_deref(),
                },
                &aberto.arvore.processo.id,
                &acoes.html_da_arvore,
                &acoes.cookie,
                &mut rede,
            )?;
            desfecho = DesfechoDaInclusao::Incluido;
        }
    }
    if cli.json {
        let mut valor = json!({
            "bloco": bloco,
            "tipo_bloco": detalhe.tipo.rotulo(),
            "alvo": {"processo": nup.as_str()},
            "confirmado": desfecho.confirmado(),
            "alterado": desfecho.alterado(),
            "presente_antes": desfecho.presente_antes(),
            "presente_depois": desfecho.presente_depois(),
            "origem": "web",
            "requisicoes": rede.feitas(),
        });
        indice_local::anexar_avisos(&mut valor, &indice);
        println!("{valor}");
        return Ok(());
    }
    publicar_processo_texto(bloco, &detalhe, &nup, &desfecho, &indice, rede.feitas());
    Ok(())
}

fn publicar_processo_texto(
    bloco: &str,
    detalhe: &crate::bloco_detalhe::BlocoDetalhado,
    nup: &NumeroProcesso,
    desfecho: &DesfechoDaInclusao,
    indice: &IndiceLocal,
    requisicoes: u8,
) {
    indice_local::avisar_no_texto(indice);
    if desfecho.alterado() {
        println!(
            "Processo {} incluído e conferido no bloco {} ({}). Requisições: {}",
            nup.as_str(),
            bloco,
            detalhe.tipo.rotulo(),
            requisicoes
        );
    } else if desfecho.presente_antes() {
        println!(
            "Processo {} já está no bloco {} ({}); nenhuma inclusão necessária. Requisições: {}",
            nup.as_str(),
            bloco,
            detalhe.tipo.rotulo(),
            requisicoes
        );
    } else {
        let instrucao = if detalhe.estado == crate::bloco_estado::EstadoDoBloco::Gerado {
            "Repita com --confirmar para incluir."
        } else {
            "Inclusão efetiva indisponível neste estado do bloco."
        };
        println!(
            "Prévia: processo {} ausente do bloco {} ({}). {instrucao} Requisições: {}",
            nup.as_str(),
            bloco,
            detalhe.tipo.rotulo(),
            requisicoes
        );
    }
}

fn desfecho_sem_escrita(
    detalhe: &crate::bloco_detalhe::BlocoDetalhado,
    nup: &NumeroProcesso,
    confirmar: bool,
) -> Result<DesfechoDaInclusao, ErroInclusaoProcessual> {
    if detalhe
        .itens
        .iter()
        .any(|item| item.processo == nup.as_str())
    {
        return Ok(DesfechoDaInclusao::JaEstava {
            confirmacao_pedida: confirmar,
        });
    }
    if detalhe.itens.len() != detalhe.total_declarado {
        return Err(ErroInclusaoProcessual::PertencimentoNaoComprovado);
    }
    if confirmar {
        return Err(ErroInclusaoProcessual::InclusaoDeProcessoIndisponivel);
    }
    Ok(DesfechoDaInclusao::Previa)
}

#[cfg(test)]
#[path = "bloco_incluir/acervo_processo.rs"]
mod acervo_processo;
