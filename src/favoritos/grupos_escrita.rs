//! Criação, alteração e exclusão de Grupos de Favoritos (`grupo_protocolo_modelo_*`).
use super::grupos::{
    ALTERAR, CADASTRAR, EXCLUIR, FORMULARIO_CADASTRO, FORMULARIO_LISTA, GrupoFavorito, PAGINAR,
    abrir_lista, ler_com_alcance, ler_pagina, url_do_botao_ou_link, validar_url_acao,
};
use super::{acao_excluir_do_html, campo_oculto_unico, validar_nome_grupo};
use crate::colheita_do_controle::Colheita;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, FalhaNaTentativa,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, TelaServida, derivar_submissao,
    derivar_submissao_com_action, tentar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::legenda::Legenda;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::paginacao_infra::{AlcanceDaLista, PAGINA_ATUAL, TelaPaginavel, coletar_alcance};
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::envio_post::{decodificar_tela_get, enviar_post};
use crate::transporte::sessao::{CookieDaSessao, ReferenciasDaSessao};
use crate::transporte::{self, FalhaTransporte};
use anyhow::{Context, ensure};
use std::io::Read;

const CRIAR_OP: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: CADASTRAR,
    formulario: FORMULARIO_CADASTRO,
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmCadastrarGrupoProtocoloModelo"),
    campos_ocultos_exigidos: &["hdnInfraTipoPagina", "hdnIdGrupoProtocoloModelo"],
    campos_ocultos_reescritos: &[],
    campos_usuario: &["txtNome"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::AlteraCadastroDeGruposDeFavoritosDaUnidade,
};

const ALTERAR_OP: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ALTERAR,
    formulario: FORMULARIO_CADASTRO,
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmAlterarGrupoProtocoloModelo"),
    campos_ocultos_exigidos: &["hdnInfraTipoPagina", "hdnIdGrupoProtocoloModelo"],
    campos_ocultos_reescritos: &[],
    campos_usuario: &["txtNome"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::AlteraCadastroDeGruposDeFavoritosDaUnidade,
};

const EXCLUIR_OP: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: EXCLUIR,
    formulario: FORMULARIO_LISTA,
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &[
        "hdnInfraTipoPagina",
        "hdnInfraItemId",
        "hdnInfraItensSelecionados",
    ],
    campos_ocultos_reescritos: &["hdnInfraItemId", "hdnInfraItensSelecionados"],
    campos_usuario: &[],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::AlteraCadastroDeGruposDeFavoritosDaUnidade,
};

fn extrair_nome_cadastro(html: &HtmlServido, id_esperado: &str) -> anyhow::Result<String> {
    let dom = arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, FORMULARIO_CADASTRO)?;
    let id = campo_oculto_unico(form, "hdnIdGrupoProtocoloModelo")?;
    ensure!(
        id == id_esperado,
        "ID do grupo de favoritos no cadastro diverge do esperado"
    );
    let mut campos = form
        .descendentes()
        .filter(|e| e.nome() == "input" && e.atributo("name") == Some("txtNome"));
    let campo = campos
        .next()
        .context("Campo txtNome ausente no cadastro de grupo")?;
    ensure!(campos.next().is_none(), "Campo txtNome repetido");
    Ok(campo.atributo("value").unwrap_or_default().to_owned())
}

fn executar_post_unico<P: Read>(
    submissao: crate::formulario_web::SubmissaoDerivada,
    cookie: &CookieDaSessao,
    post: impl FnOnce(
        crate::formulario_web::SubmissaoDerivada,
        &str,
    ) -> Result<crate::formulario_web::RespostaDoPost<P>, FalhaTransporte>,
) -> anyhow::Result<RespostaDoEnvio> {
    match tentar_submissao_via(submissao, cookie, post) {
        Ok(resp) => Ok(resp),
        Err(FalhaNaTentativa::AntesDoTransporte(erro)) => Err(erro.into()),
        Err(FalhaNaTentativa::RecusaExplicitaDoSei(msg)) => Err(
            crate::formulario_web::ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(msg).into(),
        ),
        Err(FalhaNaTentativa::AposChamarTransporte(erro)) => Err(erro.into()),
    }
}

