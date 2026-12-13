use super::catalogo_via;
use super::consulta::{self, Detalhes, Email};
use super::criacao::{conferir_lista_completa, id_da_cli};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::catalogo_criacao::observacao;
use crate::colheita_do_controle::Colheita;
use crate::configuracao;
use crate::consulta_do_controlador::{ConsultaDoControlador, ErroParametroDaUrl, id_decimal};
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, FalhaNaTentativa,
    OperacaoDeFormulario, Redirecionamento302, RespostaDoEnvio, ResultadoDoEnvio,
    SubmissaoDerivada, TelaServida, consulta_do_controlador, derivar_submissao,
    localizar_formulario, tentar_submissao_via,
};
use crate::indice_local::{self, IndiceLocal};
use crate::instalacao::Instalacao;
use crate::origem_de_treinamento::{Escrita, exigir};
use crate::tela_html::{Documento, arvore};
use crate::transporte::FalhaTransporte;
use crate::transporte::envio_post::{TelaDoControle, decodificar_tela_get};
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use anyhow::{Context, bail, ensure};
use serde::Serialize;
use std::collections::HashSet;

const FORM: &str = "frmGrupoCadastro";
const ALTERAR: AcaoDoSei = AcaoDoSei::GrupoEmailAlterar;
const CHAVE_UNIDADE: &str = "infra_unidade_atual";
const MEMBROS: &str = "hdnEnderecosEletronicos";

const ALTERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ALTERAR,
    formulario: FORM,
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmAlterarGrupoEmail"),
    campos_ocultos_exigidos: &["hdnIdGrupoEmail"],
    campos_ocultos_reescritos: &[MEMBROS],
    campos_usuario: &["txtNome", "txaDescricao", "txtEmail", "txtDescricaoEmail"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::AlteraCadastroDeGruposEmailDaUnidade,
};

#[derive(Debug, clap::Args)]
#[command(group(
    clap::ArgGroup::new("alteracao")
        .required(true)
        .multiple(true)
        .args(["nome", "descricao", "membro", "adicionar", "remover"])
))]
pub(super) struct AlterarArgs {
    #[arg(value_parser = id_da_cli)]
    id: String,
    /// Novo nome do grupo
    #[arg(long)]
    nome: Option<String>,
    /// Nova descrição do grupo
    #[arg(long)]
    descricao: Option<String>,
    /// Substitui toda a lista de membros. Repita para cada membro
    #[arg(
        long,
        value_name = "EMAIL=DESCRICAO",
        value_parser = membro_da_cli,
        conflicts_with_all = ["adicionar", "remover"]
    )]
    membro: Vec<Membro>,
    /// Acrescenta membro ao grupo mantendo os demais
    #[arg(long, value_name = "EMAIL=DESCRICAO", value_parser = membro_da_cli)]
    adicionar: Vec<Membro>,
    /// Remove membro pelo e-mail mantendo os demais
    #[arg(long, value_name = "EMAIL", value_parser = email_da_cli)]
    remover: Vec<String>,
    /// Efetiva a alteração em treinamento após conferir o formulário
    #[arg(long)]
    confirmar: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Membro {
    email: String,
    descricao: String,
}

#[derive(Debug, PartialEq, Eq)]
struct DadosResolvidos {
    nome: String,
    descricao: String,
    membros: Vec<Membro>,
}

#[derive(Serialize)]
struct Resultado {
    unidade: String,
    alvo: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    nome: String,
    descricao: String,
    membros: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    observacao: Option<String>,
    requisicoes: usize,
}

fn contem_delimitador_membro(texto: &str) -> bool {
    texto.contains('±') || texto.contains('¥')
}

fn membro_da_cli(arg: &str) -> Result<Membro, &'static str> {
    let Some((email, descricao)) = arg.split_once('=') else {
        return Err("Use EMAIL=DESCRICAO para informar um membro");
    };
    let email = email.trim();
    if email.is_empty() || !email.contains('@') || contem_delimitador_membro(email) {
        return Err("Informe um endereço de e-mail válido antes de '='");
    }
    if contem_delimitador_membro(descricao) {
        return Err("A descrição do membro não pode conter '±' nem '¥'");
    }
    Ok(Membro {
        email: email.to_owned(),
        descricao: descricao.trim().to_owned(),
    })
}

fn email_da_cli(arg: &str) -> Result<String, &'static str> {
    let email = arg.trim();
    if email.is_empty()
        || !email.contains('@')
        || email.contains('=')
        || contem_delimitador_membro(email)
    {
        return Err("Informe um endereço de e-mail válido");
    }
    Ok(email.to_owned())
}

