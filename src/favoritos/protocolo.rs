//! Inclusão de processo ou documento nos Favoritos (`protocolo_modelo_gerenciar` -> `protocolo_modelo_cadastrar`).
use super::{
    OpcaoGrupo, campo_oculto_unico, ler_opcoes_grupo, ler_textarea, resolver_grupo_select,
    validar_descricao,
};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{
    ancoras_da_barra, barra_do_no, endereco::conferir_endereco_relativo_por,
};
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::menciona_acao;
use crate::documento::NumeroDocumento;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, FalhaNaTentativa,
    OperacaoDeFormulario, ResultadoDoEnvio, TelaServida, derivar_submissao, tentar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::paginacao_infra::AlcanceDaLista;
use crate::processo::NumeroProcesso;
use crate::processo_concluir::escrita::{Contador, obter_tela};
use crate::processo_concluir_cli::com_sessao;
use crate::processo_obter::{
    EnvioDoProcesso as _, LeituraDasPastas, PedidoDeAndamentos, PedidoDoDocumento,
    PedidoDoProcesso, abrir_documento_na_arvore, abrir_para_escrever,
};
use crate::tela_html::arvore;
use crate::transporte;
use crate::transporte::envio_post::enviar_post;
use crate::transporte::sessao::{CookieDaSessao, ReferenciasDaSessao};
use crate::unidade_favoritos;
use crate::visao_do_controle::EnvioHttps;
use anyhow::{Context, ensure};

const GERENCIAR: AcaoDoSei = AcaoDoSei::ProtocoloModeloGerenciar;
const CADASTRAR: AcaoDoSei = AcaoDoSei::ProtocoloModeloCadastrar;
const FORMULARIO: &str = "frmProtocoloModeloCadastro";

const CADASTRAR_OP: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: CADASTRAR,
    formulario: FORMULARIO,
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmCadastrarProtocoloModelo"),
    campos_ocultos_exigidos: &[
        "hdnInfraTipoPagina",
        "hdnIdProtocoloModelo",
        "hdnIdProtocolo",
    ],
    campos_ocultos_reescritos: &[],
    campos_usuario: &["selGrupoProtocoloModelo", "txaDescricao"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraCadastroDeFavoritosDaUnidade,
};

struct DadosFormularioFavorito {
    opcoes_grupo: Vec<OpcaoGrupo>,
    descricao_atual: String,
}

fn link_gerenciar_na_barra(
    instalacao: &Instalacao,
    ancoras: impl Iterator<Item = String>,
    id_protocolo: &str,
) -> anyhow::Result<String> {
    let links: Vec<String> = ancoras
        .filter(|href| menciona_acao(href, GERENCIAR))
        .collect();
    match links.as_slice() {
        [href] => conferir_endereco_relativo_por(
            instalacao,
            href,
            GERENCIAR,
            "id_protocolo",
            id_protocolo,
        )
        .map_err(|_| anyhow::anyhow!("Link protocolo_modelo_gerenciar inválido na barra")),
        [] => anyhow::bail!("Ação Adicionar aos Favoritos não oferecida para o protocolo"),
        [_, ..] => anyhow::bail!("Link protocolo_modelo_gerenciar repetido na barra"),
    }
}

fn ler_formulario_novo(
    html: &crate::tela_html::HtmlServido,
    id_protocolo: &str,
) -> anyhow::Result<DadosFormularioFavorito> {
    let dom = arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, FORMULARIO)?;
    ensure!(
        campo_oculto_unico(form, "hdnIdProtocolo")? == id_protocolo,
        "Formulário de favorito aponta para outro protocolo"
    );
    ensure!(
        campo_oculto_unico(form, "hdnIdProtocoloModelo")?.is_empty(),
        "Cadastro novo de favorito com ID preenchido"
    );
    let opcoes_grupo = ler_opcoes_grupo(form)?;
    let descricao_atual = ler_textarea(form, "txaDescricao")?;
    Ok(DadosFormularioFavorito {
        opcoes_grupo,
        descricao_atual,
    })
}

