//! Cadastro de grupo com seleção de contato existente e releitura por ID.
use super::consulta::{Contato, campo, ler_detalhes, limpo};
use super::exclusao::{Pagina, abrir, id_lexical, reler_publicada};
use super::{ACAO, Grupo, oculto, web::Contexto};
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso, FalhaNaTentativa,
    OperacaoDeFormulario, Redirecionamento302, RespostaDoEnvio, ResultadoDoEnvio,
    SubmissaoDerivada, TelaServida, consulta_do_controlador, derivar_submissao,
    localizar_formulario, tentar_submissao_via, valor_da_lupa,
};
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::{EnvioContado, EnvioDoControle, EnvioHttps};
use anyhow::{Context, ensure};
use clap::Args;
use serde::Serialize;

#[cfg(test)]
mod acervo;
pub(super) mod contato;

const CADASTRAR: AcaoDoSei = AcaoDoSei::GrupoContatoCadastrar;
const FORM: &str = "frmGrupoContatoCadastro";
const SALVAR: &str = "sbmCadastrarGrupoContato";
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: CADASTRAR,
    formulario: FORM,
    envio: EnvioDoFormulario::BotaoDeEnvio(SALVAR),
    campos_ocultos_exigidos: &[
        "hdnInfraTipoPagina",
        "hdnIdContato",
        "hdnIdGrupoContato",
        "hdnContatos",
    ],
    campos_ocultos_reescritos: &["hdnContatos"],
    campos_usuario: &["txtNome", "txaDescricao", "txtContato"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::GrupoContatoCriadoNaUnidade,
    },
};

#[derive(Debug, Args)]
pub(super) struct Cadastro {
    /// Nome do grupo publicado na unidade
    #[arg(long, value_parser = nome)]
    nome: String,
    /// Descrição do grupo
    #[arg(long, default_value = "", value_parser = descricao)]
    descricao: String,
    /// Nome completo de um contato existente (repita para vários)
    #[arg(long = "contato", required = true, value_name = "CONTATO")]
    contatos: Vec<String>,
    /// Confirma exclusivamente na bancada
    #[arg(long)]
    confirmar: bool,
}

pub(super) fn nome(valor: &str) -> Result<String, &'static str> {
    if !iesei::grupo_contato::nome_valido(valor) {
        return Err("Informe um nome com até 50 unidades UTF-16 e sem caracteres de controle");
    }
    Ok(valor.to_owned())
}

pub(super) fn descricao(valor: &str) -> Result<String, &'static str> {
    if !iesei::grupo_contato::descricao_valida(valor) {
        return Err("Informe uma descrição com até 250 unidades UTF-16");
    }
    Ok(valor.to_owned())
}

fn consulta(url: &str) -> anyhow::Result<ConsultaDoControlador<'_>> {
    let (_, query) = url
        .split_once('?')
        .context("ConsultaDeGrupoDeContatosAusente")?;
    Ok(ConsultaDoControlador::ler(query)?)
}

fn url_novo(instalacao: &Instalacao, url: &str, html: &HtmlServido) -> anyhow::Result<String> {
    let destino = crate::unidade_lupa::destino_do_botao(
        html,
        url,
        &instalacao.url_base(),
        "btnNovo",
        CADASTRAR,
    )?;
    let contexto =
        Contexto::do_controle(instalacao, url).context("CatalogoDeContatosSemContexto")?;
    let q = consulta(&destino)?;
    ensure!(
        contexto.confere_parametros(&q)
            && q.acao_de_origem() == Ok(ACAO.como_na_url())
            && q.unico("acao_retorno") == Ok(ACAO.como_na_url())
            && q.valores("id_grupo_contato").next().is_none(),
        "OfertaDeCadastroDeContatosDivergente"
    );
    Ok(destino)
}

