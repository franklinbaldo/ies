//! Cadastro de grupo de e-mail com prévia e releitura pelo catálogo.
use super::*;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::catalogo_criacao::{Linha, candidato, observacao};
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, FalhaNaTentativa,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    derivar_submissao, tentar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use std::time::{SystemTime, UNIX_EPOCH};

const FORM: &str = "frmGrupoCadastro";
const ALTERAR: AcaoDoSei = AcaoDoSei::GrupoEmailAlterar;
const ACAO: AcaoDoSei = AcaoDoSei::GrupoEmailCadastrar;
const CHAVE_UNIDADE: &str = "infra_unidade_atual";
const MEMBROS: &str = "hdnEnderecosEletronicos";
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ACAO,
    formulario: FORM,
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmCadastrarGrupoEmail"),
    campos_ocultos_exigidos: &[
        "hdnInfraTipoPagina",
        "hdnIdGrupoEmail",
        "hdnIdEmail",
        MEMBROS,
    ],
    campos_ocultos_reescritos: &[MEMBROS],
    campos_usuario: &["txtNome", "txaDescricao", "txtEmail", "txtDescricaoEmail"],
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    efeito: EfeitoAvaliado::AlteraCadastroDeGruposEmailDaUnidade,
};

const ALTERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ALTERAR,
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmAlterarGrupoEmail"),
    ..OPERACAO
};

#[derive(Debug, clap::Args)]
pub(super) struct AlterarArgs {
    #[arg(value_parser = id_da_cli)]
    id: String,
    #[command(flatten)]
    dados: CriarArgs,
}

#[derive(Debug, clap::Args)]
pub(super) struct CriarArgs {
    #[arg(long)]
    nome: String,
    #[arg(long, default_value = "")]
    descricao: String,
    /// Endereço acompanhado de sua descrição. Repita para cada membro
    #[arg(long, value_name = "EMAIL=DESCRICAO", value_parser = membro_da_cli)]
    membro: Vec<Membro>,
    /// Efetiva o cadastro em treinamento após conferir o formulário
    #[arg(long)]
    confirmar: bool,
}

#[derive(Clone, Debug)]
struct Membro {
    email: String,
    descricao: String,
}

struct Pedido<'a> {
    alvo: Option<&'a str>,
    nome: &'a str,
    descricao: &'a str,
    membros: &'a [Membro],
    confirmar: bool,
}

#[derive(Serialize)]
struct Resultado<'a> {
    unidade: String,
    nome: &'a str,
    descricao: &'a str,
    quantidade_membros: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    alvo: Option<&'a str>,
}

pub(super) fn id_da_cli(id: &str) -> Result<String, &'static str> {
    if !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()) {
        Ok(id.to_owned())
    } else {
        Err("Informe o ID decimal publicado do grupo de e-mail")
    }
}

fn membro_da_cli(arg: &str) -> Result<Membro, &'static str> {
    let erro = "Use EMAIL=DESCRICAO com um endereço simples e descrição de uma linha";
    let (email, descricao) = arg.split_once('=').ok_or(erro)?;
    let (local, dominio) = email.split_once('@').ok_or(erro)?;
    if local.is_empty()
        || dominio.is_empty()
        || dominio.contains('@')
        || email.chars().any(char::is_whitespace)
        || descricao.trim().is_empty()
        || arg
            .chars()
            .any(|c| c.is_control() || matches!(c, '±' | '¥'))
    {
        return Err(erro);
    }
    Ok(Membro {
        email: email.to_owned(),
        descricao: descricao.trim().to_owned(),
    })
}

pub(super) fn conferir_unidade_url(url: &str, unidade_id: &str) -> anyhow::Result<()> {
    let (_, query) = url
        .split_once('?')
        .context("URL sem parâmetros de unidade")?;
    ensure!(
        ConsultaDoControlador::ler(query)?.unico(CHAVE_UNIDADE)? == unidade_id,
        "Unidade da operação divergente"
    );
    Ok(())
}