fn releitura_lista(
    sessao_ref: &ReferenciasDaSessao,
    unidade: Option<&str>,
    colheita: &Colheita<'_>,
) -> anyhow::Result<unidade_favoritos::Lista> {
    unidade_favoritos::ler_via_com_alcance(
        sessao_ref.url_do_controle(),
        sessao_ref.origem(),
        sessao_ref.cookie(),
        unidade,
        AlcanceDaLista::Todas,
        colheita,
        transporte::get_https,
        enviar_post,
    )
}

struct CadastroRealizado {
    unidade: Option<String>,
    descricao: String,
    grupo: String,
    id_grupo: Option<String>,
    id_favorito: Option<String>,
    requisicoes: usize,
}

#[allow(clippy::too_many_arguments)]
fn executar_cadastro(
    instalacao: &Instalacao,
    sessao_ref: &ReferenciasDaSessao,
    colheita: &Colheita<'_>,
    cookie_lido: crate::transporte::sessao::CookieLido,
    unidade_opt: Option<&str>,
    id_protocolo: &str,
    protocolo_rotulo: &str,
    url_gerenciar: &str,
    descricao: Option<&str>,
    grupo: Option<&str>,
    confirmar: bool,
    rede: &mut Contador<'_, EnvioHttps>,
) -> anyhow::Result<CadastroRealizado> {
    let cookie_str = cookie_lido.to_string();
    let inicial = rede.get_sem_seguir(url_gerenciar, &cookie_str)?;
    let (url_form, html_form, mime_form) = if inicial.resposta.status_code == 302 {
        let localizacao = inicial
            .localizacao
            .as_deref()
            .context("Redirecionamento sem Location ao gerenciar favorito")?;
        let url_cadastrar = conferir_endereco_relativo_por(
            instalacao,
            localizacao,
            CADASTRAR,
            "id_protocolo",
            id_protocolo,
        )
        .map_err(|_| anyhow::anyhow!("Destino inesperado ao gerenciar favorito"))?;
        let (html, mime) = obter_tela(rede, &cookie_str, &url_cadastrar)?;
        (url_cadastrar, html, mime)
    } else {
        ensure!(
            inicial.resposta.status_code == 200,
            "Resposta inesperada ({}) ao gerenciar favorito",
            inicial.resposta.status_code
        );
        let mime = inicial.resposta.mime.clone();
        let html = crate::transporte::decodificar_resposta(inicial.resposta)?;
        (url_gerenciar.to_owned(), html, mime)
    };
    let dados = ler_formulario_novo(&html_form, id_protocolo)?;
    let escolhido = resolver_grupo_select(&dados.opcoes_grupo, grupo)?.clone();
    let desc = match descricao {
        Some(d) => validar_descricao(d).map_err(anyhow::Error::msg)?,
        None => validar_descricao(&dados.descricao_atual).map_err(anyhow::Error::msg)?,
    };
    let cod = codificacao_da_tela(&mime_form)
        .context("Codificação do formulário de favorito desconhecida")?;
    let submissao = derivar_submissao(
        &CADASTRAR_OP,
        instalacao,
        &TelaServida {
            url: &url_form,
            html: &html_form,
            codificacao: cod,
        },
        unidade_opt,
        &[
            ("selGrupoProtocoloModelo", &escolhido.valor),
            ("txaDescricao", &desc),
        ],
    )?;
    let id_grupo_json = (escolhido.valor != "null").then_some(escolhido.valor.clone());
    let grupo_json = if escolhido.valor != "null" {
        escolhido.nome.clone()
    } else {
        String::new()
    };
    if !confirmar {
        return Ok(CadastroRealizado {
            unidade: unidade_opt.map(str::to_owned),
            descricao: desc,
            grupo: grupo_json,
            id_grupo: id_grupo_json,
            id_favorito: None,
            requisicoes: usize::from(rede.feitas()),
        });
    }
    let antes = releitura_lista(sessao_ref, unidade_opt, colheita)?;
    let unidade_confirmada = antes.unidade.clone();
    let cookie_sessao = CookieDaSessao::Lido(cookie_lido);
    match tentar_submissao_via(submissao, &cookie_sessao, enviar_post) {
        Ok(_) => {}
        Err(FalhaNaTentativa::AntesDoTransporte(erro)) => return Err(erro.into()),
        Err(FalhaNaTentativa::RecusaExplicitaDoSei(msg)) => {
            return Err(
                crate::formulario_web::ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(msg)
                    .into(),
            );
        }
        Err(FalhaNaTentativa::AposChamarTransporte(erro)) => return Err(erro.into()),
    }
    let indice_vazio = crate::indice_local::IndiceLocal::desligado();
    let sem_cache = Colheita::das_referencias(&indice_vazio, sessao_ref);
    let depois = releitura_lista(sessao_ref, Some(&unidade_confirmada), &sem_cache)?;
    let total_reqs = usize::from(rede.feitas()) + antes.requisicoes + 1 + depois.requisicoes;
    let novo = depois
        .itens
        .iter()
        .filter(|d| !antes.itens.iter().any(|a| a.id == d.id))
        .find(|d| {
            (d.protocolo == protocolo_rotulo || d.protocolo.contains(protocolo_rotulo))
                && d.descricao == desc
                && d.grupo == grupo_json
        })
        .context("Favorito criado não localizado na releitura independente de favoritos")?;
    Ok(CadastroRealizado {
        unidade: Some(unidade_confirmada),
        descricao: desc,
        grupo: grupo_json,
        id_grupo: id_grupo_json,
        id_favorito: Some(novo.id.clone()),
        requisicoes: total_reqs,
    })
}