fn derivar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    cadastro: &Cadastro,
    contatos: &[Contato],
) -> anyhow::Result<SubmissaoDerivada> {
    let dom = arvore(tela.html);
    let form = localizar_formulario(&dom, FORM)?;
    for (chave, valor) in [
        ("hdnInfraTipoPagina", "1"),
        ("hdnIdGrupoContato", ""),
        ("hdnIdContato", ""),
        ("hdnContatos", ""),
    ] {
        ensure!(
            oculto(form, chave) == Some(valor),
            "CadastroDeContatosComIdentidadeOuSelecaoPrevia"
        );
    }
    let nome = campo(form, "input", "txtNome")?;
    let descricao = campo(form, "textarea", "txaDescricao")?;
    let busca = campo(form, "input", "txtContato")?;
    let selecionados = campo(form, "select", "selContatos")?;
    ensure!(
        nome.atributo("maxlength") == Some("50")
            && nome.atributo("value") == Some("")
            && descricao.atributo("onkeypress")
                == Some("return infraLimitarTexto(this,event,250);")
            && descricao.texto().trim().is_empty()
            && busca.atributo("type") == Some("text")
            && busca.atributo("value").is_none_or(str::is_empty)
            && selecionados.presente("multiple")
            && !selecionados.presente("disabled")
            && selecionados.elementos("option").next().is_none()
            && form.atributo("onsubmit") == Some("return OnSubmitForm();"),
        "FormularioDeCadastroDeContatosDivergente"
    );
    let pares: Vec<(&str, &str)> = contatos
        .iter()
        .map(|c| (c.id.as_str(), c.nome.as_str()))
        .collect();
    let membros = valor_da_lupa(pares);
    let s = derivar_submissao(
        &OPERACAO,
        instalacao,
        tela,
        Some(unidade),
        &[
            ("txtNome", &cadastro.nome),
            ("txaDescricao", &cadastro.descricao),
            ("txtContato", ""),
            ("hdnContatos", &membros),
        ],
    )?;
    let q = consulta(s.url())?;
    let contexto =
        Contexto::do_controle(instalacao, tela.url).context("CadastroDeContatosSemContexto")?;
    ensure!(
        contexto.confere_parametros(&q)
            && q.acao_de_origem() == Ok(CADASTRAR.como_na_url())
            && q.valores("id_grupo_contato").next().is_none()
            && s.nomes_dos_campos()
                == [
                    "hdnInfraTipoPagina",
                    SALVAR,
                    "txtNome",
                    "txaDescricao",
                    "txtContato",
                    "hdnIdContato",
                    "hdnIdGrupoContato",
                    "hdnContatos"
                ],
        "SubmissaoDeCadastroDeContatosDivergente"
    );
    Ok(s)
}

fn id_do_aceite<'a>(
    instalacao: &Instalacao,
    retorno: &'a Redirecionamento302,
) -> anyhow::Result<&'a str> {
    let (destino, ancora) = retorno
        .localizacao()
        .and_then(|loc| loc.split_once('#'))
        .context("RetornoDoCadastroDeContatosSemAncora")?;
    let query = consulta_do_controlador(destino, retorno.url_do_envio())
        .context("RetornoDoCadastroDeContatosDivergente")?;
    let q = ConsultaDoControlador::ler(query)?;
    let contexto = Contexto::do_controle(instalacao, retorno.url_do_envio())
        .context("CadastroDeContatosSemContexto")?;
    let id = q.unico("id_grupo_contato")?;
    ensure!(
        contexto.confere_parametros(&q)
            && q.acao() == Ok(ACAO.como_na_url())
            && q.acao_de_origem() == Ok(CADASTRAR.como_na_url())
            && id_lexical(id).is_ok()
            && ancora.strip_prefix("ID-") == Some(id),
        "RetornoDoCadastroDeContatosDivergente"
    );
    Ok(id)
}

fn grupo_criado<'a>(
    antes: &[Grupo],
    depois: &'a [Grupo],
    id: &str,
    nome: &str,
) -> anyhow::Result<&'a Grupo> {
    let alvo = depois
        .iter()
        .find(|g| g.id == id && limpo(&g.nome) == limpo(nome))
        .context("NovoGrupoDeContatosAusente")?;
    ensure!(
        depois.len() == antes.len() + 1
            && !antes.iter().any(|g| g.id == id)
            && antes
                .iter()
                .all(|g| depois.iter().any(|d| d.id == g.id && d.nome == g.nome)),
        "CadastroAlterouOutrosGruposDeContatos"
    );
    Ok(alvo)
}