fn url_da_alteracao(
    instalacao: &Instalacao,
    grupo: &Grupo,
    unidade_id: &str,
) -> anyhow::Result<String> {
    let [href] = grupo.links_de_alteracao.as_slice() else {
        anyhow::bail!("O grupo precisa oferecer um único link de alteração");
    };
    let url =
        conferir_endereco_relativo_por(instalacao, href, ALTERAR, consulta::CHAVE, &grupo.id)?;
    conferir_unidade_url(&url, unidade_id)?;
    let (_, query) = href
        .split_once('?')
        .context("Link de alteração sem parâmetros")?;
    let query = ConsultaDoControlador::ler(query)?;
    ensure!(
        query.unico("acao_origem")? == AcaoDoSei::GrupoEmailListar.como_na_url()
            && query.unico("acao_retorno")? == AcaoDoSei::GrupoEmailListar.como_na_url(),
        "A alteração não foi publicada pelo catálogo de grupos de e-mail"
    );
    Ok(url)
}

fn amostra_tabela(dom: &crate::tela_html::Documento) -> bool {
    let marcas = [
        "new infraTabelaDinamica('tblEnderecosEletronicos','hdnEnderecosEletronicos', true, true)",
        "'NOVO' + (new Date()).getTime()",
        "objTabelaEnderecosEletronicos.adicionar([id, email, descricaoEmail]);",
    ];
    dom.elementos("script")
        .filter(|no| !no.presente("src"))
        .any(|no| {
            let codigo = no.texto();
            let mut vistas = [false; 3];
            crate::tela_html::javascript::visitar_codigo(&codigo, |indice, atual, _, _| {
                if matches!(atual, 'n' | '\'' | 'o') {
                    for (marca, vista) in marcas.iter().zip(&mut vistas) {
                        *vista |= codigo[indice..].starts_with(marca);
                    }
                }
                Some(())
            })
            .is_some()
                && vistas.into_iter().all(|v| v)
        })
}

fn membros_serializados(membros: &[Membro]) -> anyhow::Result<String> {
    let tempo = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
    Ok(membros
        .iter()
        .enumerate()
        .map(|(i, m)| format!("NOVO{}±{}±{}", tempo + i as u128, m.email, m.descricao))
        .collect::<Vec<_>>()
        .join("¥"))
}