fn verificar_duplicados(emails: impl Iterator<Item = String>, flag: &str) -> anyhow::Result<()> {
    let mut vistos = HashSet::new();
    for email in emails {
        let chave = email.to_ascii_lowercase();
        ensure!(vistos.insert(chave), "E-mail repetido em {flag}: {email}");
    }
    Ok(())
}

fn validar_entrada(args: &AlterarArgs) -> anyhow::Result<()> {
    if let Some(nome) = &args.nome {
        ensure!(!nome.trim().is_empty(), "Informe o nome do grupo");
    }
    verificar_duplicados(args.membro.iter().map(|m| m.email.clone()), "--membro")?;
    verificar_duplicados(
        args.adicionar.iter().map(|m| m.email.clone()),
        "--adicionar",
    )?;
    verificar_duplicados(args.remover.iter().cloned(), "--remover")?;
    Ok(())
}

fn membros_equivalentes(novos: &[Membro], atuais: &[Email]) -> bool {
    if novos.len() != atuais.len() {
        return false;
    }
    let mut a: Vec<(&str, &str)> = novos
        .iter()
        .map(|m| (m.email.as_str(), m.descricao.as_str()))
        .collect();
    let mut b: Vec<(&str, &str)> = atuais
        .iter()
        .map(|e| (e.email.as_str(), e.descricao.as_str()))
        .collect();
    a.sort_unstable();
    b.sort_unstable();
    a == b
}

fn resolver_dados(args: &AlterarArgs, atual: &Detalhes) -> anyhow::Result<DadosResolvidos> {
    let nome = match &args.nome {
        Some(valor) => valor.trim().to_owned(),
        None => atual.nome.clone(),
    };
    let descricao = match &args.descricao {
        Some(valor) => valor.clone(),
        None => atual.descricao.clone(),
    };
    let membros = if !args.membro.is_empty() {
        args.membro.clone()
    } else if !args.adicionar.is_empty() || !args.remover.is_empty() {
        let mut lista: Vec<Membro> = atual
            .emails
            .iter()
            .map(|e| Membro {
                email: e.email.clone(),
                descricao: e.descricao.clone(),
            })
            .collect();
        for email in &args.remover {
            let antes = lista.len();
            lista.retain(|m| !m.email.eq_ignore_ascii_case(email));
            ensure!(
                lista.len() < antes,
                "E-mail ausente no grupo atual: {email}"
            );
        }
        for novo in &args.adicionar {
            ensure!(
                !lista
                    .iter()
                    .any(|m| m.email.eq_ignore_ascii_case(&novo.email)),
                "E-mail já presente no grupo atual: {}",
                novo.email
            );
            lista.push(novo.clone());
        }
        lista
    } else {
        atual
            .emails
            .iter()
            .map(|e| Membro {
                email: e.email.clone(),
                descricao: e.descricao.clone(),
            })
            .collect()
    };
    ensure!(
        nome != atual.nome
            || descricao != atual.descricao
            || !membros_equivalentes(&membros, &atual.emails),
        "Nenhuma alteração efetiva informada em relação ao estado atual do grupo"
    );
    Ok(DadosResolvidos {
        nome,
        descricao,
        membros,
    })
}

fn amostra_tabela(dom: &Documento) -> bool {
    let Some(script) = dom
        .elementos("script")
        .map(|el| el.texto())
        .find(|texto| texto.contains("infraTabelaDinamica"))
    else {
        return false;
    };
    script.contains("NOVO") && script.contains(MEMBROS)
}

fn membros_serializados(membros: &[Membro]) -> String {
    membros
        .iter()
        .enumerate()
        .map(|(indice, membro)| format!("NOVO{indice}±{}±{}", membro.email, membro.descricao))
        .collect::<Vec<_>>()
        .join("¥")
}

fn preparar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    grupo: &super::Grupo,
    args: &AlterarArgs,
) -> anyhow::Result<(SubmissaoDerivada, DadosResolvidos)> {
    let dom = arvore(tela.html);
    let form = localizar_formulario(&dom, FORM)?;
    let atual = consulta::ler_campos(form, grupo)?;
    let resolvido = resolver_dados(args, &atual)?;
    if !resolvido.membros.is_empty() {
        ensure!(
            amostra_tabela(&dom),
            "O script da tabela dinâmica de endereços não trouxe o formato esperado"
        );
    }
    let serializado = membros_serializados(&resolvido.membros);
    let submissao = derivar_submissao(
        &ALTERACAO,
        instalacao,
        tela,
        Some(unidade),
        &[
            ("txtNome", &resolvido.nome),
            ("txaDescricao", &resolvido.descricao),
            ("txtEmail", ""),
            ("txtDescricaoEmail", ""),
            (MEMBROS, &serializado),
        ],
    )?;
    Ok((submissao, resolvido))
}

