//! Exclusão individual de grupo de e-mail pelo catálogo da unidade.
use super::criacao::{conferir_lista_completa, conferir_unidade_url};
use super::*;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::localizar_formulario;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, FalhaNaTentativa,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    decodificar_atributo, derivar_submissao_com_action, tentar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};

const EXCLUIR: AcaoDoSei = AcaoDoSei::GrupoEmailExcluir;
const LISTAR: AcaoDoSei = AcaoDoSei::GrupoEmailListar;
const CHAVE_UNIDADE: &str = "infra_unidade_atual";
const FORMULARIO: &str = "frmGrupoEmailLista";
const ID: &str = "hdnInfraItemId";
const SELECIONADOS: &str = "hdnInfraItensSelecionados";
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: EXCLUIR,
    formulario: FORMULARIO,
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnInfraTipoPagina", ID, SELECIONADOS],
    campos_ocultos_reescritos: &[ID],
    campos_usuario: &[],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::AlteraCadastroDeGruposEmailDaUnidade,
};

#[derive(Serialize)]
struct Resultado {
    unidade: String,
    id: String,
    nome: String,
    excluido: bool,
}

fn preparar(
    catalogo: &Catalogo,
    instalacao: &Instalacao,
    unidade_id: &str,
    item: &Grupo,
) -> anyhow::Result<SubmissaoDerivada> {
    let [(ancora, chamada)] = item.exclusoes.as_slice() else {
        anyhow::bail!("A linha precisa oferecer uma única exclusão individual");
    };
    let prefixo = format!("acaoExcluir('{}',", item.id);
    ensure!(
        ancora.strip_prefix("#ID-") == Some(item.id.as_str())
            && chamada
                .strip_prefix(&prefixo)
                .is_some_and(|resto| resto.starts_with('\'') && resto.ends_with("');")),
        "A oferta de exclusão aponta para outro ID"
    );
    let dom = arvore(&catalogo.html);
    let form = localizar_formulario(&dom, FORMULARIO)?;
    for nome in [ID, SELECIONADOS] {
        let mut controles = form.com_id(nome);
        ensure!(
            controles
                .next()
                .is_some_and(|c| c.atributo("name") == Some(nome)
                    && c.atributo("type") == Some("hidden")
                    && c.atributo("value") == Some(""))
                && controles.next().is_none(),
            "Seleção da exclusão individual ausente, ambígua ou não vazia"
        );
    }
    let acao = crate::tela_html::javascript::url_de_exclusao_inline(&dom, FORMULARIO)
        .context("Ação de exclusão individual ausente ou ambígua")?;
    let acao = decodificar_atributo(&acao);
    conferir_endereco_relativo_por(instalacao, &acao, EXCLUIR, CHAVE_UNIDADE, unidade_id)?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&catalogo.mime)
        .context("Charset do formulário de exclusão inválido")?;
    Ok(derivar_submissao_com_action(
        &OPERACAO,
        instalacao,
        &TelaServida {
            url: &catalogo.url,
            html: &catalogo.html,
            codificacao,
        },
        Some(&catalogo.lista.unidade),
        &[(ID, &item.id)],
        Some(&acao),
    )?)
}

fn conferir_lista(antes: &Lista, depois: &Lista, id: &str) -> anyhow::Result<()> {
    let outros: HashSet<_> = antes
        .itens
        .iter()
        .filter(|i| i.id != id)
        .map(|i| (i.id.as_str(), i.nome.as_str(), i.descricao.as_str()))
        .collect();
    let relidos: HashSet<_> = depois
        .itens
        .iter()
        .map(|i| (i.id.as_str(), i.nome.as_str(), i.descricao.as_str()))
        .collect();
    ensure!(
        relidos == outros,
        "A lista relida diverge da exclusão individual pedida"
    );
    Ok(())
}

