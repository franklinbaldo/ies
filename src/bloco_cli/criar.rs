//! Criação Web de bloco de assinatura: prévia, POST único e releitura.
use super::{
    EnvioDoControle, EnvioHttps, FalhaLeitura, Leitura, ReferenciasDaSessao, abertura::Abertura,
    ler_tipado,
};
use crate::Cli;
use crate::bloco::{self, TipoBloco};
use crate::bloco_estado::EstadoDoBloco;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    consulta_do_controlador, derivar_submissao, enviar_submissao_via, localizar_formulario,
};
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte;
use crate::transporte::envio_post::TelaDoControle;

pub(crate) fn link_novo(html: &HtmlServido) -> Result<String, FalhaLeitura> {
    let dom = arvore(html);
    let mut alvo = None;
    // A lista UnB do Todos publica o mesmo btnNovo nas duas barras.
    for botao in dom.com_id("btnNovo") {
        let url = botao
            .atributo("onclick")
            .and_then(crate::sessao_login::tela::url_do_onclick)
            .ok_or(FalhaLeitura::HtmlDeBlocosInvalido)?;
        if alvo.as_deref().is_some_and(|anterior| anterior != url) {
            return Err(FalhaLeitura::HtmlDeBlocosInvalido);
        }
        alvo = Some(url.to_owned());
    }
    alvo.ok_or(FalhaLeitura::HtmlDeBlocosInvalido)
}

pub(crate) fn campo_descricao(html: &HtmlServido) -> Result<&'static str, FalhaLeitura> {
    let dom = arvore(html);
    let form = localizar_formulario(&dom, "frmBlocoCadastro")?;
    let mut campos = form
        .elementos("textarea")
        .filter_map(|no| match no.atributo("name") {
            Some("txtDescricao") if !no.presente("disabled") => Some("txtDescricao"),
            Some("txaDescricao") if !no.presente("disabled") => Some("txaDescricao"),
            _ => None,
        });
    let campo = campos.next().ok_or(FalhaLeitura::HtmlDeBlocosInvalido)?;
    if campos.next().is_some()
        || !form
            .descendentes()
            .any(|no| no.atributo("name") == Some("sbmCadastrarBloco") && !no.presente("disabled"))
    {
        return Err(FalhaLeitura::HtmlDeBlocosInvalido);
    }
    Ok(campo)
}

/// Valor do select simples observado no cadastro; ausência não é valor vazio.
pub(crate) fn grupo_padrao(html: &HtmlServido) -> Result<Option<String>, FalhaLeitura> {
    let dom = arvore(html);
    let form = localizar_formulario(&dom, "frmBlocoCadastro")?;
    let Some(grupo) = form
        .elementos("select")
        .find(|no| no.atributo("name") == Some("selGrupoBloco"))
    else {
        return Ok(None);
    };
    if grupo.presente("disabled") {
        return Ok(None);
    }
    let opcao = grupo
        .elementos("option")
        .filter(|no| no.presente("selected"))
        .last()
        .or_else(|| {
            grupo
                .elementos("option")
                .find(|no| !no.presente("disabled"))
        });
    Ok(opcao.filter(|no| !no.presente("disabled")).map(|no| {
        no.atributo("value")
            .map_or_else(|| no.texto().trim().to_owned(), str::to_owned)
    }))
}

const fn operacao_criar(tipo: TipoBloco) -> OperacaoDeFormulario {
    OperacaoDeFormulario {
        acao: tipo.acao_cadastrar(),
        formulario: "frmBlocoCadastro",
        envio: EnvioDoFormulario::BotaoDeEnvio("sbmCadastrarBloco"),
        campos_ocultos_exigidos: &[],
        campos_ocultos_reescritos: &[],
        campos_usuario: &["txtDescricao", "txaDescricao", "selGrupoBloco"],
        resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
        unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
        efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
            o_que: EstadoDoProcesso::BlocoCriadoNaUnidade,
        },
    }
}

/// Projeta os campos observados pelo construtor comum, sem tocar na rede.
#[cfg(test)]
pub(crate) fn derivar_cadastro(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    descricao: &str,
    grupo: &str,
) -> Result<SubmissaoDerivada, FalhaLeitura> {
    derivar_cadastro_tipado(
        instalacao,
        tela,
        unidade,
        descricao,
        grupo,
        TipoBloco::Assinatura,
    )
}

pub(crate) fn derivar_cadastro_tipado(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    descricao: &str,
    grupo: &str,
    tipo: TipoBloco,
) -> Result<SubmissaoDerivada, FalhaLeitura> {
    let campo = campo_descricao(tela.html)?;
    let operacao = operacao_criar(tipo);
    Ok(derivar_submissao(
        &operacao,
        instalacao,
        tela,
        Some(unidade),
        &[(campo, descricao), ("selGrupoBloco", grupo)],
    )?)
}

#[cfg(test)]
pub(crate) fn id_do_aceite<'a>(local: &'a str, url: &str) -> Option<&'a str> {
    id_do_aceite_tipado(local, url, TipoBloco::Assinatura)
}