pub(crate) fn criar(
    unidade_pedida: Option<&str>,
    json: bool,
    nome: &str,
    confirmar: bool,
) -> anyhow::Result<()> {
    let nome = validar_nome_grupo(nome).map_err(anyhow::Error::msg)?;
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    if confirmar {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::GrupoFavoritoCriar,
            sessao.origem(),
        )?;
    }
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let mut reqs = 0usize;
    let (instalacao, unidade, tela, legenda, itens) = abrir_lista(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        unidade_pedida,
        &colheita,
        true,
        &mut |u, c| {
            reqs += 1;
            transporte::get_https(u, c)
        },
    )?;
    let antes = coletar_alcance(
        &PAGINAR,
        &instalacao,
        sessao.cookie(),
        &unidade,
        AlcanceDaLista::Todas,
        tela.clone(),
        legenda,
        itens,
        ler_pagina,
        |sub, c| {
            reqs += 1;
            enviar_post(sub, c)
        },
        Some(|item: &GrupoFavorito| item.id.as_str()),
    )?;
    let duplicado = antes
        .itens
        .iter()
        .any(|g| g.nome.eq_ignore_ascii_case(&nome) || g.nome == nome);
    ensure!(
        !duplicado,
        "A unidade já possui grupo de favoritos com o nome {nome:?}"
    );
    let url_novo = url_do_botao_ou_link(&tela.html, sessao.origem(), &instalacao, CADASTRAR)?;
    reqs += 1;
    let (html_form, mime_form) = decodificar_tela_get(
        &instalacao,
        &url_novo,
        transporte::get_https(&url_novo, sessao.cookie().valor()?)?,
    )?;
    let _ = extrair_nome_cadastro(&html_form, "")?;
    let cod = codificacao_da_tela(&mime_form)
        .context("Codificação do formulário de grupo desconhecida")?;
    let submissao = derivar_submissao(
        &CRIAR_OP,
        &instalacao,
        &TelaServida {
            url: &url_novo,
            html: &html_form,
            codificacao: cod,
        },
        Some(&unidade),
        &[("txtNome", &nome)],
    )?;
    if !confirmar {
        let out = serde_json::json!({
            "unidade": unidade,
            "operacao": "criar",
            "nome": nome,
            "confirmado": false,
            "alterado": false,
            "requisicoes": reqs,
        });
        if json {
            println!("{out}");
        } else {
            println!(
                "Prévia: criar grupo de favoritos {:?} em {}. Nenhuma escrita. Requisições: {}.",
                nome, unidade, reqs
            );
        }
        return Ok(());
    }
    reqs += 1;
    let _resp = executar_post_unico(submissao, sessao.cookie(), enviar_post)?;
    let depois = ler_com_alcance(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        Some(&unidade),
        AlcanceDaLista::Todas,
        &colheita,
        false,
        transporte::get_https,
        enviar_post,
    )?;
    let total_reqs = reqs + depois.requisicoes;
    let criado = depois
        .itens
        .iter()
        .filter(|item| !antes.itens.iter().any(|prev| prev.id == item.id))
        .find(|item| item.nome == nome)
        .context("Grupo de favoritos criado não encontrado na releitura independente")?;
    let out = serde_json::json!({
        "unidade": unidade,
        "operacao": "criar",
        "id": criado.id,
        "nome": criado.nome,
        "confirmado": true,
        "alterado": true,
        "requisicoes": total_reqs,
    });
    if json {
        println!("{out}");
    } else {
        println!(
            "Grupo de favoritos criado: {} ({:?}) em {}. Requisições: {}.",
            criado.id, criado.nome, unidade, total_reqs
        );
    }
    Ok(())
}

