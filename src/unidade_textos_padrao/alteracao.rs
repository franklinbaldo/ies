use super::{CHAVE_UNIDADE, Catalogo, TextoPadrao, catalogo_via, ler_lista};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::catalogo_criacao::observacao;
use crate::colheita_do_controle::Colheita;
use crate::configuracao;
use crate::consulta_do_controlador::{ConsultaDoControlador, ErroParametroDaUrl};
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, FalhaNaTentativa,
    OperacaoDeFormulario, Redirecionamento302, RespostaDoEnvio, ResultadoDoEnvio,
    SubmissaoDerivada, TelaServida, consulta_do_controlador, derivar_submissao,
    localizar_formulario, tentar_submissao_via,
};
use crate::indice_local::{self, IndiceLocal};
use crate::instalacao::Instalacao;
use crate::origem_de_treinamento::{Escrita, exigir};
use crate::tela_html::arvore;
use crate::transporte::envio_post::{TelaDoControle, decodificar_tela_get};
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use anyhow::{Context, bail, ensure};
use serde::Serialize;
use std::path::PathBuf;

const FORMULARIO: &str = "frmTextoPadraoInternoCadastro";
const ALTERAR: AcaoDoSei = AcaoDoSei::TextoPadraoInternoAlterar;
const ID_TEXTO: &str = "id_texto_padrao_interno";

const OPERACAO_ALTERAR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ALTERAR,
    formulario: FORMULARIO,
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmAlterarTextoPadraoInterno"),
    campos_ocultos_exigidos: &["hdnIdTextoPadraoInterno"],
    campos_ocultos_reescritos: &[],
    campos_usuario: &["txtNome", "txtDescricao", "txaConteudo"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::AlteraCadastroDeTextosPadraoDaUnidade,
};

#[derive(Debug, clap::Args)]
#[command(group(
    clap::ArgGroup::new("alteracao")
        .required(true)
        .multiple(true)
        .args(["nome", "descricao", "conteudo_arquivo"])
))]
pub(crate) struct AlterarArgs {
    #[arg(value_parser = super::id_do_texto)]
    id: String,
    /// Novo nome do texto padrão
    #[arg(long)]
    nome: Option<String>,
    /// Nova descrição do texto padrão
    #[arg(long)]
    descricao: Option<String>,
    /// Arquivo UTF-8 com o novo fragmento HTML
    #[arg(long, value_name = "ARQUIVO")]
    conteudo_arquivo: Option<PathBuf>,
    /// Efetiva a alteração em treinamento após conferir o formulário
    #[arg(long)]
    confirmar: bool,
}

#[derive(Debug, PartialEq, Eq)]
struct DadosResolvidos {
    nome: String,
    descricao: String,
    conteudo: String,
}

#[derive(Serialize)]
struct Resultado {
    unidade: String,
    alvo: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    nome: String,
    descricao: String,
    conteudo_bytes: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    observacao: Option<String>,
    requisicoes: usize,
}

struct EntradaValidada {
    nome: Option<String>,
    descricao: Option<String>,
    conteudo: Option<String>,
}

fn validar_entrada(args: &AlterarArgs) -> anyhow::Result<EntradaValidada> {
    let nome = match &args.nome {
        Some(valor) => {
            let limpo = valor.trim();
            ensure!(!limpo.is_empty(), "Informe o nome do texto padrão");
            Some(limpo.to_owned())
        }
        None => None,
    };
    let conteudo = match &args.conteudo_arquivo {
        Some(caminho) => {
            let lido = std::fs::read_to_string(caminho).with_context(|| {
                format!(
                    "Não foi possível ler o arquivo de conteúdo {}",
                    caminho.display()
                )
            })?;
            ensure!(
                !lido.trim().is_empty(),
                "Informe um arquivo com conteúdo HTML não vazio"
            );
            Some(lido)
        }
        None => None,
    };
    Ok(EntradaValidada {
        nome,
        descricao: args.descricao.clone(),
        conteudo,
    })
}