fn id_do_retorno(local: &Redirecionamento302, alvo: &str) -> anyhow::Result<()> {
    let destino = local
        .localizacao()
        .context("Redirecionamento sem cabeçalho Location")?;
    let consulta = consulta_do_controlador(destino, local.url_do_envio())
        .context("Redirecionamento fora do controlador do POST")?;
    let lida = ConsultaDoControlador::ler(consulta)?;
    ensure!(
        lida.acao() == Ok("grupo_email_listar"),
        "O envio não voltou para a lista de grupos de e-mail"
    );
    match lida.unico(consulta::CHAVE) {
        Ok(retornado) => ensure!(
            retornado == alvo,
            "O retorno apontou para o grupo {retornado}, diferente do alvo {alvo}"
        ),
        Err(ErroParametroDaUrl::ParametroAusente(_)) => {}
        Err(erro) => {
            return Err(erro).context("O retorno trouxe ID inválido para o grupo alterado");
        }
    }
    Ok(())
}

fn conferir_leitura(lido: &Detalhes, esperado: &DadosResolvidos, alvo: &str) -> anyhow::Result<()> {
    ensure!(
        lido.id == alvo,
        "Grupo relido tem ID {}, esperado {alvo}",
        lido.id
    );
    ensure!(
        lido.nome == esperado.nome,
        "Nome relido ({}) difere do solicitado ({})",
        lido.nome,
        esperado.nome
    );
    ensure!(
        lido.descricao == esperado.descricao,
        "Descrição relida difere da solicitada"
    );
    ensure!(
        membros_equivalentes(&esperado.membros, &lido.emails),
        "Membros relidos diferem dos solicitados"
    );
    Ok(())
}

fn ler_tela_sessao<V: EnvioDoControle>(
    envio: &mut V,
    requisicoes: &mut usize,
    instalacao: &Instalacao,
    url: &str,
    cookie: &str,
) -> anyhow::Result<TelaDoControle> {
    *requisicoes += 1;
    let resposta = envio.get(url, cookie)?;
    let (html, mime) = decodificar_tela_get(instalacao, url, resposta)?;
    Ok(TelaDoControle {
        url: url.to_owned(),
        html,
        mime,
        instalacao: instalacao.clone(),
    })
}