pub(crate) fn id_do_aceite_tipado<'a>(
    local: &'a str,
    url: &str,
    tipo: TipoBloco,
) -> Option<&'a str> {
    let consulta = ConsultaDoControlador::ler(consulta_do_controlador(local, url)?).ok()?;
    if consulta.acao().ok()? != tipo.acao().como_na_url() {
        return None;
    }
    let id = consulta.unico("id_bloco").ok()?;
    (!id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())).then_some(id)
}

fn conferir_criacao<'a>(
    antes: &bloco::ListaDeBlocos,
    depois: &'a bloco::ListaDeBlocos,
    id: &str,
    descricao: &str,
) -> Option<&'a bloco::BlocoLido> {
    if antes.itens.iter().any(|b| b.numero == id) {
        return None;
    }
    let descricao_visivel = descricao
        .replace('\u{a0}', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    depois.itens.iter().find(|b| {
        b.numero == id && b.estado == EstadoDoBloco::Gerado && b.descricao == descricao_visivel
    })
}

pub(super) struct ResultadoCriacao {
    unidade: String,
    grupo: String,
    pub(super) bloco: Option<bloco::BlocoLido>,
}

#[cfg(test)]
pub(super) fn criar_via<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade_esperada: Option<&str>,
    descricao: &str,
    confirmar: bool,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> Result<ResultadoCriacao, FalhaLeitura> {
    criar_via_tipado(
        sessao,
        unidade_esperada,
        TipoBloco::Assinatura,
        descricao,
        confirmar,
        colheita,
        envio,
    )
}

pub(super) fn criar_via_tipado<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade_esperada: Option<&str>,
    tipo: TipoBloco,
    descricao: &str,
    confirmar: bool,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> Result<ResultadoCriacao, FalhaLeitura> {
    let esperada = unidade_esperada.map(|v| v.split_whitespace().collect::<Vec<_>>().join(" "));
    let mut abertura = Abertura::nova(sessao, colheita, envio);
    let (unidade, instalacao, url_lista, lista, lista_reutilizavel) =
        if let Some((unidade, guardada)) = abertura.guardada(tipo, esperada.as_deref())? {
            let reutilizavel = super::conferir_escopo_da_lista(
                &guardada.tela,
                &guardada.tela.html,
                "frmBlocoLista",
                tipo.acao(),
                &unidade,
            )
            .map(|()| guardada.tela.url.clone());
            let tela = guardada.tela;
            (unidade, tela.instalacao, tela.url, tela.html, reutilizavel)
        } else {
            let (controle, unidade) = abertura.controle(esperada.as_deref())?;
            let instalacao = controle.instalacao;
            let url = bloco::link_do_menu(&instalacao, &controle.url, &controle.html, tipo)?;
            let publicada = abertura.publicada(&instalacao, &url, tipo, &unidade)?;
            let reutilizavel = super::conferir_escopo_da_lista(
                &publicada.tela,
                &publicada.tela.html,
                "frmBlocoLista",
                tipo.acao(),
                &unidade,
            )
            .map(|()| publicada.tela.url.clone());
            let tela = publicada.tela;
            (unidade, tela.instalacao, tela.url, tela.html, reutilizavel)
        };
    let cookie = sessao.cookie().valor()?;
    let url = bloco::resolver_link(
        &instalacao,
        &url_lista,
        &link_novo(&lista)?,
        tipo.acao_cadastrar(),
        None,
    )?;
    let resposta = envio.get(&url, cookie)?;
    let codificacao =
        codificacao_da_tela(&resposta.mime).ok_or(FalhaLeitura::HtmlDeBlocosInvalido)?;
    let cadastro = transporte::decodificar_resposta(resposta)?;
    let grupo = grupo_padrao(&cadastro)?.ok_or(FalhaLeitura::HtmlDeBlocosInvalido)?;
    let tela = TelaServida {
        url: &url,
        html: &cadastro,
        codificacao,
    };
    let submissao = derivar_cadastro_tipado(&instalacao, &tela, &unidade, descricao, &grupo, tipo)?;
    if confirmar {
        let antes = bloco::ler_lista(&lista, tipo)?.lista;
        // Ausência numa página parcial não prova novidade. Não gravar nesse caso.
        if antes.itens.len() != antes.total_declarado || !bloco::escopo_criacao(&lista) {
            return Err(FalhaLeitura::NaoConfirmado);
        }
        let resposta = enviar_submissao_via(submissao, sessao.cookie(), |sub, cookie| {
            envio.post(sub, cookie)
        });
        let Ok(RespostaDoEnvio::Redirecionamento(r)) = resposta else {
            return Err(FalhaLeitura::NaoConfirmado);
        };
        let id = r
            .localizacao()
            .and_then(|l| id_do_aceite_tipado(l, r.url_do_envio(), tipo));
        let (depois, escopo) = if let Some(url) = lista_reutilizavel.as_deref() {
            match reler_lista_publicada(sessao, colheita, envio, &instalacao, url, &unidade, tipo) {
                Ok(relido) => relido,
                Err(erro) if pode_recuperar_oferta(&erro) => {
                    colheita.esquecer_link_lido(tipo.acao(), &unidade, url);
                    reler_lista_com_navegacao(sessao, colheita, envio, &unidade, tipo)
                        .map_err(|_| FalhaLeitura::NaoConfirmado)?
                }
                Err(_) => return Err(FalhaLeitura::NaoConfirmado),
            }
        } else {
            reler_lista_com_navegacao(sessao, colheita, envio, &unidade, tipo)
                .map_err(|_| FalhaLeitura::NaoConfirmado)?
        };
        if !escopo {
            return Err(FalhaLeitura::NaoConfirmado);
        }
        let id = id.ok_or(FalhaLeitura::NaoConfirmado)?;
        let bloco =
            conferir_criacao(&antes, &depois, id, descricao).ok_or(FalhaLeitura::NaoConfirmado)?;
        return Ok(ResultadoCriacao {
            unidade,
            grupo,
            bloco: Some(bloco.clone()),
        });
    }
    Ok(ResultadoCriacao {
        unidade,
        grupo,
        bloco: None,
    })
}