pub(super) fn contatos_iguais(esperados: &[Contato], observados: &[Contato]) -> bool {
    if esperados.len() != observados.len() {
        return false;
    }
    let mut ids = std::collections::HashSet::with_capacity(observados.len());
    for obs in observados {
        if !ids.insert(obs.id.as_str()) {
            return false;
        }
    }
    esperados.iter().all(|esp| {
        observados
            .iter()
            .any(|obs| obs.id == esp.id && contato::nome_corresponde(&obs.nome, &esp.nome))
    })
}

pub(super) fn resolver_contatos<V: EnvioDoControle>(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    pedidos: &[String],
    cookie: &str,
    envio: &mut EnvioContado<V>,
) -> anyhow::Result<Vec<Contato>> {
    ensure!(!pedidos.is_empty(), "Informe o nome completo do contato");
    let mut ids = std::collections::HashSet::with_capacity(pedidos.len());
    let mut resolvidos = Vec::with_capacity(pedidos.len());
    for pedido in pedidos {
        ensure!(
            !pedido.trim().is_empty(),
            "Informe o nome completo do contato"
        );
        let item = contato::consultar(instalacao, tela, pedido, cookie, envio)?;
        ensure!(
            ids.insert(item.id.clone()),
            "Contato repetido na seleção do grupo: {:?} (ID {})",
            item.nome,
            item.id
        );
        resolvidos.push(item);
    }
    Ok(resolvidos)
}

fn conferir_detalhes(
    html: &HtmlServido,
    unidade: &str,
    grupo: &Grupo,
    cadastro: &Cadastro,
    contatos: &[Contato],
) -> anyhow::Result<()> {
    let detalhe = ler_detalhes(html, unidade, grupo)?;
    ensure!(
        detalhe.descricao == limpo(&cadastro.descricao)
            && contatos_iguais(contatos, &detalhe.contatos),
        "DetalhesDoGrupoDeContatosCriadoDivergentes"
    );
    Ok(())
}

fn novo_id<'a>(antes: &[Grupo], depois: &'a [Grupo]) -> anyhow::Result<Option<&'a str>> {
    let mut novos = depois
        .iter()
        .filter(|novo| !antes.iter().any(|anterior| anterior.id == novo.id));
    match novos.next() {
        Some(novo) if novos.next().is_none() => Ok(Some(&novo.id)),
        None if antes.len() == depois.len()
            && antes
                .iter()
                .all(|g| depois.iter().any(|d| d.id == g.id && d.nome == g.nome)) =>
        {
            Ok(None)
        }
        _ => anyhow::bail!("CatalogoRelidoSemCandidatoUnico"),
    }
}

fn conferir_leitura<'a>(
    antes: &Pagina,
    relida: &'a Pagina,
    id_aceito: Option<&str>,
    cadastro: &Cadastro,
    contatos: &[Contato],
    ler: impl FnOnce(&str) -> anyhow::Result<HtmlServido>,
) -> anyhow::Result<Option<&'a Grupo>> {
    let esperado = Contexto::do_controle(&antes.instalacao, &antes.url);
    ensure!(
        esperado.is_some() && esperado == Contexto::do_controle(&relida.instalacao, &relida.url),
        "CatalogoDeContatosRelidoEmOutroContexto"
    );
    let id = if let Some(id) = id_aceito {
        id
    } else if let Some(id) = novo_id(&antes.grupos, &relida.grupos)? {
        id
    } else {
        return Ok(None);
    };
    let criado = grupo_criado(&antes.grupos, &relida.grupos, id, &cadastro.nome)?;
    ensure!(
        esperado == Contexto::do_controle(&relida.instalacao, &criado.consulta),
        "ConsultaDoNovoGrupoEmOutroContexto"
    );
    let detalhe = ler(&criado.consulta)?;
    conferir_detalhes(&detalhe, &antes.unidade, criado, cadastro, contatos)?;
    Ok(Some(criado))
}

