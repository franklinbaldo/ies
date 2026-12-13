//! Exclusão individual oferecida na linha da lista da unidade.
use super::*;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, FalhaNaTentativa,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    decodificar_atributo, derivar_submissao_com_action, tentar_submissao_via,
};
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};

const EXCLUIR: AcaoDoSei = AcaoDoSei::TextoPadraoInternoExcluir;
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
    efeito: EfeitoAvaliado::AlteraCadastroDeTextosPadraoDaUnidade,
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
    item: &TextoPadrao,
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
    let dom = arvore(&pagina.html);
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
    conferir_endereco_relativo_por(
        &catalogo.instalacao,
        &acao,
        EXCLUIR,
        CHAVE_UNIDADE,
        &catalogo.unidade_id,
    )?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&pagina.mime)
        .context("Charset do formulário de exclusão inválido")?;
    Ok(derivar_submissao_com_action(
        &OPERACAO,
        &catalogo.instalacao,
        &TelaServida {
            url: &pagina.url,
            html: &pagina.html,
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
    let catalogo = catalogo_completo_via(url_controle, origem, cookie, unidade, colheita, envio)?;
    let pos = catalogo
        .lista
        .itens
        .iter()
        .position(|i| i.id == id)
        .context("ID ausente do catálogo da unidade ativa")?;
    let item = &catalogo.lista.itens[pos];
    let pagina = &catalogo.paginas[catalogo.pagina_do_item[pos]];
    let submissao = preparar(&catalogo, pagina, item)?;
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
            conferir_endereco_relativo_por(
                &catalogo.instalacao,
                loc,
                ACAO,
                CHAVE_UNIDADE,
                &catalogo.unidade_id,
            )?;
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
            let (html, mime) = crate::transporte::envio_post::decodificar_tela_get(
                &catalogo.instalacao,
                &catalogo.url,
                envio.get(&catalogo.url, cookie.valor()?)?,
            )?;
            let depois = completar_da_tela(
                TelaDoControle {
                    instalacao: catalogo.instalacao.clone(),
                    url: catalogo.url.clone(),
                    html,
                    mime,
                },
                catalogo.unidade_id.clone(),
                catalogo.lista.unidade.clone(),
                cookie,
                colheita,
                envio,
            )?;
            conferir_lista(&catalogo.lista, &depois.lista, id)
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

pub(crate) fn executar(
    unidade: Option<&str>,
    json: bool,
    id: &str,
    confirmar: bool,
) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    if confirmar {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::TextoPadraoExcluir,
            sessao.origem(),
        )?;
    }
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let resultado = excluir_via(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        unidade,
        (id, confirmar),
        &colheita,
        &mut EnvioHttps,
    )?;
    if json {
        println!("{}", serde_json::to_string(&resultado)?);
    } else if confirmar {
        println!(
            "Texto padrão {} excluído da unidade {}.",
            resultado.id, resultado.unidade
        );
    } else {
        println!(
            "Prévia de exclusão do texto padrão {} ({}) da unidade {}.",
            resultado.id, resultado.nome, resultado.unidade
        );
    }
    Ok(())
}

#[cfg(test)]
mod acervo;
