//! Cancelamento sintético na geradora pelo formulário da lista.
use super::destinos::{
    cadastro::{self, CadastroConfirmacao},
    confirmacao::ler_detalhe,
};
use super::oferta_lista::{self, OfertaLista};
use super::{EnvioDoControle, EnvioHttps, FalhaLeitura, ReferenciasDaSessao, abertura::Abertura};
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::Colheita;
use crate::formulario_web::{
    EstadoDoProcesso, RespostaDoEnvio, SubmissaoDerivada, TelaServida, enviar_submissao_via,
};
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::origem_de_treinamento::Escrita;
use crate::{
    Cli,
    bloco::{self, ListaDeBlocos, TipoBloco},
    bloco_detalhe::BlocoDetalhado,
    bloco_estado::EstadoDoBloco,
    configuracao, transporte,
};

const ACAO: AcaoDoSei = AcaoDoSei::BlocoAssinaturaCancelarDisponibilizacaoSintetico;

#[derive(Debug, PartialEq, Eq)]
struct Foto {
    unidade: String,
    lista: ListaDeBlocos,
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

fn derivar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    numero: &str,
    oferta: &OfertaLista,
) -> anyhow::Result<SubmissaoDerivada> {
    let acao = if oferta.eh_sintetica() {
        ACAO
    } else {
        AcaoDoSei::BlocoCancelarDisponibilizacao
    };
    oferta_lista::derivar_submissao_na_lista(
        instalacao,
        tela,
        unidade,
        numero,
        oferta.action(),
        acao,
        EstadoDoProcesso::DisponibilizacaoDoBlocoCancelada,
    )
}

const AVISO_EFEITO_INCERTO: &str = "Cancelamento da disponibilização não confirmado; a escrita pode ter ocorrido. Consulte lista, detalhe e destinos na geradora e, quando necessário, as receptoras. Não repita --confirmar antes de verificar o efeito";

fn efeito_incerto() -> anyhow::Error {
    anyhow::Error::new(FalhaLeitura::NaoConfirmado).context(AVISO_EFEITO_INCERTO)
}

struct Observado {
    foto: Foto,
    submissao: Option<SubmissaoDerivada>,
}

fn observar<V: EnvioDoControle>(
    abertura: &mut Abertura<'_, '_, V>,
    esperada: Option<&str>,
    alvo: &str,
    lexical: Option<&str>,
    inicial: bool,
) -> anyhow::Result<Observado> {
    let eh_sintetica = oferta_lista::eh_sintetica(abertura.sessao.origem());
    let (unidade, aberta) = abertura.lista(TipoBloco::Assinatura, esperada)?;
    let tela = aberta.tela;
    let lista = aberta.lista;
    let cookie = abertura.sessao.cookie().valor()?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&tela.mime)
        .ok_or(FalhaLeitura::NaoConfirmado)?;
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
    // Cadastro tem link independente de cancelar. Sua presença NÃO autoriza a escrita.
    let cadastro = match lista.url_de_alteracao(&tela.instalacao, &tela.url, &numero) {
        Ok(url) => {
            let html = transporte::decodificar_resposta(abertura.envio.get(&url, cookie)?)?;
            Some(cadastro::ler_confirmacao(&html, &numero)?)
        }
        Err(bloco::ErroBloco::LinkDeBlocosAusente) if inicial && !eh_sintetica => None,
        Err(erro) => return Err(erro.into()),
    };
    // Mesmo se cadastro não for válido, tentar detalhe independente.
    let detalhe = ler_detalhe(
        &tela.instalacao,
        &tela.url,
        &lista,
        &numero,
        cookie,
        abertura.envio,
    )?;
    let submissao = if inicial {
        anyhow::ensure!(
            detalhe.estado == EstadoDoBloco::Disponibilizado
                && !detalhe.itens.is_empty()
                && cadastro.as_ref().is_none_or(|c| !c.destinos.is_empty()),
            "BlocoNaoElegivel"
        );
        let oferta = oferta_lista::extrair_oferta_na_linha(
            &tela.html,
            &lista,
            &tela.instalacao,
            &tela.url,
            &numero,
            "acaoCancelarDisponibilizacao",
            ACAO,
            AcaoDoSei::BlocoCancelarDisponibilizacao,
        )?;
        if oferta.eh_sintetica() {
            let url =
                lista.url_de_cancelamento_disponibilizacao(&tela.instalacao, &tela.url, &numero)?;
            anyhow::ensure!(
                bloco::resolver_link(&tela.instalacao, &tela.url, oferta.action(), ACAO, None)?
                    == url,
                FalhaLeitura::NaoConfirmado
            );
        }
        Some(derivar(
            &tela.instalacao,
            &TelaServida {
                url: &tela.url,
                html: &tela.html,
                codificacao,
            },
            &unidade,
            &numero,
            &oferta,
        )?)
    } else {
        // Ausência estrita da ação, não qualquer erro de resolver uma ação presente.
        anyhow::ensure!(
            lista.sem_acao_cancelar_disponibilizacao(&numero)?,
            "AcaoAindaOferecida"
        );
        // A oferta de redistribuição deve reaparecer, sem navegar nela.
        if eh_sintetica {
            lista.url_de_disponibilizacao(&tela.instalacao, &tela.url, &numero)?;
        } else {
            oferta_lista::extrair_oferta_na_linha(
                &tela.html,
                &lista,
                &tela.instalacao,
                &tela.url,
                &numero,
                "acaoDisponibilizar",
                AcaoDoSei::BlocoAssinaturaDisponibilizarSintetico,
                AcaoDoSei::BlocoDisponibilizar,
            )?;
        }
        None
    };
    Ok(Observado {
        foto: Foto {
            unidade,
            lista: lista.lista,
            cadastro,
            detalhe,
        },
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
    oferta_lista::exigir_escrita_ou_sintetica(
        Escrita::BlocoCancelarDisponibilizacao,
        sessao.origem(),
    )?;
    let eh_sintetica = oferta_lista::eh_sintetica(sessao.origem());
    let Observado {
        foto: mut esperada,
        submissao,
    } = observar(&mut abertura, unidade, alvo, None, true)?;
    let numero = esperada.detalhe.numero.clone();
    if confirmar {
        let s = submissao.ok_or(FalhaLeitura::NaoConfirmado)?;
        let resposta = enviar_submissao_via(s, sessao.cookie(), |s, c| abertura.envio.post(s, c))
            .map_err(|erro| anyhow::Error::new(erro).context(AVISO_EFEITO_INCERTO))?;
        let RespostaDoEnvio::Redirecionamento(r) = resposta else {
            return Err(efeito_incerto());
        };
        let location_ok = oferta_lista::location_lista_aceita(
            r.localizacao(),
            ACAO,
            AcaoDoSei::BlocoCancelarDisponibilizacao,
            Some(&numero),
            eh_sintetica,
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
        if !eh_sintetica && esperada.cadastro.is_none() {
            if !depois
                .foto
                .cadastro
                .as_ref()
                .is_some_and(|c| !c.destinos.is_empty())
            {
                return Err(efeito_incerto());
            }
            esperada.cadastro = depois.foto.cadastro.clone();
        }
        if !location_ok || depois.foto != esperada {
            return Err(efeito_incerto());
        }
    }
    let destinos_cadastrados = esperada.cadastro.as_ref().map_or(0, |c| c.destinos.len());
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
