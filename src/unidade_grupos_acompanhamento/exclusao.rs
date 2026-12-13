//! Exclusão publicada na linha, com prévia e releitura integral do catálogo.
use super::{Catalogo, Grupo, abrir_catalogo_completo, criacao, reler_catalogo_completo};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, FalhaNaTentativa,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    decodificar_atributo, derivar_submissao_com_action, tentar_submissao_via,
};
use crate::tela_html::arvore;
use crate::transporte::sessao::{CookieDaSessao, ReferenciasDaSessao};
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use anyhow::{Context, ensure};
use serde::Serialize;
use std::collections::HashSet;

const EXCLUIR: AcaoDoSei = AcaoDoSei::GrupoAcompanhamentoExcluir;
const ID: &str = "hdnInfraItemId";
const SELECIONADOS: &str = "hdnInfraItensSelecionados";
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: EXCLUIR,
    formulario: "frmGrupoAcompanhamentoLista",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnInfraTipoPagina", ID, SELECIONADOS],
    campos_ocultos_reescritos: &[ID],
    campos_usuario: &[],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::AlteraCadastroDeGruposDeAcompanhamentoDaUnidade,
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
    pagina: &crate::visao_do_controle::TelaAtual,
    grupo: &Grupo,
) -> anyhow::Result<SubmissaoDerivada> {
    let [(ancora, chamada)] = grupo.exclusoes.as_slice() else {
        anyhow::bail!("A linha precisa oferecer uma única exclusão individual");
    };
    let prefixo = format!("acaoExcluir('{}',", grupo.id);
    ensure!(
        ancora.strip_prefix("#ID-") == Some(grupo.id.as_str())
            && chamada
                .strip_prefix(&prefixo)
                .is_some_and(|resto| resto.starts_with('\'') && resto.ends_with("');")),
        "Oferta de exclusão aponta para outro ID"
    );
    let dom = arvore(&pagina.html);
    let form = crate::formulario_web::localizar_formulario(&dom, OPERACAO.formulario)?;
    for nome in [ID, SELECIONADOS] {
        let mut controles = form.com_id(nome);
        ensure!(
            controles.next().is_some_and(|no| no.nome() == "input"
                && no.atributo("name") == Some(nome)
                && no.atributo("type") == Some("hidden")
                && no.atributo("value") == Some(""))
                && controles.next().is_none(),
            "Seleção de exclusão ausente, ambígua ou preenchida"
        );
    }
    let action = crate::tela_html::javascript::url_de_exclusao_inline(&dom, OPERACAO.formulario)
        .context("Ação de exclusão individual ausente ou ambígua")?;
    let action = decodificar_atributo(&action);
    let contexto = criacao::escopo(&catalogo.url)?;
    conferir_endereco_relativo_por(
        &catalogo.instalacao,
        &action,
        EXCLUIR,
        criacao::UNIDADE,
        contexto.1,
    )?;
    ensure!(
        criacao::escopo(&action)? == contexto
            && criacao::consulta(&action)?.unico("acao_origem")? == criacao::LISTAR.como_na_url(),
        "A exclusão foi publicada fora do catálogo da unidade"
    );
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&pagina.mime)
        .context("Codificação do formulário de exclusão desconhecida")?;
    Ok(derivar_submissao_com_action(
        &OPERACAO,
        &catalogo.instalacao,
        &TelaServida {
            url: &pagina.url,
            html: &pagina.html,
            codificacao,
        },
        Some(&catalogo.lista.unidade),
        &[(ID, &grupo.id)],
        Some(&action),
    )?)
}

fn conferir_aceite(catalogo: &Catalogo, location: &str) -> anyhow::Result<()> {
    let contexto = criacao::escopo(&catalogo.url)?;
    conferir_endereco_relativo_por(
        &catalogo.instalacao,
        location,
        criacao::LISTAR,
        criacao::UNIDADE,
        contexto.1,
    )?;
    ensure!(
        criacao::escopo(location)? == contexto
            && criacao::consulta(location)?.unico("acao_origem")? == EXCLUIR.como_na_url(),
        "Redirecionamento fora da exclusão da unidade"
    );
    Ok(())
}

fn conferir_lista(catalogo: &Catalogo, depois: &Catalogo, id: &str) -> anyhow::Result<()> {
    criacao::completo(depois)?;
    let contexto = criacao::escopo(&catalogo.url)?;
    let esperado: HashSet<_> = catalogo
        .lista
        .itens
        .iter()
        .filter(|g| g.id != id)
        .map(|g| (g.id.as_str(), g.nome.as_str()))
        .collect();
    let relido: HashSet<_> = depois
        .lista
        .itens
        .iter()
        .map(|g| (g.id.as_str(), g.nome.as_str()))
        .collect();
    ensure!(
        criacao::escopo(&depois.url)? == contexto && relido == esperado,
        "A lista relida diverge da exclusão individual"
    );
    Ok(())
}

fn excluir_via<V: EnvioDoControle>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade: Option<&str>,
    (alvo, confirmar): (&str, bool),
    colheita: &crate::colheita_do_controle::Colheita<'_>,
    envio: &mut V,
) -> anyhow::Result<Resultado> {
    let catalogo = abrir_catalogo_completo(url_controle, origem, cookie, unidade, colheita, envio)?;
    criacao::completo(&catalogo)?;
    let grupo = criacao::escolher(&catalogo, alvo)?;
    let pos = catalogo
        .lista
        .itens
        .iter()
        .position(|g| g.id == grupo.id)
        .context("Grupo ausente após paginação")?;
    let pagina = &catalogo.paginas[catalogo.pagina_do_item[pos]];
    let submissao = preparar(&catalogo, pagina, grupo)?;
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
            conferir_aceite(
                &catalogo,
                resposta.localizacao().context("Location ausente")?,
            )
        });
        let releitura =
            reler_catalogo_completo(&catalogo, url_controle, origem, cookie, colheita, envio)
                .and_then(|depois| conferir_lista(&catalogo, &depois, &grupo.id));
        if let Err(causa) = aceite {
            return Err(causa.context(format!(
                "{aviso}. Releitura: {}",
                crate::catalogo_releitura::verificacao(&releitura)
            )));
        }
        releitura.context(aviso)?;
    }
    Ok(Resultado {
        unidade: catalogo.lista.unidade.clone(),
        id: grupo.id.clone(),
        nome: grupo.nome.clone(),
        excluido: confirmar,
    })
}

pub(super) fn executar(cli: &crate::Cli, alvo: &str, confirmar: bool) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    if confirmar {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::GrupoAcompanhamentoExcluir,
            sessao.origem(),
        )?;
    }
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let colheita = crate::colheita_do_controle::Colheita::das_referencias(&indice, &sessao);
    let resultado = excluir_via(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        cli.unidade.as_deref(),
        (alvo, confirmar),
        &colheita,
        &mut EnvioHttps,
    )?;
    if cli.json {
        println!("{}", serde_json::to_string(&resultado)?);
    } else if resultado.excluido {
        println!(
            "Grupo {} excluído da unidade {}.",
            resultado.id, resultado.unidade
        );
    } else {
        println!(
            "Prévia de exclusão do grupo {} ({}) da unidade {}.",
            resultado.id, resultado.nome, resultado.unidade
        );
    }
    Ok(())
}

#[cfg(test)]
#[path = "exclusao_acervo.rs"]
mod acervo;