fn preparar(
    instalacao: &Instalacao,
    unidade: &str,
    unidade_id: &str,
    tela: &TelaServida<'_>,
    pedido: &Pedido<'_>,
    anterior: Option<&Grupo>,
) -> anyhow::Result<SubmissaoDerivada> {
    let operacao = if anterior.is_some() {
        &ALTERACAO
    } else {
        &OPERACAO
    };
    let dom = arvore(tela.html);
    let form = crate::formulario_web::localizar_formulario(&dom, FORM)?;
    ensure!(
        form.atributo("onsubmit") == Some("return OnSubmitForm();"),
        "Envio do cadastro fora da forma observada"
    );
    conferir_endereco_relativo_por(
        instalacao,
        form.atributo("action")
            .context("Ação de cadastro ausente")?,
        operacao.acao,
        CHAVE_UNIDADE,
        unidade_id,
    )?;
    let id_email = consulta::campo(form, "input", "hdnIdEmail", Some("hidden"))?;
    ensure!(
        id_email.atributo("value") == Some(""),
        "O formulário já contém um endereço em edição"
    );
    if let Some(anterior) = anterior {
        let campos = consulta::ler_campos(form, anterior)?;
        ensure!(
            campos.descricao == anterior.descricao,
            "Descrição anterior divergente da lista"
        );
    } else {
        for nome in ["hdnIdGrupoEmail", MEMBROS] {
            let oculto = consulta::campo(form, "input", nome, Some("hidden"))?;
            ensure!(
                oculto.atributo("value") == Some(""),
                "O formulário não confirma um grupo novo e vazio"
            );
        }
    }
    for (nome, campos) in [
        ("txtNome", vec![pedido.nome]),
        (
            "txtEmail",
            pedido.membros.iter().map(|m| m.email.as_str()).collect(),
        ),
        (
            "txtDescricaoEmail",
            pedido
                .membros
                .iter()
                .map(|m| m.descricao.as_str())
                .collect(),
        ),
    ] {
        let limite = consulta::campo(form, "input", nome, Some("text"))?
            .atributo("maxlength")
            .and_then(|v| v.parse::<usize>().ok())
            .context("Limite do campo não publicado")?;
        ensure!(
            campos
                .into_iter()
                .all(|texto| texto.encode_utf16().count() <= limite),
            "Campo {nome} acima do limite publicado"
        );
    }
    let descricao = consulta::campo(form, "textarea", "txaDescricao", None)?;
    ensure!(
        descricao.atributo("onkeypress") == Some("return infraLimitarTexto(this,event,300);")
            && pedido.descricao.encode_utf16().count() <= 300,
        "Descrição do grupo acima do limite publicado ou sem limite conhecido"
    );
    ensure!(
        pedido.membros.is_empty() || amostra_tabela(&dom),
        "Formulário sem a tabela de membros observada"
    );
    let membros = membros_serializados(pedido.membros)?;
    let descricao = pedido.descricao.replace('\n', "\r\n");
    Ok(derivar_submissao(
        operacao,
        instalacao,
        tela,
        Some(unidade),
        &[
            ("txtNome", pedido.nome),
            ("txaDescricao", &descricao),
            ("txtEmail", ""),
            ("txtDescricaoEmail", ""),
            (MEMBROS, &membros),
        ],
    )?)
}

fn id_do_retorno(
    instalacao: &Instalacao,
    unidade_id: &str,
    local: &str,
    acao: AcaoDoSei,
) -> anyhow::Result<String> {
    let (url, ancora) = local
        .split_once("#ID-")
        .context("Redirecionamento sem ID")?;
    conferir_endereco_relativo_por(
        instalacao,
        url,
        AcaoDoSei::GrupoEmailListar,
        CHAVE_UNIDADE,
        unidade_id,
    )?;
    let (_, query) = url
        .split_once('?')
        .context("Redirecionamento sem parâmetros")?;
    ensure!(
        ConsultaDoControlador::ler(query)?.unico("acao_origem")? == acao.como_na_url()
            && !ancora.is_empty()
            && ancora.bytes().all(|b| b.is_ascii_digit()),
        "Redirecionamento de cadastro inesperado"
    );
    Ok(ancora.to_owned())
}

pub(super) fn conferir_lista_completa(lista: &Lista) -> anyhow::Result<()> {
    ensure!(
        !lista.paginada && lista.itens.len() == lista.total_declarado,
        "A operação exige uma lista completa de grupos de e-mail"
    );
    Ok(())
}

fn conferir_leitura(
    detalhes: &consulta::Detalhes,
    item: &Grupo,
    pedido: &Pedido<'_>,
) -> anyhow::Result<()> {
    let nome = limpo(pedido.nome);
    let descricao = limpo(pedido.descricao);
    ensure!(
        detalhes.nome == nome
            && item.nome == nome
            && detalhes.descricao == descricao
            && item.descricao == descricao,
        "Nome ou descrição relidos divergem do cadastro"
    );
    ensure!(
        detalhes.emails.len() == pedido.membros.len()
            && detalhes
                .emails
                .iter()
                .zip(pedido.membros)
                .all(|(r, p)| r.email == p.email && r.descricao == limpo(&p.descricao)),
        "Endereços ou descrições de membros relidos divergem do cadastro"
    );
    Ok(())
}

