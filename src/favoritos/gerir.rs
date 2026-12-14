//! Alteração e exclusão de Favoritos existentes (`protocolo_modelo_alterar` e `protocolo_modelo_excluir`).
use super::{
    acao_excluir_do_html, campo_oculto_unico, ler_opcoes_grupo, ler_textarea,
    resolver_grupo_select, validar_descricao,
};
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, FalhaNaTentativa,
    OperacaoDeFormulario, TelaServida, derivar_submissao, derivar_submissao_com_action,
    tentar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::legenda::Legenda;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::paginacao_infra::{AlcanceDaLista, PAGINA_ATUAL, TelaPaginavel};
use crate::tela_html::arvore;
use crate::transporte::envio_post::{decodificar_tela_get, enviar_post, ler_tela_via};
use crate::transporte::sessao::{CookieDaSessao, ReferenciasDaSessao};
use crate::transporte::{self, FalhaTransporte};
use crate::unidade_favoritos::{self, Favorito};
use crate::url_observada::UrlHttps;
use anyhow::{Context, ensure};

const ALTERAR: AcaoDoSei = AcaoDoSei::ProtocoloModeloAlterar;
const EXCLUIR: AcaoDoSei = AcaoDoSei::ProtocoloModeloExcluir;
const FORMULARIO_CADASTRO: &str = "frmProtocoloModeloCadastro";

const ALTERAR_OP: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ALTERAR,
    formulario: FORMULARIO_CADASTRO,
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmAlterarProtocoloModelo"),
    campos_ocultos_exigidos: &[
        "hdnInfraTipoPagina",
        "hdnIdProtocoloModelo",
        "hdnIdProtocolo",
    ],
    campos_ocultos_reescritos: &[],
    campos_usuario: &["selGrupoProtocoloModelo", "txaDescricao"],
    resultado: crate::formulario_web::ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraCadastroDeFavoritosDaUnidade,
};

const EXCLUIR_OP: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: EXCLUIR,
    formulario: unidade_favoritos::FORMULARIO,
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &[
        "hdnInfraTipoPagina",
        "hdnInfraItemId",
        "hdnInfraItensSelecionados",
    ],
    campos_ocultos_reescritos: &["hdnInfraItemId", "hdnInfraItensSelecionados"],
    campos_usuario: &[],
    resultado: crate::formulario_web::ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::AlteraCadastroDeFavoritosDaUnidade,
};

fn validar_url(
    instalacao: &Instalacao,
    origem: &str,
    href: &str,
    acao: AcaoDoSei,
) -> anyhow::Result<String> {
    let url = if href.contains("://") {
        href.to_owned()
    } else {
        ensure!(
            !href.starts_with('/') && !href.contains(".."),
            "Link fora da forma esperada para {}",
            acao.como_na_url()
        );
        format!("{origem}/{href}")
    };
    let alvo = UrlHttps::interpretar(&url).context("URL inválida")?;
    ensure!(
        instalacao.autoriza_controlador(alvo.host, alvo.caminho),
        "Host não autorizado"
    );
    let consulta = ConsultaDoControlador::ler(alvo.consulta.context("URL sem consulta")?)?;
    ensure!(
        consulta.acao() == Ok(acao.como_na_url()),
        "Ação inesperada no link"
    );
    let hash = consulta.unico("infra_hash")?;
    ensure!(
        hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()),
        "infra_hash inválido"
    );
    Ok(url)
}

fn executar_post_unico(
    submissao: crate::formulario_web::SubmissaoDerivada,
    cookie: &CookieDaSessao,
) -> anyhow::Result<()> {
    match tentar_submissao_via(submissao, cookie, enviar_post) {
        Ok(_) => Ok(()),
        Err(FalhaNaTentativa::AntesDoTransporte(erro)) => Err(erro.into()),
        Err(FalhaNaTentativa::RecusaExplicitaDoSei(msg)) => Err(
            crate::formulario_web::ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(msg).into(),
        ),
        Err(FalhaNaTentativa::AposChamarTransporte(erro)) => Err(erro.into()),
    }
}