fn resolver_dados(
    entrada: &EntradaValidada,
    item: &TextoPadrao,
    conteudo_atual: &str,
) -> anyhow::Result<DadosResolvidos> {
    let nome = entrada.nome.clone().unwrap_or_else(|| item.nome.clone());
    let descricao = entrada
        .descricao
        .clone()
        .unwrap_or_else(|| item.descricao.clone());
    let conteudo = entrada
        .conteudo
        .clone()
        .unwrap_or_else(|| conteudo_atual.to_owned());
    ensure!(
        nome != item.nome || descricao != item.descricao || conteudo != conteudo_atual,
        "Nenhuma alteração efetiva informada em relação ao estado atual do texto padrão"
    );
    Ok(DadosResolvidos {
        nome,
        descricao,
        conteudo,
    })
}

fn url_da_alteracao(catalogo: &Catalogo, item: &TextoPadrao) -> anyhow::Result<String> {
    let [href] = item.alteracoes.as_slice() else {
        if item.alteracoes.is_empty() {
            bail!("Texto padrão {} sem link de alteração publicado", item.id);
        }
        bail!("Texto padrão {} com múltiplos links de alteração", item.id);
    };
    Ok(conferir_endereco_relativo_por(
        &catalogo.instalacao,
        href,
        ALTERAR,
        CHAVE_UNIDADE,
        &catalogo.unidade_id,
    )?)
}

fn preparar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    item: &TextoPadrao,
    entrada: &EntradaValidada,
) -> anyhow::Result<(SubmissaoDerivada, DadosResolvidos)> {
    let dom = arvore(tela.html);
    let form = localizar_formulario(&dom, FORMULARIO)?;
    let conteudo_atual = super::detalhe::ler_campos(form, item)?;
    let resolvido = resolver_dados(entrada, item, &conteudo_atual)?;
    let submissao = derivar_submissao(
        &OPERACAO_ALTERAR,
        instalacao,
        tela,
        Some(unidade),
        &[
            ("txtNome", &resolvido.nome),
            ("txtDescricao", &resolvido.descricao),
            ("txaConteudo", &resolvido.conteudo),
        ],
    )?;
    Ok((submissao, resolvido))
}