fn excluir_via<V: EnvioDoControle>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade: Option<&str>,
    (id, confirmar): (&str, bool),
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> anyhow::Result<Resultado> {
    let instalacao = Instalacao::interpretar(origem).context("Origem do SEI não reconhecida")?;
    let (_, query) = url_controle
        .split_once('?')
        .context("Controle sem parâmetros")?;
    let unidade_id = ConsultaDoControlador::ler(query)?.unico(CHAVE_UNIDADE)?;
    ensure!(
        !unidade_id.is_empty() && unidade_id.bytes().all(|b| b.is_ascii_digit()),
        "Identidade da unidade inválida"
    );
    let catalogo = catalogo_via(url_controle, origem, cookie, unidade, colheita, |url, c| {
        envio.get(url, c)
    })?;
    conferir_lista_completa(&catalogo.lista)?;
    conferir_unidade_url(&catalogo.url, unidade_id)?;
    let item = catalogo
        .lista
        .itens
        .iter()
        .find(|i| i.id == id)
        .context("ID ausente do catálogo da unidade ativa")?;
    let submissao = preparar(&catalogo, &instalacao, unidade_id, item)?;
    if confirmar {
        let aviso = "Exclusão sem confirmação por releitura. Confira o catálogo antes de repetir";
        let resposta = match tentar_submissao_via(submissao, cookie, |s, c| envio.post(s, c)) {
            Ok(resposta) => Ok(resposta),
            Err(FalhaNaTentativa::AntesDoTransporte(erro)) => return Err(erro).context(aviso),
            Err(FalhaNaTentativa::RecusaExplicitaDoSei(mensagem)) => Err(
                crate::formulario_web::ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(mensagem)
                    .into(),
            ),
            Err(FalhaNaTentativa::AposChamarTransporte(erro)) => Err(erro.into()),
        };
        let aceite = resposta.and_then(|resposta| {
            let RespostaDoEnvio::Redirecionamento(resposta) = resposta else {
                anyhow::bail!("A exclusão não retornou o redirecionamento esperado");
            };
            let loc = resposta
                .localizacao()
                .context("Resposta de exclusão sem Location")?;
            conferir_endereco_relativo_por(&instalacao, loc, LISTAR, CHAVE_UNIDADE, unidade_id)?;
            let (_, query) = loc
                .split_once('?')
                .context("Redirecionamento sem parâmetros")?;
            ensure!(
                ConsultaDoControlador::ler(query)?.unico("acao_origem")? == EXCLUIR.como_na_url(),
                "O redirecionamento não corresponde à exclusão"
            );
            Ok(())
        });
        let releitura = (|| {
            let html =
                transporte::decodificar_resposta(envio.get(&catalogo.url, cookie.valor()?)?)?;
            let depois = lista_na_unidade(&html, catalogo.lista.unidade.clone())?;
            conferir_lista_completa(&depois)?;
            conferir_lista(&catalogo.lista, &depois, id)
        })();
        if let Err(causa) = aceite {
            return Err(causa.context(format!(
                "{aviso}. Releitura: {}",
                crate::catalogo_releitura::verificacao(&releitura)
            )));
        }
        releitura.context(aviso)?;
    }
    Ok(Resultado {
        unidade: catalogo.lista.unidade,
        id: item.id.clone(),
        nome: item.nome.clone(),
        excluido: confirmar,
    })
}

pub(super) fn executar(cli: &crate::Cli, id: &str, confirmar: bool) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao = sessao(&arquivos)?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    if confirmar {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::GrupoEmailExcluir,
            sessao.origem(),
        )?;
    }
    let resultado = excluir_via(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        cli.unidade.as_deref(),
        (id, confirmar),
        &colheita,
        &mut EnvioHttps,
    )?;
    if cli.json {
        println!("{}", serde_json::to_string(&resultado)?);
    } else if confirmar {
        println!(
            "Grupo de e-mail {} excluído da unidade {}.",
            resultado.id, resultado.unidade
        );
    } else {
        println!(
            "Prévia de exclusão do grupo de e-mail {} ({}) da unidade {}.",
            resultado.id, resultado.nome, resultado.unidade
        );
    }
    Ok(())
}

#[cfg(test)]
#[path = "exclusao_acervo.rs"]
mod acervo;