fn cadastrar_via<'a, V: EnvioDoControle>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade: Option<&str>,
    pedido: &Pedido<'a>,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> anyhow::Result<Resultado<'a>> {
    let instalacao = Instalacao::interpretar(origem).context("Origem do SEI não reconhecida")?;
    let catalogo = catalogo_via(url_controle, origem, cookie, unidade, colheita, |u, c| {
        envio.get(u, c)
    })?;
    conferir_lista_completa(&catalogo.lista)?;
    let (_, consulta) = url_controle
        .split_once('?')
        .context("Controle sem parâmetros")?;
    let unidade_id = ConsultaDoControlador::ler(consulta)?.unico(CHAVE_UNIDADE)?;
    ensure!(
        !unidade_id.is_empty() && unidade_id.bytes().all(|b| b.is_ascii_digit()),
        "Identidade da unidade inválida"
    );
    conferir_unidade_url(&catalogo.url, unidade_id)?;
    let anterior = pedido
        .alvo
        .map(|id| {
            catalogo
                .lista
                .itens
                .iter()
                .find(|g| g.id == id)
                .context("ID ausente da lista de grupos de e-mail")
        })
        .transpose()?;
    let (url, acao) = if let Some(grupo) = anterior {
        (url_da_alteracao(&instalacao, grupo, unidade_id)?, ALTERAR)
    } else {
        let url = crate::unidade_lupa::destino_do_botao(
            &catalogo.html,
            &catalogo.url,
            origem,
            "btnNovo",
            ACAO,
        )?;
        conferir_unidade_url(&url, unidade_id)?;
        (url, ACAO)
    };
    let cookie_valor = cookie.valor()?;
    let resposta = envio.get(&url, cookie_valor)?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&resposta.mime)
        .context("Charset do cadastro não reconhecido")?;
    let html = transporte::decodificar_resposta(resposta)?;
    let submissao = preparar(
        &instalacao,
        &catalogo.lista.unidade,
        unidade_id,
        &TelaServida {
            url: &url,
            html: &html,
            codificacao,
        },
        pedido,
        anterior,
    )?;
    let mut resultado = Resultado {
        unidade: catalogo.lista.unidade.clone(),
        nome: pedido.nome,
        descricao: pedido.descricao,
        quantidade_membros: pedido.membros.len(),
        id: None,
        alvo: pedido.alvo,
    };
    if pedido.confirmar {
        let aviso = "Cadastro sem confirmação por releitura. Confira o catálogo antes de repetir";
        let resposta = match tentar_submissao_via(submissao, cookie, |s, c| envio.post(s, c)) {
            Ok(resposta) => Ok(resposta),
            Err(FalhaNaTentativa::AntesDoTransporte(erro)) => return Err(erro).context(aviso),
            Err(FalhaNaTentativa::RecusaExplicitaDoSei(msg)) => Err(
                crate::formulario_web::ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(msg)
                    .into(),
            ),
            Err(FalhaNaTentativa::AposChamarTransporte(erro)) => Err(erro.into()),
        };
        let aceite = resposta.and_then(|resposta| {
            let RespostaDoEnvio::Redirecionamento(resposta) = resposta else {
                anyhow::bail!("Cadastro sem redirecionamento");
            };
            let id = id_do_retorno(
                &instalacao,
                unidade_id,
                resposta.localizacao().context("Cadastro sem Location")?,
                acao,
            )?;
            if let Some(id_alvo) = pedido.alvo {
                ensure!(id == id_alvo, "ID da alteração diverge do alvo");
            } else {
                ensure!(
                    catalogo.lista.itens.iter().all(|g| g.id != id),
                    "ID do cadastro já existia"
                );
            }
            Ok(id)
        });
        let mut conferir = |id: Option<&str>,
                            colheita: &Colheita<'_>|
         -> anyhow::Result<Option<String>> {
            let html = transporte::decodificar_resposta(envio.get(&catalogo.url, cookie_valor)?)?;
            let depois = lista_na_unidade(&html, catalogo.lista.unidade.clone())?;
            conferir_lista_completa(&depois)?;
            let id = if let Some(id) = id {
                id
            } else {
                let Some(id) = candidato(
                    catalogo
                        .lista
                        .itens
                        .iter()
                        .map(|g| Linha::nova(&g.id, &g.nome, &g.descricao)),
                    depois
                        .itens
                        .iter()
                        .map(|g| Linha::nova(&g.id, &g.nome, &g.descricao)),
                    &limpo(pedido.nome),
                    &limpo(pedido.descricao),
                )?
                else {
                    return Ok(None);
                };
                id
            };
            let item = depois
                .itens
                .iter()
                .find(|g| g.id == id)
                .context("ID ausente da lista relida")?;
            let detalhes =
                consulta::consultar_linha(&instalacao, &depois.unidade, item, cookie, |u, c| {
                    conferir_unidade_url(u, unidade_id)
                        .map_err(|_| FalhaTransporte::OrigemNaoAutorizada)?;
                    envio.get(u, c)
                })?;
            conferir_leitura(&detalhes, item, pedido)?;
            consulta::colher_oferta(&instalacao, item, colheita);
            Ok(Some(id.to_owned()))
        };
        resultado.id = match aceite {
            Ok(id) => conferir(Some(&id), colheita).context(aviso)?,
            Err(causa) => {
                let releitura = conferir(pedido.alvo, &Colheita::nenhuma());
                let lido = observacao(releitura, pedido.alvo);
                return Err(causa.context(format!("{aviso}. Releitura: {lido}")));
            }
        };
    }
    Ok(resultado)
}

