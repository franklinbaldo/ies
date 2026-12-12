//! Cancelamento sintético na geradora pelo formulário da lista.
use super::destinos::{
    cadastro::{self, CadastroConfirmacao},
    confirmacao::ler_detalhe,
};
use super::{EnvioDoControle, EnvioHttps, FalhaLeitura, ReferenciasDaSessao, abertura::Abertura};
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::Colheita;
use crate::formulario_web::{
    EstadoDoProcesso, RespostaDoEnvio, SubmissaoDerivada, TelaServida, enviar_submissao_via,
};
use crate::indice_local::IndiceLocal;
use crate::{
    Cli, bloco::ListaDeBlocos, bloco_detalhe::BlocoDetalhado, bloco_estado::EstadoDoBloco,
    configuracao, transporte,
};

const ACAO: AcaoDoSei = AcaoDoSei::BlocoAssinaturaCancelarDisponibilizacaoSintetico;

#[derive(Debug, PartialEq, Eq)]
struct Foto {
    unidade: String,
    lista: ListaDeBlocos,
    filtrada: bool,
    cadastro: Option<CadastroConfirmacao>,
    detalhe: BlocoDetalhado,
}

fn selecionar(lista: &ListaDeBlocos, alvo: &str) -> Result<String, FalhaLeitura> {
    if lista.itens.len() != lista.total_declarado {
        return Err(FalhaLeitura::NaoConfirmado);
    }
    let mut ids = lista.itens.iter().filter(|b| b.numero == alvo);
    let id = ids.next().ok_or(FalhaLeitura::NaoConfirmado)?;
    if ids.next().is_some() {
        return Err(FalhaLeitura::IdentidadeDoBlocoAmbigua);
    }
    Ok(id.numero.clone())
}

const AVISO_EFEITO_INCERTO: &str = "Cancelamento da disponibilização não confirmado; a escrita pode ter ocorrido. Consulte lista, detalhe e destinos na geradora e, quando necessário, as receptoras. Não repita --confirmar antes de verificar o efeito";

fn efeito_incerto() -> anyhow::Error {
    anyhow::Error::new(FalhaLeitura::NaoConfirmado).context(AVISO_EFEITO_INCERTO)
}

struct Observado {
    foto: Foto,
    acao_usada: Option<AcaoDoSei>,
    submissao: Option<SubmissaoDerivada>,
}