pub(crate) fn alterar(
    unidade_pedida: Option<&str>,
    json: bool,
    id: &str,
    novo_nome: &str,
    confirmar: bool,
) -> anyhow::Result<()> {
    let novo_nome = validar_nome_grupo(novo_nome).map_err(anyhow::Error::msg)?;
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    if confirmar {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::GrupoFavoritoAlterar,
            sessao.origem(),
        )?;
    }
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let lista = ler_com_alcance(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        unidade_pedida,
        AlcanceDaLista::Todas,
        &colheita,
        true,
        transporte::get_https,
        enviar_post,
    )?;
    let mut reqs = lista.requisicoes;
    let alvo = lista
        .itens
        .iter()
        .find(|g| g.id == id)
        .with_context(|| format!("Grupo de favoritos {id} não encontrado"))?;
    let href_alterar = alvo
        .alterar
        .as_deref()
        .with_context(|| format!("Link de alteração ausente para grupo {id}"))?;
    let instalacao =
        Instalacao::interpretar(sessao.origem()).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    let url_alterar = validar_url_acao(&instalacao, sessao.origem(), href_alterar, ALTERAR)?;
    reqs += 1;
    let (html_form, mime_form) = decodificar_tela_get(
        &instalacao,
        &url_alterar,
        transporte::get_https(&url_alterar, sessao.cookie().valor()?)?,
    )?;
    let nome_anterior = extrair_nome_cadastro(&html_form, id)?;
    let cod = codificacao_da_tela(&mime_form)
        .context("Codificação do formulário de alteração desconhecida")?;
    let submissao = derivar_submissao(
        &ALTERAR_OP,
        &instalacao,
        &TelaServida {
            url: &url_alterar,
            html: &html_form,
            codificacao: cod,
        },
        Some(&lista.unidade),
        &[("txtNome", &novo_nome)],
    )?;
    if !confirmar {
        let out = serde_json::json!({
            "unidade": lista.unidade,
            "operacao": "alterar",
            "id": id,
            "nome_anterior": nome_anterior,
            "nome": novo_nome,
            "confirmado": false,
            "alterado": false,
            "requisicoes": reqs,
        });
        if json {
            println!("{out}");
        } else {
            println!(
                "Prévia: renomear grupo de favoritos {} de {:?} para {:?} em {}. Nenhuma escrita. Requisições: {}.",
                id, nome_anterior, novo_nome, lista.unidade, reqs
            );
        }
        return Ok(());
    }
    reqs += 1;
    let _resp = executar_post_unico(submissao, sessao.cookie(), enviar_post)?;
    let depois = ler_com_alcance(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        Some(&lista.unidade),
        AlcanceDaLista::Todas,
        &colheita,
        false,
        transporte::get_https,
        enviar_post,
    )?;
    reqs += depois.requisicoes;
    let atualizado = depois
        .itens
        .iter()
        .find(|g| g.id == id && g.nome == novo_nome)
        .context("Alteração do grupo de favoritos não confirmada na releitura")?;
    let out = serde_json::json!({
        "unidade": lista.unidade,
        "operacao": "alterar",
        "id": atualizado.id,
        "nome_anterior": nome_anterior,
        "nome": atualizado.nome,
        "confirmado": true,
        "alterado": true,
        "requisicoes": reqs,
    });
    if json {
        println!("{out}");
    } else {
        println!(
            "Grupo de favoritos {} alterado para {:?} em {}. Requisições: {}.",
            atualizado.id, atualizado.nome, lista.unidade, reqs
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
            crate::origem_de_treinamento::Escrita::GrupoFavoritoExcluir,
            sessao.origem(),
        )?;
    }
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let mut reqs = 0usize;
    let (instalacao, unidade, tela, legenda, itens) = abrir_lista(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        unidade_pedida,
        &colheita,
        true,
        &mut |u, c| {
            reqs += 1;
            transporte::get_https(u, c)
        },
    )?;
    let (alvo, tela_alvo) = localizar_na_lista(
        &instalacao,
        sessao.cookie(),
        &unidade,
        tela,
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
            "nome": alvo.nome,
            "confirmado": false,
            "alterado": false,
            "requisicoes": reqs,
        });
        if json {
            println!("{out}");
        } else {
            println!(
                "Prévia: excluir grupo de favoritos {} ({:?}) em {}. Nenhuma escrita. Requisições: {}.",
                alvo.id, alvo.nome, unidade, reqs
            );
        }
        return Ok(());
    }
    let href_excluir = acao_excluir_do_html(tela_alvo.html.as_str(), EXCLUIR.como_na_url())
        .context("Script acaoExcluir para grupo de favoritos ausente")?;
    let _url_excluir = validar_url_acao(&instalacao, sessao.origem(), &href_excluir, EXCLUIR)?;
    let cod = codificacao_da_tela(&tela_alvo.mime)
        .context("Codificação da lista de grupos desconhecida")?;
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
    let _resp = executar_post_unico(submissao, sessao.cookie(), enviar_post)?;
    let depois = ler_com_alcance(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        Some(&unidade),
        AlcanceDaLista::Todas,
        &colheita,
        false,
        transporte::get_https,
        enviar_post,
    )?;
    reqs += depois.requisicoes;
    ensure!(
        depois.itens.iter().all(|g| g.id != id),
        "Grupo de favoritos {id} ainda aparece na lista relida após exclusão"
    );
    let out = serde_json::json!({
        "unidade": unidade,
        "operacao": "excluir",
        "id": alvo.id,
        "nome": alvo.nome,
        "confirmado": true,
        "alterado": true,
        "requisicoes": reqs,
    });
    if json {
        println!("{out}");
    } else {
        println!(
            "Grupo de favoritos {} ({:?}) excluído em {}. Requisições: {}.",
            alvo.id, alvo.nome, unidade, reqs
        );
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn localizar_na_lista(
    instalacao: &Instalacao,
    cookie: &CookieDaSessao,
    unidade: &str,
    tela_inicial: TelaPaginavel,
    legenda_inicial: Legenda,
    itens_inicial: Vec<GrupoFavorito>,
    id: &str,
    reqs: &mut usize,
) -> anyhow::Result<(GrupoFavorito, TelaPaginavel)> {
    if let Some(encontrado) = itens_inicial.into_iter().find(|g| g.id == id) {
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
            &PAGINAR,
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
        let (_, itens) = ler_pagina(&html)?;
        let nova_tela = TelaPaginavel {
            url: tela.url.clone(),
            mime,
            html,
        };
        if let Some(encontrado) = itens.into_iter().find(|g| g.id == id) {
            return Ok((encontrado, nova_tela));
        }
        tela = nova_tela;
    }
    anyhow::bail!("Grupo de favoritos {id} não encontrado na unidade {unidade}")
}