#[derive(Serialize)]
struct Resultado<'a> {
    unidade: String,
    id_grupo: Option<String>,
    nome: &'a str,
    descricao: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    contato: Option<Contato>,
    contatos: Vec<Contato>,
    confirmado: bool,
    requisicoes: usize,
}

fn criar<'a, V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade: Option<&str>,
    cadastro: &'a Cadastro,
    indice: &IndiceLocal,
    colheita: &Colheita<'_>,
    envio: &mut EnvioContado<V>,
) -> anyhow::Result<Resultado<'a>> {
    if cadastro.confirmar {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::GrupoContatoCriar,
            sessao.origem(),
        )?;
    }
    ensure!(
        !cadastro.contatos.is_empty() && cadastro.contatos.iter().all(|c| !c.trim().is_empty()),
        "Informe o nome completo do contato"
    );
    let antes: Pagina = abrir(sessao, unidade, colheita, envio)?;
    let url = url_novo(&antes.instalacao, &antes.url, &antes.html)?;
    let cookie = sessao.cookie().valor()?;
    let resposta = envio.get(&url, cookie)?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&resposta.mime)
        .context("CharsetDoCadastroDeContatosNaoConfirmado")?;
    let html = crate::transporte::decodificar_resposta(resposta)?;
    let tela = TelaServida {
        url: &url,
        html: &html,
        codificacao,
    };
    let contatos = resolver_contatos(&antes.instalacao, &tela, &cadastro.contatos, cookie, envio)?;
    let s = derivar(
        &antes.instalacao,
        &tela,
        &antes.unidade,
        cadastro,
        &contatos,
    )?;
    let id_grupo = if cadastro.confirmar {
        let aviso =
            "Cadastro do grupo de contatos não confirmado. Consulte o catálogo antes de repetir";
        let resposta = match tentar_submissao_via(s, sessao.cookie(), |s, c| envio.post(s, c)) {
            Ok(resposta) => Ok(resposta),
            Err(FalhaNaTentativa::AntesDoTransporte(erro)) => return Err(erro).context(aviso),
            Err(FalhaNaTentativa::RecusaExplicitaDoSei(mensagem)) => Err(
                crate::formulario_web::ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(mensagem)
                    .into(),
            ),
            Err(FalhaNaTentativa::AposChamarTransporte(erro)) => Err(erro.into()),
        };
        let aceite = resposta.and_then(|resposta| {
            let RespostaDoEnvio::Redirecionamento(retorno) = resposta else {
                anyhow::bail!("O cadastro não retornou o redirecionamento esperado");
            };
            Ok(id_do_aceite(&antes.instalacao, &retorno)?.to_owned())
        });
        let id_aceito = aceite.as_ref().ok().map(String::as_str);
        let releitura = reler_publicada(sessao, &antes, colheita, envio).and_then(|relida| {
            let criado =
                conferir_leitura(&antes, &relida, id_aceito, cadastro, &contatos, |url| {
                    crate::transporte::decodificar_resposta(envio.get(url, cookie)?)
                        .context("DetalheDoCandidatoNaoLido")
                })?;
            if let (Some(_), Some(grupo)) = (id_aceito, criado) {
                super::ofertas::guardar(
                    indice,
                    sessao,
                    &relida.unidade,
                    std::slice::from_ref(grupo),
                );
            }
            Ok(criado.map(|grupo| grupo.id.clone()))
        });
        if let Err(causa) = aceite {
            let observacao =
                crate::catalogo_releitura::descrever(&releitura, |candidato| match candidato {
                    Some(id) => format!("candidato {id}"),
                    None => "catálogo sem novo grupo".to_owned(),
                });
            return Err(causa.context(format!("{aviso}. Releitura: {observacao}")));
        }
        releitura.context(aviso)?
    } else {
        None
    };
    let contato = (contatos.len() == 1).then(|| contatos[0].clone());
    Ok(Resultado {
        unidade: antes.unidade,
        id_grupo,
        nome: &cadastro.nome,
        descricao: &cadastro.descricao,
        contato,
        contatos,
        confirmado: cadastro.confirmar,
        requisicoes: envio.pedidos.total(),
    })
}