fn alterar_via<V: EnvioDoControle>(
    referencias: &ReferenciasDaSessao,
    unidade: Option<&str>,
    args: &AlterarArgs,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> anyhow::Result<Resultado> {
    let mut requisicoes = 0usize;
    let catalogo = catalogo_via(
        referencias.url_do_controle(),
        referencias.origem(),
        referencias.cookie(),
        unidade,
        colheita,
        |url, ck| {
            requisicoes += 1;
            envio.get(url, ck)
        },
    )?;
    let unidade_id = id_decimal(&catalogo.url, CHAVE_UNIDADE)
        .context("Catálogo sem identidade de unidade")?
        .to_owned();
    let grupo = catalogo
        .lista
        .itens
        .iter()
        .find(|g| g.id == args.id)
        .with_context(|| format!("Grupo de e-mail {} não encontrado na unidade", args.id))?;
    let instalacao = Instalacao::interpretar(referencias.origem())
        .ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    consulta::colher_ofertas(&catalogo.lista, &instalacao, colheita);
    let href_alterar = match grupo.links_de_alteracao.as_slice() {
        [url] => url.as_str(),
        [] => bail!("Grupo {} não publicou link de alteração", args.id),
        _ => bail!("Grupo {} publicou múltiplos links de alteração", args.id),
    };
    let url_alterar = conferir_endereco_relativo_por(
        &instalacao,
        href_alterar,
        ALTERAR,
        CHAVE_UNIDADE,
        &unidade_id,
    )?;
    let tela = ler_tela_sessao(
        envio,
        &mut requisicoes,
        &instalacao,
        &url_alterar,
        referencias.cookie().valor()?,
    )?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&tela.mime)
        .context("Charset da tela de alteração não suportado")?;
    let servida = TelaServida {
        url: &tela.url,
        html: &tela.html,
        codificacao,
    };
    let (submissao, esperado) = preparar(
        &tela.instalacao,
        &servida,
        &catalogo.lista.unidade,
        grupo,
        args,
    )?;

    if !args.confirmar {
        return Ok(Resultado {
            unidade: catalogo.lista.unidade,
            alvo: args.id.clone(),
            id: None,
            nome: esperado.nome,
            descricao: esperado.descricao,
            membros: esperado.membros.len(),
            observacao: None,
            requisicoes,
        });
    }

    requisicoes += 1;
    let envio_res =
        tentar_submissao_via(submissao, referencias.cookie(), |s, ck| envio.post(s, ck));
    let mut falha_envio = None;
    match envio_res {
        Ok(RespostaDoEnvio::Redirecionamento(local)) => {
            if let Err(erro) = id_do_retorno(&local, &args.id) {
                falha_envio = Some(erro);
            }
        }
        Ok(RespostaDoEnvio::Html(_)) => {
            falha_envio = Some(anyhow::anyhow!(
                "O SEI não redirecionou após enviar a alteração do grupo"
            ));
        }
        Err(FalhaNaTentativa::RecusaExplicitaDoSei(msg)) => bail!("{msg}"),
        Err(FalhaNaTentativa::AntesDoTransporte(erro)) => return Err(erro.into()),
        Err(FalhaNaTentativa::AposChamarTransporte(erro)) => {
            falha_envio = Some(erro.into());
        }
    }

    let releitura = (|| -> anyhow::Result<Option<String>> {
        let cookie_val = referencias.cookie().valor()?;
        let tela_lista = ler_tela_sessao(
            envio,
            &mut requisicoes,
            &instalacao,
            &catalogo.url,
            cookie_val,
        )?;
        let lista_relida =
            super::lista_na_unidade(&tela_lista.html, catalogo.lista.unidade.clone())?;
        conferir_lista_completa(&lista_relida)?;
        consulta::colher_ofertas(&lista_relida, &instalacao, colheita);
        let item = lista_relida
            .itens
            .iter()
            .find(|g| g.id == args.id)
            .with_context(|| format!("Grupo {} ausente na lista relida", args.id))?;
        let href_consulta = match item.links_de_consulta.as_slice() {
            [url] => url.as_str(),
            [] => bail!("Grupo {} relido sem link de consulta", args.id),
            _ => bail!("Grupo {} relido com múltiplos links de consulta", args.id),
        };
        let url_consulta = conferir_endereco_relativo_por(
            &instalacao,
            href_consulta,
            AcaoDoSei::GrupoEmailConsultar,
            CHAVE_UNIDADE,
            &unidade_id,
        )?;
        let tela_detalhe = ler_tela_sessao(
            envio,
            &mut requisicoes,
            &instalacao,
            &url_consulta,
            cookie_val,
        )?;
        let lido = consulta::ler_detalhes(&tela_detalhe.html, &catalogo.lista.unidade, item)?;
        conferir_leitura(&lido, &esperado, &args.id)?;
        Ok(Some(args.id.clone()))
    })();

    let obs = observacao(
        releitura
            .as_ref()
            .map(|o| o.clone())
            .map_err(|e| anyhow::anyhow!("{e:#}")),
        Some(&args.id),
    );
    if let Some(erro) = falha_envio {
        return Err(erro.context(format!(
            "Não foi possível confirmar a alteração do grupo {}. Releitura: {obs}",
            args.id
        )));
    }
    if let Err(erro) = releitura {
        bail!("Falha ao confirmar alteração na releitura: {erro:#}");
    }

    Ok(Resultado {
        unidade: catalogo.lista.unidade,
        alvo: args.id.clone(),
        id: Some(args.id.clone()),
        nome: esperado.nome,
        descricao: esperado.descricao,
        membros: esperado.membros.len(),
        observacao: Some(obs),
        requisicoes,
    })
}

pub(super) fn executar(cli: &crate::Cli, args: &AlterarArgs) -> anyhow::Result<()> {
    validar_entrada(args)?;
    let arquivos = configuracao::arquivos_de_acesso()?;
    let referencias =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    if args.confirmar {
        exigir(Escrita::GrupoEmailAlterar, referencias.origem())?;
    }
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &referencias);
    let resultado = alterar_via(
        &referencias,
        cli.unidade.as_deref(),
        args,
        &colheita,
        &mut EnvioHttps,
    )?;
    if cli.json {
        let mut valor = serde_json::to_value(&resultado)?;
        indice_local::anexar_avisos(&mut valor, &indice);
        println!("{valor}");
    } else {
        indice_local::avisar_no_texto(&indice);
        if let Some(id) = &resultado.id {
            println!(
                "Grupo de e-mail {id} alterado na unidade {}: {} ({} membros).",
                resultado.unidade, resultado.nome, resultado.membros
            );
        } else {
            println!(
                "Prévia de alteração do grupo {} na unidade {}: {} ({} membros).",
                args.id, resultado.unidade, resultado.nome, resultado.membros
            );
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "alteracao/tests.rs"]
mod tests;