fn pode_recuperar_oferta(erro: &FalhaLeitura) -> bool {
    matches!(erro, FalhaLeitura::UnidadeInesperada)
        || matches!(
            erro,
            FalhaLeitura::Transporte(transporte)
                if transporte.status_http().is_some_and(|r| matches!(r.status, 404 | 410))
        )
}

fn reler_lista_publicada<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    colheita: &Colheita<'_>,
    envio: &mut V,
    instalacao: &Instalacao,
    url: &str,
    unidade: &str,
    tipo: TipoBloco,
) -> Result<(bloco::ListaDeBlocos, bool), FalhaLeitura> {
    let mut abertura = Abertura::nova(sessao, colheita, envio);
    let (html, mime) = abertura.get(instalacao, url)?;
    let tela = TelaDoControle {
        url: url.to_owned(),
        html,
        mime,
        instalacao: instalacao.clone(),
    };
    if super::conferir_escopo_da_lista(&tela, &tela.html, "frmBlocoLista", tipo.acao(), unidade)
        .is_none()
    {
        return Err(FalhaLeitura::UnidadeInesperada);
    }
    let escopo = bloco::escopo_criacao(&tela.html);
    let lista = bloco::ler_lista(&tela.html, tipo)?.lista;
    Ok((lista, escopo))
}

fn reler_lista_com_navegacao<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    colheita: &Colheita<'_>,
    envio: &mut V,
    unidade: &str,
    tipo: TipoBloco,
) -> Result<(bloco::ListaDeBlocos, bool), FalhaLeitura> {
    let relido = ler_tipado(
        Abertura::nova(sessao, colheita, envio),
        Some(unidade),
        tipo,
        None,
        None,
    )?;
    let escopo = relido.escopo_criacao;
    let Leitura::Lista(lista) = relido.leitura else {
        return Err(FalhaLeitura::NaoConfirmado);
    };
    Ok((lista, escopo))
}

fn nome_tipo_bloco(tipo: TipoBloco) -> &'static str {
    match tipo {
        TipoBloco::Assinatura => "de assinatura",
        TipoBloco::Interno => "interno",
        TipoBloco::Reuniao => "de reunião",
    }
}

pub(super) fn executar(
    cli: &Cli,
    tipo: TipoBloco,
    descricao: &str,
    confirmar: bool,
) -> anyhow::Result<()> {
    anyhow::ensure!(!descricao.trim().is_empty(), "descrição do bloco vazia");
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    if confirmar {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::BlocoCriar,
            sessao.origem(),
        )?;
    }
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let resultado = criar_via_tipado(
        &sessao,
        cli.unidade.as_deref(),
        tipo,
        descricao,
        confirmar,
        &colheita,
        &mut EnvioHttps,
    )?;
    if cli.json {
        let valor = if let Some(bloco) = resultado.bloco {
            serde_json::json!({
                "unidade": resultado.unidade,
                "tipo_bloco": tipo,
                "descricao": descricao,
                "grupo_padrao": resultado.grupo,
                "bloco": bloco,
                "confirmado": true,
                "alterado": true
            })
        } else {
            serde_json::json!({
                "unidade": resultado.unidade,
                "tipo_bloco": tipo,
                "descricao": descricao,
                "grupo_padrao": resultado.grupo,
                "confirmado": false,
                "alterado": false
            })
        };
        println!("{}", serde_json::to_string_pretty(&valor)?);
    } else if let Some(bloco) = resultado.bloco {
        println!(
            "IES: bloco {} {} criado e conferido: {descricao}.",
            nome_tipo_bloco(tipo),
            bloco.numero
        );
    } else {
        println!(
            "IES: prévia de novo bloco {}: {descricao}. Nada gravado.",
            nome_tipo_bloco(tipo)
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests;
