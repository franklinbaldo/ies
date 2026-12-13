use super::destinos::{
    cadastro::{self, CadastroConfirmacao},
    confirmacao::ler_detalhe_tipado,
};
use super::{EnvioDoControle, EnvioHttps, FalhaLeitura, ReferenciasDaSessao, abertura::Abertura};
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    derivar_submissao, enviar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::tela_html::arvore;
use crate::{
    Cli,
    bloco::{ListaDeBlocos, TipoBloco},
    bloco_detalhe::BlocoDetalhado,
    bloco_estado::EstadoDoBloco,
    configuracao, transporte,
};

const ORIGEM: &str = "https://sei.test/sei";
const ACAO: AcaoDoSei = AcaoDoSei::BlocoAssinaturaDisponibilizarSintetico;
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ACAO,
    formulario: "frmBlocoDisponibilizarSintetico",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmDisponibilizarBloco"),
    campos_ocultos_exigidos: &["hdnIdBloco"],
    campos_ocultos_reescritos: &[],
    campos_usuario: &[],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::BlocoDisponibilizado,
    },
};

#[derive(Debug, PartialEq, Eq)]
struct Foto {
    unidade: String,
    lista: ListaDeBlocos,
    cadastro: Option<CadastroConfirmacao>,
    detalhe: BlocoDetalhado,
}

fn selecionar(lista: &ListaDeBlocos, alvo: u64) -> Result<String, FalhaLeitura> {
    if lista.itens.len() != lista.total_declarado {
        return Err(FalhaLeitura::NaoConfirmado);
    }
    let mut ids = lista
        .itens
        .iter()
        .filter(|b| b.numero.parse::<u64>() == Ok(alvo));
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
) -> anyhow::Result<SubmissaoDerivada> {
    let dom = arvore(tela.html);
    let form = crate::formulario_web::localizar_formulario(&dom, OPERACAO.formulario)?;
    let mut ids = form
        .descendentes()
        .filter(|n| n.atributo("name") == Some("hdnIdBloco"));
    let id = ids.next().ok_or(FalhaLeitura::NaoConfirmado)?;
    anyhow::ensure!(
        ids.next().is_none()
            && id.nome() == "input"
            && id.atributo("type") == Some("hidden")
            && !id.presente("disabled")
            && id.atributo("value") == Some(numero),
        "IdentidadeDoBloco"
    );
    let s = derivar_submissao(&OPERACAO, instalacao, tela, Some(unidade), &[])?;
    let (_, query) = s.url().split_once('?').ok_or(FalhaLeitura::NaoConfirmado)?;
    let q = ConsultaDoControlador::ler(query)?;
    anyhow::ensure!(
        query.split('&').count() == 4
            && q.sem_chaves_repetidas()
            && q.unico("id_bloco") == Ok(numero)
            && q.acao_de_origem() == Ok(ACAO.como_na_url())
            && s.nomes_dos_campos()
                .iter()
                .map(String::as_str)
                .eq(["hdnIdBloco", "sbmDisponibilizarBloco"]),
        "FormularioDisponibilizarInvalido"
    );
    let corpo = format!("hdnIdBloco={numero}&sbmDisponibilizarBloco=Disponibilizar");
    anyhow::ensure!(s.corpo() == corpo.as_bytes(), "CorpoDisponibilizarInvalido");
    Ok(s)
}

const AVISO_EFEITO_INCERTO: &str = "Disponibilização não confirmada; a escrita pode ter ocorrido. Consulte o bloco antes de repetir";

fn efeito_incerto() -> anyhow::Error {
    anyhow::Error::new(FalhaLeitura::NaoConfirmado).context(AVISO_EFEITO_INCERTO)
}

struct Observado {
    foto: Foto,
    submissao: Option<SubmissaoDerivada>,
    filtro_ampliado: bool,
}