fn observar<V: EnvioDoControle>(
    abertura: &mut Abertura<'_, '_, V>,
    esperada: Option<&str>,
    alvo: &str,
    lexical: Option<&str>,
    inicial: bool,
) -> anyhow::Result<Observado> {
    let (unidade, instalacao, tela) =
        super::acao_lista::abrir_lista_assinatura_para_alvo(abertura, esperada, alvo)?;
    let lista = tela.lista;
    let cookie = abertura.sessao.cookie().valor()?;
    let numero = selecionar(&lista.lista, alvo)?;
    anyhow::ensure!(lexical.is_none_or(|n| n == numero), "IdentidadeDoBloco");
    if inicial {
        anyhow::ensure!(
            lista
                .lista
                .itens
                .iter()
                .any(|b| b.numero == numero && b.estado == EstadoDoBloco::Disponibilizado),
            "BlocoNaoElegivel"
        );
    }
    // No SEI real em estado Disponibilizado, o link de alteração não é publicado;
    // ao retornar a Gerado na releitura, ele volta a ser obrigatório.
    let cadastro = if !inicial {
        let url = lista.url_de_alteracao(&instalacao, &tela.url, &numero)?;
        let html = transporte::decodificar_resposta(abertura.envio.get(&url, cookie)?)?;
        Some(cadastro::ler_confirmacao(&html, &numero))
    } else if let Ok(url) = lista.url_de_alteracao(&instalacao, &tela.url, &numero) {
        let html = transporte::decodificar_resposta(abertura.envio.get(&url, cookie)?)?;
        Some(cadastro::ler_confirmacao(&html, &numero))
    } else {
        None
    };
    // Mesmo se cadastro não for válido, tentar detalhe independente.
    let detalhe = ler_detalhe(
        &instalacao,
        &tela.url,
        &lista,
        &numero,
        cookie,
        abertura.envio,
    );
    let (cadastro, detalhe) = (cadastro.transpose()?, detalhe?);
    let (acao_usada, submissao) = if inicial {
        anyhow::ensure!(
            detalhe.estado == EstadoDoBloco::Disponibilizado
                && !detalhe.itens.is_empty()
                && cadastro.as_ref().is_none_or(|c| !c.destinos.is_empty()),
            "BlocoNaoElegivel"
        );
        let (acao, action) = super::acao_lista::resolver_acao_linha(
            &tela.html,
            &lista,
            &instalacao,
            &tela.url,
            &numero,
            super::acao_lista::AcaoLinhaSpec {
                funcao_js: "acaoCancelarDisponibilizacao",
                real: AcaoDoSei::BlocoCancelarDisponibilizacao,
                sintetica: ACAO,
            },
        )
        .ok_or(FalhaLeitura::NaoConfirmado)?;
        if let Ok(expected_url) =
            lista.url_de_cancelamento_disponibilizacao(&instalacao, &tela.url, &numero)
        {
            anyhow::ensure!(
                crate::bloco::resolver_link(&instalacao, &tela.url, &action, acao, None)?
                    == expected_url,
                FalhaLeitura::NaoConfirmado
            );
        }
        let s = super::acao_lista::derivar_post_acao_lista(
            acao,
            EstadoDoProcesso::DisponibilizacaoDoBlocoCancelada,
            &instalacao,
            &TelaServida {
                url: &tela.url,
                html: &tela.html,
                codificacao: tela.codificacao,
            },
            &unidade,
            &numero,
            &action,
        )?;
        (Some(acao), Some(s))
    } else {
        // Ausência estrita da ação, não qualquer erro de resolver uma ação presente.
        anyhow::ensure!(
            lista.sem_acao_cancelar_disponibilizacao(&numero)?
                && super::acao_lista::ausencia_acao_linha(
                    &tela.html,
                    &lista,
                    &numero,
                    "acaoCancelarDisponibilizacao",
                    AcaoDoSei::BlocoCancelarDisponibilizacao,
                    ACAO,
                ),
            "AcaoAindaOferecida"
        );
        // A oferta de redistribuição deve reaparecer, sem navegar nela.
        if lista
            .url_de_disponibilizacao(&instalacao, &tela.url, &numero)
            .is_err()
        {
            super::acao_lista::resolver_acao_linha(
                &tela.html,
                &lista,
                &instalacao,
                &tela.url,
                &numero,
                super::acao_lista::AcaoLinhaSpec {
                    funcao_js: "acaoDisponibilizar",
                    real: AcaoDoSei::BlocoDisponibilizar,
                    sintetica: AcaoDoSei::BlocoAssinaturaDisponibilizarSintetico,
                },
            )
            .ok_or(FalhaLeitura::NaoConfirmado)?;
        }
        (None, None)
    };
    Ok(Observado {
        foto: Foto {
            unidade,
            lista: lista.lista,
            filtrada: tela.filtrada,
            cadastro,
            detalhe,
        },
        acao_usada,
        submissao,
    })
}

#[derive(serde::Serialize)]
struct Recibo {
    bloco: String,
    unidade: String,
    antes: &'static str,
    pretendido: &'static str,
    cancelado: bool,
    #[serde(skip_serializing)]
    destinos_cadastrados: usize,
    #[serde(skip_serializing)]
    documentos: usize,
}