fn ler_lista_fresca(
    sessao: &ReferenciasDaSessao,
    unidade: &str,
) -> anyhow::Result<unidade_favoritos::Lista> {
    let indice_vazio = crate::indice_local::IndiceLocal::desligado();
    let sem_cache = Colheita::das_referencias(&indice_vazio, sessao);
    unidade_favoritos::ler_via_com_alcance(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        Some(unidade),
        AlcanceDaLista::Todas,
        &sem_cache,
        transporte::get_https,
        enviar_post,
    )
}

pub(crate) fn alterar(
    unidade_pedida: Option<&str>,
    json: bool,
    id: &str,
    descricao: Option<&str>,
    grupo: Option<&str>,
    sem_grupo: bool,
    confirmar: bool,
) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    if confirmar {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::FavoritoAlterar,
            sessao.origem(),
        )?;
    }
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let lista = unidade_favoritos::ler_via_com_alcance(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        unidade_pedida,
        AlcanceDaLista::Todas,
        &colheita,
        transporte::get_https,
        enviar_post,
    )?;
    let mut reqs = lista.requisicoes;
    let alvo =
        lista.itens.iter().find(|f| f.id == id).with_context(|| {
            format!("Favorito {id} não encontrado na unidade {}", lista.unidade)
        })?;
    let href_alterar = alvo
        .alterar
        .as_deref()
        .with_context(|| format!("Link de alteração ausente para favorito {id}"))?;
    let instalacao =
        Instalacao::interpretar(sessao.origem()).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    let url_alterar = validar_url(&instalacao, sessao.origem(), href_alterar, ALTERAR)?;
    reqs += 1;
    let (html_form, mime_form) = decodificar_tela_get(
        &instalacao,
        &url_alterar,
        transporte::get_https(&url_alterar, sessao.cookie().valor()?)?,
    )?;
    let dom = arvore(&html_form);
    let form = crate::formulario_web::localizar_formulario(&dom, FORMULARIO_CADASTRO)?;
    ensure!(
        campo_oculto_unico(form, "hdnIdProtocoloModelo")? == id,
        "ID do favorito no cadastro diverge do solicitado"
    );
    let opcoes_grupo = ler_opcoes_grupo(form)?;
    let desc_anterior =
        validar_descricao(&ler_textarea(form, "txaDescricao")?).map_err(anyhow::Error::msg)?;
    let grupo_atual_opt = opcoes_grupo
        .iter()
        .find(|o| o.selecionada && o.valor != "null");
    let escolhido = if sem_grupo {
        resolver_grupo_select(&opcoes_grupo, None)?
    } else if let Some(g) = grupo {
        resolver_grupo_select(&opcoes_grupo, Some(g))?
    } else if let Some(atual) = grupo_atual_opt {
        atual
    } else {
        resolver_grupo_select(&opcoes_grupo, None)?
    };
    let desc_nova = match descricao {
        Some(d) => validar_descricao(d).map_err(anyhow::Error::msg)?,
        None => desc_anterior.clone(),
    };
    let grupo_anterior = grupo_atual_opt.map(|o| o.nome.clone()).unwrap_or_default();
    let grupo_novo = if escolhido.valor == "null" {
        String::new()
    } else {
        escolhido.nome.clone()
    };
    let cod = codificacao_da_tela(&mime_form)
        .context("Codificação do formulário de alteração de favorito desconhecida")?;
    let submissao = derivar_submissao(
        &ALTERAR_OP,
        &instalacao,
        &TelaServida {
            url: &url_alterar,
            html: &html_form,
            codificacao: cod,
        },
        Some(&lista.unidade),
        &[
            ("selGrupoProtocoloModelo", &escolhido.valor),
            ("txaDescricao", &desc_nova),
        ],
    )?;
    if !confirmar {
        let out = serde_json::json!({
            "unidade": lista.unidade,
            "operacao": "alterar",
            "id": id,
            "protocolo": alvo.protocolo,
            "descricao_anterior": desc_anterior,
            "descricao": desc_nova,
            "grupo_anterior": grupo_anterior,
            "grupo": grupo_novo,
            "confirmado": false,
            "alterado": false,
            "requisicoes": reqs,
        });
        if json {
            println!("{out}");
        } else {
            println!(
                "Prévia: alterar favorito {} ({}) em {} (grupo: {:?} -> {:?}, descrição: {:?} -> {:?}). Nenhuma escrita. Requisições: {}.",
                id,
                alvo.protocolo,
                lista.unidade,
                grupo_anterior,
                grupo_novo,
                desc_anterior,
                desc_nova,
                reqs
            );
        }
        return Ok(());
    }
    reqs += 1;
    executar_post_unico(submissao, sessao.cookie())?;
    let depois = ler_lista_fresca(&sessao, &lista.unidade)?;
    reqs += depois.requisicoes;
    let relido = depois
        .itens
        .iter()
        .find(|f| f.id == id && f.descricao == desc_nova && f.grupo == grupo_novo)
        .context("Alteração do favorito não confirmada na releitura independente")?;
    let out = serde_json::json!({
        "unidade": lista.unidade,
        "operacao": "alterar",
        "id": relido.id,
        "protocolo": relido.protocolo,
        "descricao_anterior": desc_anterior,
        "descricao": relido.descricao,
        "grupo_anterior": grupo_anterior,
        "grupo": relido.grupo,
        "confirmado": true,
        "alterado": true,
        "requisicoes": reqs,
    });
    if json {
        println!("{out}");
    } else {
        println!(
            "Favorito {} ({}) alterado em {}. Requisições: {}.",
            relido.id, relido.protocolo, lista.unidade, reqs
        );
    }
    Ok(())
}