fn observar<V: EnvioDoControle>(
    mut abertura: Abertura<'_, '_, V>,
    esperada: Option<&str>,
    tipo: TipoBloco,
    alvo: u64,
    lexical: Option<&str>,
    inicial: bool,
) -> anyhow::Result<Observado> {
    let (unidade, lista_aberta) = abertura.lista(tipo, esperada)?;
    let mut url_lista = lista_aberta.tela.url.clone();
    let mut html_lista = lista_aberta.tela.html.clone();
    let mime_lista = lista_aberta.tela.mime.clone();
    let mut lista = lista_aberta.lista;
    let instalacao = lista_aberta.tela.instalacao;
    let sintetico = super::acao_inline::sintetico(&instalacao);
    let cookie = abertura.sessao.cookie().valor()?;
    let mut filtro_ampliado = false;
    if !inicial
        && !sintetico
        && !lista
            .lista
            .itens
            .iter()
            .any(|b| b.numero.parse::<u64>() == Ok(alvo))
        && let Some(codificacao) = crate::pagina_do_controle::codificacao_da_tela(&mime_lista)
        && let Ok(filtro) = super::concluir::filtro::derivar_estados_ativos_tipado(
            &instalacao,
            &TelaServida {
                url: &url_lista,
                html: &html_lista,
                codificacao,
            },
            tipo,
            &unidade,
        )
    {
        let url_filtro = filtro.url().to_owned();
        let resposta = enviar_submissao_via(filtro, abertura.sessao.cookie(), |s, c| {
            abertura.envio.post(s, c)
        })?;
        let RespostaDoEnvio::Html(filtrada) = resposta else {
            return Err(FalhaLeitura::NaoConfirmado.into());
        };
        let dom_f = arvore(&filtrada);
        let pub_u = crate::controle_contexto::unidade_html(&dom_f).map_err(FalhaLeitura::from)?;
        anyhow::ensure!(
            pub_u.as_deref().is_none_or(|u| u == unidade),
            FalhaLeitura::UnidadeInesperada
        );
        lista = crate::bloco::ler_lista(&filtrada, tipo).map_err(FalhaLeitura::from)?;
        html_lista = filtrada;
        url_lista = url_filtro;
        filtro_ampliado = true;
    }
    let numero = selecionar(&lista.lista, alvo)?;
    anyhow::ensure!(lexical.is_none_or(|n| n == numero), "IdentidadeDoBloco");
    if inicial {
        anyhow::ensure!(
            lista
                .lista
                .itens
                .iter()
                .any(|b| b.numero == numero && b.estado == EstadoDoBloco::Gerado),
            "BlocoNaoElegivel"
        );
    }
    // Em SEI real, bloco_*_alterar só é oferecido enquanto Gerado; ao
    // tornar-se Disponibilizado o link deixa de ser publicado na tabela.
    let cadastro = if sintetico || inicial {
        let url = lista.url_de_alteracao_tipado(&instalacao, &url_lista, &numero, tipo)?;
        let html = transporte::decodificar_resposta(abertura.envio.get(&url, cookie)?)?;
        Some(cadastro::ler_confirmacao(&html, &numero))
    } else {
        None
    };
    // Mesmo se cadastro não for válido, tentar detalhe independente.
    let detalhe = ler_detalhe_tipado(
        &instalacao,
        &url_lista,
        &lista,
        &numero,
        tipo,
        cookie,
        abertura.envio,
    );
    let cadastro = cadastro.transpose()?;
    let detalhe = detalhe?;
    let submissao = if inicial {
        let tem_destinos = cadastro.as_ref().is_some_and(|c| !c.destinos.is_empty());
        anyhow::ensure!(
            detalhe.estado == EstadoDoBloco::Gerado && !detalhe.itens.is_empty() && tem_destinos,
            "BlocoNaoElegivel"
        );
        if sintetico {
            let url = lista.url_de_disponibilizacao(&instalacao, &url_lista, &numero)?;
            let resposta = abertura.envio.get(&url, cookie)?;
            let codificacao = crate::pagina_do_controle::codificacao_da_tela(&resposta.mime)
                .ok_or(FalhaLeitura::NaoConfirmado)?;
            let html = transporte::decodificar_resposta(resposta)?;
            Some(derivar(
                &instalacao,
                &TelaServida {
                    url: &url,
                    html: &html,
                    codificacao,
                },
                &unidade,
                &numero,
            )?)
        } else {
            Some(super::acao_inline::derivar(
                &instalacao,
                &html_lista,
                &mime_lista,
                &url_lista,
                &unidade,
                &numero,
                AcaoDoSei::BlocoDisponibilizar,
            )?)
        }
    } else {
        if sintetico {
            anyhow::ensure!(
                lista.sem_acao_disponibilizar(&numero)?,
                "AcaoAindaOferecida"
            );
        } else {
            anyhow::ensure!(
                super::acao_inline::contar_ofertas_na_linha(
                    &html_lista,
                    &numero,
                    "acaoDisponibilizar"
                )? == 0,
                "AcaoAindaOferecida"
            );
            super::acao_inline::exigir_oferta_inline(
                &html_lista,
                &numero,
                AcaoDoSei::BlocoCancelarDisponibilizacao,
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
        filtro_ampliado,
    })
}

fn eh_assinatura(tipo: &TipoBloco) -> bool {
    *tipo == TipoBloco::Assinatura
}

#[derive(serde::Serialize)]
struct Recibo {
    bloco: String,
    #[serde(skip_serializing_if = "eh_assinatura")]
    tipo: TipoBloco,
    unidade: String,
    antes: &'static str,
    pretendido: &'static str,
    disponibilizado: bool,
}

fn executar_via<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    colheita: &Colheita<'_>,
    unidade: Option<&str>,
    tipo: TipoBloco,
    alvo: u64,
    confirmar: bool,
    envio: &mut V,
) -> anyhow::Result<Recibo> {
    anyhow::ensure!(
        matches!(tipo, TipoBloco::Assinatura | TipoBloco::Reuniao),
        "TipoDeBlocoInadequado"
    );
    let sintetico = sessao.origem() == ORIGEM;
    if sintetico {
        anyhow::ensure!(tipo == TipoBloco::Assinatura, "TipoDeBlocoInadequado");
    }
    if confirmar {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::BlocoDisponibilizar,
            sessao.origem(),
        )?;
    }
    let Observado {
        foto: mut esperada,
        submissao,
        ..
    } = observar(
        Abertura::nova(sessao, colheita, envio),
        unidade,
        tipo,
        alvo,
        None,
        true,
    )?;
    let numero = esperada.detalhe.numero.clone();
    if confirmar {
        let s = submissao.ok_or(FalhaLeitura::NaoConfirmado)?;
        let instalacao =
            Instalacao::interpretar(sessao.origem()).ok_or(FalhaLeitura::NaoConfirmado)?;
        let url_envio = s.url().to_owned();
        let resposta = enviar_submissao_via(s, sessao.cookie(), |s, c| envio.post(s, c))
            .map_err(|erro| anyhow::Error::new(erro).context(AVISO_EFEITO_INCERTO))?;
        let RespostaDoEnvio::Redirecionamento(r) = resposta else {
            return Err(efeito_incerto());
        };
        let location_ok = if sintetico {
            r.localizacao().is_some_and(|l| {
                l == format!(
                    "controlador.php?acao=bloco_assinatura_listar&acao_origem={}",
                    ACAO.como_na_url()
                )
            })
        } else {
            super::acao_inline::aceite_lista_tipado(
                r.localizacao(),
                &url_envio,
                &instalacao,
                AcaoDoSei::BlocoDisponibilizar,
                tipo,
            )
        };
        let depois = observar(
            Abertura::nova(sessao, colheita, envio),
            Some(&esperada.unidade),
            tipo,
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
        linha.estado = EstadoDoBloco::Disponibilizado;
        esperada.detalhe.estado = EstadoDoBloco::Disponibilizado;
        if !sintetico {
            esperada.cadastro = None;
        }
        let foto_ok = if depois.filtro_ampliado {
            depois.foto.unidade == esperada.unidade
                && depois.foto.cadastro == esperada.cadastro
                && depois.foto.detalhe == esperada.detalhe
                && depois.foto.lista.tipo == esperada.lista.tipo
                && depois.foto.lista.total_declarado >= esperada.lista.total_declarado
                && esperada
                    .lista
                    .itens
                    .iter()
                    .all(|e| depois.foto.lista.itens.contains(e))
        } else {
            depois.foto == esperada
        };
        if !location_ok || !foto_ok {
            return Err(efeito_incerto());
        }
    }
    Ok(Recibo {
        bloco: numero,
        tipo,
        unidade: esperada.unidade,
        antes: "Gerado",
        pretendido: "Disponibilizado",
        disponibilizado: confirmar,
    })
}

pub(super) fn executar(
    cli: &Cli,
    tipo: TipoBloco,
    alvo: u64,
    confirmar: bool,
) -> anyhow::Result<()> {
    let a = configuracao::arquivos_de_acesso()?;
    let sessao = ReferenciasDaSessao::ler(&a.url_controle, &a.origem, &a.cookie)?;
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&a);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let recibo = executar_via(
        &sessao,
        &colheita,
        cli.unidade.as_deref(),
        tipo,
        alvo,
        confirmar,
        &mut EnvioHttps,
    )?;
    if cli.json {
        println!("{}", serde_json::to_string_pretty(&recibo)?);
    } else if confirmar {
        let sufixo = if sessao.origem() == ORIGEM {
            " e conferido na bancada sintética."
        } else {
            " e conferido."
        };
        println!(
            "IES: bloco {} da unidade {} disponibilizado{sufixo}",
            recibo.bloco, recibo.unidade
        );
    } else {
        println!(
            "IES: prévia de disponibilização do bloco {} da unidade {}; nenhum POST.",
            recibo.bloco, recibo.unidade
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_filtro;