pub(crate) fn tentar_favoritar_processo(cli: &crate::Cli) -> Option<anyhow::Result<()>> {
    let crate::Domain::Processo(crate::Processo {
        acao: Some(crate::ProcessoAcao::Favoritar(args)),
        ..
    }) = &cli.command
    else {
        return None;
    };
    let numero: NumeroProcesso = args.numero.clone();
    Some(com_sessao(cli, |sessao, indice| {
        if args.confirmar {
            crate::origem_de_treinamento::exigir(
                crate::origem_de_treinamento::Escrita::ProcessoFavoritar,
                sessao.origem,
            )?;
        }
        let arquivos = crate::configuracao::arquivos_de_acesso()?;
        let sessao_ref =
            ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
        let colheita = Colheita::das_referencias(indice, &sessao_ref);
        let instalacao = Instalacao::interpretar(sessao.origem)
            .ok_or(crate::transporte::FalhaTransporte::OrigemNaoAutorizada)?;
        let mut envio = EnvioHttps;
        let pedido = PedidoDoProcesso {
            nup: &numero,
            unidade: cli.unidade.as_deref(),
            andamentos: PedidoDeAndamentos::Omitidos,
            propriedades: false,
            marcadores: false,
            unidade_exigida: true,
            leitura_das_pastas: LeituraDasPastas::Informativa,
        };
        let (aberto, acoes) = abrir_para_escrever(sessao, &pedido, indice, &mut envio)?;
        let id_proc = aberto.arvore.processo.id.clone();
        let nup_proc = aberto.arvore.processo.nup.clone();
        let unidade_proc = aberto
            .unidade
            .clone()
            .context("Unidade ativa ausente na abertura do processo")?;
        let ancoras = ancoras_da_barra(acoes.html_da_arvore.as_str())?
            .into_iter()
            .filter_map(|a| a.href);
        let url_gerenciar = link_gerenciar_na_barra(&instalacao, ancoras, &id_proc)?;
        let mut rede = Contador::novo(&mut envio);
        let res = executar_cadastro(
            &instalacao,
            &sessao_ref,
            &colheita,
            acoes.cookie,
            Some(&unidade_proc),
            &id_proc,
            &nup_proc,
            &url_gerenciar,
            args.descricao.as_deref(),
            args.grupo.as_deref(),
            args.confirmar,
            &mut rede,
        )?;
        let unidade_final = res.unidade.unwrap_or(unidade_proc);
        let base_reqs = usize::from(aberto.requisicoes) + res.requisicoes;
        if cli.json {
            let mut valor = serde_json::json!({
                "nup": nup_proc,
                "id_procedimento": id_proc,
                "id_protocolo": id_proc,
                "unidade": unidade_final,
                "descricao": res.descricao,
                "grupo": res.grupo,
                "id_grupo": res.id_grupo,
                "id_favorito": res.id_favorito,
                "confirmado": args.confirmar,
                "alterado": args.confirmar,
                "requisicoes": base_reqs,
            });
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else if let Some(id) = res.id_favorito {
            println!(
                "Processo {} adicionado aos favoritos (ID {id}) em {}. Requisições: {base_reqs}.",
                nup_proc, unidade_final
            );
        } else {
            println!(
                "Prévia: favoritar processo {} em {} (grupo: {:?}, descrição: {:?}). Nenhuma escrita. Requisições: {base_reqs}.",
                nup_proc, unidade_final, res.grupo, res.descricao
            );
        }
        Ok(())
    }))
}

pub(crate) fn tentar_favoritar_documento(cli: &crate::Cli) -> Option<anyhow::Result<()>> {
    let crate::Domain::Documento(crate::Documento {
        processo: processo_ctx,
        acao: Some(crate::DocumentoAcao::Favoritar(args)),
        ..
    }) = &cli.command
    else {
        return None;
    };
    let numero: NumeroDocumento = args.numero.clone();
    let processo_opt = processo_ctx.clone();
    Some(com_sessao(cli, |sessao, indice| {
        if args.confirmar {
            crate::origem_de_treinamento::exigir(
                crate::origem_de_treinamento::Escrita::DocumentoFavoritar,
                sessao.origem,
            )?;
        }
        let arquivos = crate::configuracao::arquivos_de_acesso()?;
        let sessao_ref =
            ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
        let colheita = Colheita::das_referencias(indice, &sessao_ref);
        let instalacao = Instalacao::interpretar(sessao.origem)
            .ok_or(crate::transporte::FalhaTransporte::OrigemNaoAutorizada)?;
        let mut envio = EnvioHttps;
        let mut rede = Contador::novo(&mut envio);
        let pedido = PedidoDoDocumento {
            numero: &numero,
            unidade: cli.unidade.as_deref(),
            processo: processo_opt.as_ref(),
            anexo: crate::processo_obter::PedidoDoAnexo::default(),
        };
        let aberto = abrir_documento_na_arvore(sessao, &pedido, indice, &mut rede)?;
        let barra = barra_do_no(aberto.html.as_str(), &aberto.id_documento)?
            .context("Barra do documento ausente")?;
        let dom_barra = arvore(&barra);
        let ancoras: Vec<String> = dom_barra
            .elementos("a")
            .filter_map(|a| a.atributo("href").map(str::to_owned))
            .collect();
        let url_gerenciar =
            link_gerenciar_na_barra(&instalacao, ancoras.into_iter(), &aberto.id_documento)?;
        let doc_num = numero.as_str().to_owned();
        let res = executar_cadastro(
            &instalacao,
            &sessao_ref,
            &colheita,
            aberto.cookie,
            cli.unidade.as_deref(),
            &aberto.id_documento,
            &doc_num,
            &url_gerenciar,
            args.descricao.as_deref(),
            args.grupo.as_deref(),
            args.confirmar,
            &mut rede,
        )?;
        if cli.json {
            let mut valor = serde_json::json!({
                "documento": doc_num,
                "nup": aberto.processo.nup,
                "id_documento": aberto.id_documento,
                "id_procedimento": aberto.processo.id,
                "id_protocolo": aberto.id_documento,
                "unidade": res.unidade,
                "descricao": res.descricao,
                "grupo": res.grupo,
                "id_grupo": res.id_grupo,
                "id_favorito": res.id_favorito,
                "confirmado": args.confirmar,
                "alterado": args.confirmar,
                "requisicoes": res.requisicoes,
            });
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else if let Some(id) = res.id_favorito {
            println!(
                "Documento {} adicionado aos favoritos (ID {id}){}. Requisições: {}.",
                doc_num,
                res.unidade.map_or_else(String::new, |u| format!(" em {u}")),
                res.requisicoes
            );
        } else {
            println!(
                "Prévia: favoritar documento {} (processo {}) (grupo: {:?}, descrição: {:?}). Nenhuma escrita. Requisições: {}.",
                doc_num, aberto.processo.nup, res.grupo, res.descricao, res.requisicoes
            );
        }
        Ok(())
    }))
}