pub(super) fn executar(cli: &crate::Cli, cadastro: &Cadastro) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let resultado = criar(
        &sessao,
        cli.unidade.as_deref(),
        cadastro,
        &indice,
        &colheita,
        &mut EnvioContado::novo(EnvioHttps),
    )?;
    if cli.json {
        println!("{}", serde_json::to_string(&resultado)?);
    } else {
        println!("{}", recibo_humano(&resultado));
    }
    Ok(())
}

pub(super) fn formatar_contatos(contatos: &[Contato]) -> String {
    contatos
        .iter()
        .map(|c| format!("{:?} (ID {})", c.nome, c.id))
        .collect::<Vec<_>>()
        .join(", ")
}

fn recibo_humano(resultado: &Resultado<'_>) -> String {
    let lista = formatar_contatos(&resultado.contatos);
    if let Some(id) = &resultado.id_grupo {
        let rotulo = if resultado.contatos.len() == 1 {
            "Contato confirmado por releitura"
        } else {
            "Contatos confirmados por releitura"
        };
        format!(
            "Grupo de contatos {id} criado na unidade {:?}: {:?}.\n{rotulo}: {lista}.",
            resultado.unidade, resultado.nome
        )
    } else {
        let rotulo = if resultado.contatos.len() == 1 {
            "Contato selecionado"
        } else {
            "Contatos selecionados"
        };
        format!(
            "Prévia de cadastro do grupo {:?} na unidade {:?}.\nDescrição: {:?}\n{rotulo}: {lista}.\nNenhum grupo criado. Use --confirmar para gravar no SEI.",
            resultado.nome, resultado.unidade, resultado.descricao
        )
    }
}

#[cfg(test)]
mod recibo_tests {
    use super::*;

    #[test]
    fn catalogo_inalterado_e_distinto_de_mudanca_sem_candidato_unico() {
        let grupo = |id: &str, nome: &str| Grupo {
            id: id.into(),
            nome: nome.into(),
            consulta: String::new(),
        };
        let antes = [grupo("007", "original")];
        let dois_novos = [
            grupo("007", "original"),
            grupo("8", "novo"),
            grupo("9", "novo"),
        ];
        assert_eq!(novo_id(&antes, &antes).unwrap(), None);
        assert!(novo_id(&antes, &[grupo("007", "renomeado")]).is_err());
        assert!(novo_id(&antes, &dois_novos).is_err());
    }

    #[test]
    fn previa_identifica_contato_resolvido_sem_anunciar_criacao() {
        let contato = Contato {
            id: "020".into(),
            nome: "Entidade distinta".into(),
        };
        let mut resultado = Resultado {
            unidade: "UNIDADE".into(),
            id_grupo: None,
            nome: "Grupo",
            descricao: "Descrição\nsegunda linha",
            contato: Some(contato.clone()),
            contatos: vec![contato],
            confirmado: false,
            requisicoes: 4,
        };
        let previa = recibo_humano(&resultado);
        assert_eq!(
            previa,
            "Prévia de cadastro do grupo \"Grupo\" na unidade \"UNIDADE\".\nDescrição: \"Descrição\\nsegunda linha\"\nContato selecionado: \"Entidade distinta\" (ID 020).\nNenhum grupo criado. Use --confirmar para gravar no SEI."
        );

        resultado.id_grupo = Some("007".into());
        resultado.confirmado = true;
        resultado.requisicoes = 8;
        assert_eq!(
            recibo_humano(&resultado),
            "Grupo de contatos 007 criado na unidade \"UNIDADE\": \"Grupo\".\nContato confirmado por releitura: \"Entidade distinta\" (ID 020)."
        );
    }
}