pub(crate) fn excluir(
    unidade_pedida: Option<&str>,
    json: bool,
    id: &str,
    confirmar: bool,
) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    if confirmar {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::FavoritoExcluir,
            sessao.origem(),
        )?;
    }
    let instalacao =
        Instalacao::interpretar(sessao.origem()).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    let mut reqs = 0usize;
    let mut g = |u: &str, c: &str| {
        reqs += 1;
        transporte::get_https(u, c)
    };
    let controle = ler_tela_via(
        sessao.url_do_controle(),
        sessao.cookie(),
        sessao.origem(),
        &mut g,
    )?;
    let unidade = crate::controle_reconhecido::unidade_do_controle(&controle.html)?;
    ensure!(
        unidade_pedida.is_none_or(|u| u == unidade),
        "Unidade inesperada"
    );
    let url_lista = unidade_favoritos::link_da_lista(&controle.html, sessao.origem())?;
    let (html_lista, mime_lista) = decodificar_tela_get(
        &instalacao,
        &url_lista,
        g(&url_lista, sessao.cookie().valor()?)?,
    )?;
    ensure!(
        crate::controle_contexto::unidade_publicada_compativel(&arvore(&html_lista), &unidade)?,
        "Unidade inesperada na lista de favoritos"
    );
    let (legenda, itens) = unidade_favoritos::ler_pagina(&html_lista)?;
    let (alvo, tela_alvo) = localizar_favorito_na_lista(
        &instalacao,
        sessao.cookie(),
        &unidade,
        TelaPaginavel {
            url: url_lista,
            mime: mime_lista,
            html: html_lista,
        },
        legenda,
        itens,
        id,
        &mut reqs,
    )?;
    if !confirmar {
        let out = serde_json::json!({
            "unidade": unidade,
            "operacao": "excluir",
            "id": alvo.id,
            "protocolo": alvo.protocolo,
            "descricao": alvo.descricao,
            "grupo": alvo.grupo,
            "confirmado": false,
            "alterado": false,
            "requisicoes": reqs,
        });
        if json {
            println!("{out}");
        } else {
            println!(
                "Prévia: excluir favorito {} ({}, grupo: {:?}) em {}. Nenhuma escrita. Requisições: {}.",
                alvo.id, alvo.protocolo, alvo.grupo, unidade, reqs
            );
        }
        return Ok(());
    }
    let href_excluir = acao_excluir_do_html(tela_alvo.html.as_str(), EXCLUIR.como_na_url())
        .context("Script acaoExcluir para favorito ausente")?;
    let _url_excluir = validar_url(&instalacao, sessao.origem(), &href_excluir, EXCLUIR)?;
    let cod = codificacao_da_tela(&tela_alvo.mime)
        .context("Codificação da lista de favoritos desconhecida")?;
    let submissao = derivar_submissao_com_action(
        &EXCLUIR_OP,
        &instalacao,
        &TelaServida {
            url: &tela_alvo.url,
            html: &tela_alvo.html,
            codificacao: cod,
        },
        Some(&unidade),
        &[("hdnInfraItemId", id), ("hdnInfraItensSelecionados", "")],
        Some(&href_excluir),
    )?;
    reqs += 1;
    executar_post_unico(submissao, sessao.cookie())?;
    let depois = ler_lista_fresca(&sessao, &unidade)?;
    reqs += depois.requisicoes;
    ensure!(
        depois.itens.iter().all(|f| f.id != id),
        "Favorito {id} ainda aparece na lista relida após exclusão"
    );
    let out = serde_json::json!({
        "unidade": unidade,
        "operacao": "excluir",
        "id": alvo.id,
        "protocolo": alvo.protocolo,
        "descricao": alvo.descricao,
        "grupo": alvo.grupo,
        "confirmado": true,
        "alterado": true,
        "requisicoes": reqs,
    });
    if json {
        println!("{out}");
    } else {
        println!(
            "Favorito {} ({}) excluído em {}. Requisições: {}.",
            alvo.id, alvo.protocolo, unidade, reqs
        );
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn localizar_favorito_na_lista(
    instalacao: &Instalacao,
    cookie: &CookieDaSessao,
    unidade: &str,
    tela_inicial: TelaPaginavel,
    legenda_inicial: Legenda,
    itens_inicial: Vec<Favorito>,
    id: &str,
    reqs: &mut usize,
) -> anyhow::Result<(Favorito, TelaPaginavel)> {
    if let Some(encontrado) = itens_inicial.into_iter().find(|f| f.id == id) {
        return Ok((encontrado, tela_inicial));
    }
    let total_paginas = legenda_inicial
        .faixa
        .as_ref()
        .map(|f| {
            let tam = (f.fim - f.inicio + 1).max(1);
            legenda_inicial.total.div_ceil(tam)
        })
        .unwrap_or(1);
    let mut pagina_atual = 1usize;
    let mut tela = tela_inicial;
    while pagina_atual < total_paginas {
        pagina_atual += 1;
        let cod = codificacao_da_tela(&tela.mime).context("Codificação desconhecida")?;
        let indice_zero = (pagina_atual - 1).to_string();
        let sub = derivar_submissao(
            &unidade_favoritos::PAGINAR,
            instalacao,
            &TelaServida {
                url: &tela.url,
                html: &tela.html,
                codificacao: cod,
            },
            Some(unidade),
            &[(PAGINA_ATUAL, &indice_zero)],
        )?;
        *reqs += 1;
        let resp = enviar_post(sub, cookie.valor()?)?;
        let (html, mime) = decodificar_tela_get(instalacao, &tela.url, resp.resposta)?;
        let (_, itens) = unidade_favoritos::ler_pagina(&html)?;
        let nova_tela = TelaPaginavel {
            url: tela.url.clone(),
            mime,
            html,
        };
        if let Some(encontrado) = itens.into_iter().find(|f| f.id == id) {
            return Ok((encontrado, nova_tela));
        }
        tela = nova_tela;
    }
    anyhow::bail!("Favorito {id} não encontrado na unidade {unidade}")
}