fn executar_via<V: EnvioDoControle>(
    mut abertura: Abertura<'_, '_, V>,
    unidade: Option<&str>,
    alvo: &str,
    confirmar: bool,
) -> anyhow::Result<Recibo> {
    let sessao = abertura.sessao;
    let Observado {
        foto: mut esperada,
        acao_usada,
        submissao,
    } = observar(&mut abertura, unidade, alvo, None, true)?;
    let numero = esperada.detalhe.numero.clone();
    let mut destinos_cadastrados = esperada.cadastro.as_ref().map_or(0, |c| c.destinos.len());
    if confirmar {
        let acao_usada = acao_usada.ok_or(FalhaLeitura::NaoConfirmado)?;
        let s = submissao.ok_or(FalhaLeitura::NaoConfirmado)?;
        let resposta = enviar_submissao_via(s, sessao.cookie(), |s, c| abertura.envio.post(s, c))
            .map_err(|erro| anyhow::Error::new(erro).context(AVISO_EFEITO_INCERTO))?;
        let RespostaDoEnvio::Redirecionamento(r) = resposta else {
            return Err(efeito_incerto());
        };
        let location_ok = super::acao_lista::location_lista_assinatura_ok(
            r.localizacao(),
            r.url_do_envio(),
            acao_usada,
        );
        let depois = observar(
            &mut abertura,
            Some(&esperada.unidade),
            alvo,
            Some(&numero),
            false,
        )
        .map_err(|erro| erro.context(AVISO_EFEITO_INCERTO))?;
        let linha = esperada
            .lista
            .itens
            .iter_mut()
            .find(|b| b.numero == numero)
            .ok_or_else(efeito_incerto)?;
        linha.estado = EstadoDoBloco::Gerado;
        esperada.detalhe.estado = EstadoDoBloco::Gerado;
        let lista_ok = if !depois.foto.filtrada && !esperada.filtrada {
            depois.foto.lista == esperada.lista
        } else {
            depois.foto.lista.itens.iter().find(|b| b.numero == numero) == Some(linha)
        };
        let Some(cad_depois) = depois.foto.cadastro.as_ref() else {
            return Err(efeito_incerto());
        };
        let cadastro_ok = esperada.cadastro.as_ref().is_none_or(|c| c == cad_depois)
            && !cad_depois.destinos.is_empty();
        if !location_ok
            || !lista_ok
            || depois.foto.unidade != esperada.unidade
            || !cadastro_ok
            || depois.foto.detalhe != esperada.detalhe
        {
            return Err(efeito_incerto());
        }
        destinos_cadastrados = cad_depois.destinos.len();
    }
    Ok(Recibo {
        bloco: numero,
        unidade: esperada.unidade,
        antes: "Disponibilizado",
        pretendido: "Gerado",
        cancelado: confirmar,
        destinos_cadastrados,
        documentos: esperada.detalhe.itens.len(),
    })
}

pub(super) fn executar(cli: &Cli, alvo: &str, confirmar: bool) -> anyhow::Result<()> {
    let a = configuracao::arquivos_de_acesso()?;
    let sessao = ReferenciasDaSessao::ler(&a.url_controle, &a.origem, &a.cookie)?;
    let indice = IndiceLocal::da_configuracao(&a);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let recibo = executar_via(
        Abertura::nova(&sessao, &colheita, &mut EnvioHttps),
        cli.unidade.as_deref(),
        alvo,
        confirmar,
    )?;
    if cli.json {
        println!("{}", serde_json::to_string_pretty(&recibo)?);
    } else if confirmar {
        println!(
            "IES: bloco {} da unidade {}: Disponibilizado → Gerado, conferido na geradora. {} destino(s) cadastrado(s) e {} documento(s) preservados na geradora.",
            recibo.bloco, recibo.unidade, recibo.destinos_cadastrados, recibo.documentos
        );
    } else {
        println!(
            "IES: prévia do bloco {} da unidade {}: Disponibilizado → Gerado; pretende recolher o bloco das receptoras e preservar {} destino(s) cadastrado(s) e {} documento(s) na geradora. Nenhum POST.",
            recibo.bloco, recibo.unidade, recibo.destinos_cadastrados, recibo.documentos
        );
    }
    Ok(())
}