fn id_redirecionado(local: &Redirecionamento302, alvo: &str) -> anyhow::Result<()> {
    let destino = local
        .localizacao()
        .context("Redirecionamento sem cabeçalho Location")?;
    let consulta = consulta_do_controlador(destino, local.url_do_envio())
        .context("Redirecionamento fora do controlador do POST")?;
    let lida = ConsultaDoControlador::ler(consulta)?;
    ensure!(
        lida.acao() == Ok("texto_padrao_interno_listar"),
        "O envio não voltou para a lista de textos padrão"
    );
    match lida.unico(ID_TEXTO) {
        Ok(retornado) => ensure!(
            retornado == alvo,
            "O retorno apontou para o texto padrão {retornado}, diferente do alvo {alvo}"
        ),
        Err(ErroParametroDaUrl::ParametroAusente(_)) => {}
        Err(erro) => return Err(erro).context("O retorno trouxe ID inválido para o texto padrão"),
    }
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
    entrada: &EntradaValidada,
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
    let item = catalogo
        .lista
        .itens
        .iter()
        .find(|it| it.id == args.id)
        .with_context(|| format!("Texto padrão {} não encontrado na unidade", args.id))?;
    let url_alterar = url_da_alteracao(&catalogo, item)?;
    let cookie_val = referencias.cookie().valor()?;
    let tela = ler_tela_sessao(
        envio,
        &mut requisicoes,
        &catalogo.instalacao,
        &url_alterar,
        cookie_val,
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
        item,
        entrada,
    )?;

    if !args.confirmar {
        return Ok(Resultado {
            unidade: catalogo.lista.unidade,
            alvo: args.id.clone(),
            id: None,
            nome: esperado.nome,
            descricao: esperado.descricao,
            conteudo_bytes: esperado.conteudo.len(),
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
            if let Err(erro) = id_redirecionado(&local, &args.id) {
                falha_envio = Some(erro);
            }
        }
        Ok(RespostaDoEnvio::Html(_)) => {
            falha_envio = Some(anyhow::anyhow!(
                "A alteração não retornou o redirecionamento esperado"
            ));
        }
        Err(FalhaNaTentativa::RecusaExplicitaDoSei(msg)) => bail!("{msg}"),
        Err(FalhaNaTentativa::AntesDoTransporte(erro)) => return Err(erro.into()),
        Err(FalhaNaTentativa::AposChamarTransporte(erro)) => {
            falha_envio = Some(erro.into());
        }
    }

    let releitura = (|| -> anyhow::Result<Option<String>> {
        let tela_lista = ler_tela_sessao(
            envio,
            &mut requisicoes,
            &catalogo.instalacao,
            &catalogo.url,
            cookie_val,
        )?;
        let lista_relida = ler_lista(
            &catalogo.instalacao,
            &tela_lista.html,
            &catalogo.unidade_id,
            catalogo.lista.unidade.clone(),
        )?;
        let catalogo_relido = Catalogo {
            instalacao: catalogo.instalacao.clone(),
            unidade_id: catalogo.unidade_id.clone(),
            lista: lista_relida,
            url: tela_lista.url,
            html: tela_lista.html,
            mime: tela_lista.mime,
        };
        super::detalhe::guardar_ofertas(&catalogo_relido, colheita);
        let item_relido = catalogo_relido
            .lista
            .itens
            .iter()
            .find(|it| it.id == args.id)
            .with_context(|| format!("Texto padrão {} ausente na lista relida", args.id))?;
        ensure!(
            item_relido.nome == esperado.nome,
            "Nome relido ({}) difere do solicitado ({})",
            item_relido.nome,
            esperado.nome
        );
        ensure!(
            item_relido.descricao == esperado.descricao,
            "Descrição relida difere da solicitada"
        );
        let url_consulta = super::detalhe::link_do_texto(&catalogo_relido, item_relido)?;
        let tela_detalhe = ler_tela_sessao(
            envio,
            &mut requisicoes,
            &catalogo.instalacao,
            &url_consulta,
            cookie_val,
        )?;
        let lido = super::detalhe::conteudo(&tela_detalhe.html, &catalogo_relido, item_relido)?;
        ensure!(
            lido == esperado.conteudo,
            "Conteúdo relido difere do solicitado"
        );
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
            "Não foi possível confirmar a alteração do texto padrão {}. Releitura: {obs}",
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
        conteudo_bytes: esperado.conteudo.len(),
        observacao: Some(obs),
        requisicoes,
    })
}

pub(crate) fn executar(
    unidade: Option<&str>,
    json: bool,
    args: &AlterarArgs,
) -> anyhow::Result<()> {
    let entrada = validar_entrada(args)?;
    let arquivos = configuracao::arquivos_de_acesso()?;
    let referencias =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    if args.confirmar {
        exigir(Escrita::TextoPadraoAlterar, referencias.origem())?;
    }
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &referencias);
    let resultado = alterar_via(
        &referencias,
        unidade,
        args,
        &entrada,
        &colheita,
        &mut EnvioHttps,
    )?;
    if json {
        let mut valor = serde_json::to_value(&resultado)?;
        indice_local::anexar_avisos(&mut valor, &indice);
        println!("{valor}");
    } else {
        indice_local::avisar_no_texto(&indice);
        if let Some(id) = &resultado.id {
            println!(
                "Texto padrão {id} alterado na unidade {}: {} ({} bytes).",
                resultado.unidade, resultado.nome, resultado.conteudo_bytes
            );
        } else {
            println!(
                "Prévia de alteração do texto padrão {} na unidade {}: {} ({} bytes).",
                args.id, resultado.unidade, resultado.nome, resultado.conteudo_bytes
            );
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "alteracao/tests.rs"]
mod tests;