pub(super) fn executar(cli: &crate::Cli, args: &CriarArgs) -> anyhow::Result<()> {
    executar_operacao(cli, args, None)
}

pub(super) fn alterar(cli: &crate::Cli, args: &AlterarArgs) -> anyhow::Result<()> {
    executar_operacao(cli, &args.dados, Some(&args.id))
}

fn executar_operacao(cli: &crate::Cli, args: &CriarArgs, alvo: Option<&str>) -> anyhow::Result<()> {
    let nome = args.nome.trim();
    ensure!(
        !nome.is_empty()
            && !args.nome.chars().any(char::is_control)
            && !args
                .descricao
                .chars()
                .any(|c| c.is_control() && !matches!(c, '\r' | '\n')),
        "Informe um nome e uma descrição válidos"
    );
    let descricao = args
        .descricao
        .trim()
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao = sessao(&arquivos)?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    if args.confirmar {
        let escrita = if alvo.is_some() {
            crate::origem_de_treinamento::Escrita::GrupoEmailAlterar
        } else {
            crate::origem_de_treinamento::Escrita::GrupoEmailCriar
        };
        crate::origem_de_treinamento::exigir(escrita, sessao.origem())?;
    }
    let pedido = Pedido {
        alvo,
        nome,
        descricao: &descricao,
        membros: &args.membro,
        confirmar: args.confirmar,
    };
    let resultado = cadastrar_via(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        cli.unidade.as_deref(),
        &pedido,
        &colheita,
        &mut EnvioHttps,
    )?;
    if cli.json {
        println!("{}", serde_json::to_string(&resultado)?);
    } else if let Some(id) = resultado.id {
        let verbo = if alvo.is_some() { "alterado" } else { "criado" };
        println!(
            "Grupo de e-mail {id} {verbo} na unidade {}.",
            resultado.unidade
        );
    } else if let Some(id) = alvo {
        println!(
            "Prévia de alteração do grupo {id} na unidade {}, com {} membro(s).",
            resultado.unidade, resultado.quantidade_membros
        );
    } else {
        println!(
            "Prévia de grupo de e-mail {} na unidade {}, com {} membro(s).",
            resultado.nome, resultado.unidade, resultado.quantidade_membros
        );
    }
    Ok(())
}

#[cfg(test)]
#[path = "criacao_acervo.rs"]
mod acervo;
