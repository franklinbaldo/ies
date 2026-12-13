//! Atualiza a descrição no cadastro do documento interno.
use super::{PropriedadesLidas, cadastro_do_documento, ler_formulario, ler_link};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    consulta_do_controlador, derivar_submissao, enviar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo_concluir::escrita::{Contador, obter_tela};
use crate::processo_concluir_cli::com_sessao;
use crate::processo_obter::{PedidoDoAnexo, PedidoDoDocumento};
use crate::tela_html::{Elemento, arvore};
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use crate::{Cli, Documento, DocumentoAcao, Domain};
use anyhow::{Context, ensure};
use serde_json::json;

mod abertura;
pub(crate) use abertura::guardar_oferta;
mod edicao;

#[cfg(test)]
const ACAO: AcaoDoSei = AcaoDoSei::DocumentoAlterar;
const FLAG: &str = "hdnFlagDocumentoCadastro";
const INCERTO: &str = "AlteracaoDaDescricaoNaoConfirmada";

pub(super) fn eh_acao_alterar(acao: AcaoDoSei) -> bool {
    matches!(
        acao,
        AcaoDoSei::DocumentoAlterar | AcaoDoSei::DocumentoAlterarRecebido
    )
}

const CAMPOS: &[&str] = &[
    "txtDataElaboracao",
    "rdoTextoInicial",
    "txtProtocoloDocumentoTextoBase",
    "txtTextoPadrao",
    "txtDescricao",
    "txtNumero",
    "txtNomeArvore",
    "txtDinValor",
    "rdoFormato",
    "chkSinArquivamento",
    "txtRemetente",
    "txtInteressado",
    "txtDestinatario",
    "txtAssunto",
    "txaObservacoes",
    "rdoNivelAcesso",
    "selUnidadesReabertura",
    "selSerie",
    "selTipoConferencia",
    "selInteressados",
    "selDestinatarios",
    "selAssuntos",
    "selGrauSigilo",
    "selHipoteseLegal",
];

const fn operacao(acao: AcaoDoSei) -> OperacaoDeFormulario {
    OperacaoDeFormulario {
        acao,
        formulario: "frmDocumentoCadastro",
        envio: EnvioDoFormulario::SubmitPorScript,
        campos_ocultos_exigidos: &[FLAG, "hdnIdDocumento", "hdnIdProcedimento"],
        campos_ocultos_reescritos: &[FLAG],
        campos_usuario: CAMPOS,
        resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
        unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
        efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
            o_que: EstadoDoProcesso::DocumentoEditado,
        },
    }
}

fn opcoes(select: Elemento<'_>) -> Vec<String> {
    let disponiveis: Vec<_> = select
        .elementos("option")
        .filter(|o| !o.presente("disabled"))
        .collect();
    let mut marcadas: Vec<_> = disponiveis
        .iter()
        .copied()
        .filter(|o| o.presente("selected"))
        .collect();
    if !select.presente("multiple") {
        marcadas = marcadas
            .last()
            .or_else(|| disponiveis.first())
            .copied()
            .into_iter()
            .collect();
    }
    marcadas
        .into_iter()
        .map(|opcao| {
            opcao
                .atributo("value")
                .map_or_else(|| opcao.texto(), str::to_owned)
        })
        .collect()
}

fn conferir_lupas(form: Elemento<'_>) -> anyhow::Result<()> {
    for (select, oculto) in [
        ("selInteressados", "hdnInteressados"),
        ("selDestinatarios", "hdnDestinatarios"),
        ("selAssuntos", "hdnAssuntos"),
    ] {
        if let Some(lista) = form.com_id(select).next() {
            let mut pares = Vec::new();
            for opcao in lista.elementos("option") {
                let id = opcao
                    .atributo("value")
                    .filter(|v| !v.is_empty())
                    .context("ItemDeCadastroSemIdentidade")?;
                pares.push((id, opcao.texto()));
            }
            if !pares.is_empty() {
                let publicado = form
                    .elementos("input")
                    .find(|no| no.atributo("name") == Some(oculto))
                    .and_then(|no| no.atributo("value"));
                let esperado = crate::formulario_web::valor_da_lupa(
                    pares.iter().map(|(id, rotulo)| (*id, rotulo.as_str())),
                );
                ensure!(
                    publicado == Some(esperado.as_str()),
                    "ListaDeCadastroNaoConfirmada"
                );
            }
        }
    }
    Ok(())
}

fn campos(form: Elemento<'_>, alvos: &edicao::Alvos<'_>) -> anyhow::Result<Vec<(String, String)>> {
    conferir_lupas(form)?;
    let mut campos = vec![(FLAG.to_owned(), "2".to_owned())];
    for no in form.descendentes().filter(|no| !no.presente("disabled")) {
        let Some(nome) = no.atributo("name") else {
            continue;
        };
        let tipo = no.atributo("type").unwrap_or("text");
        let valores = match (no.nome(), tipo) {
            ("input", "hidden" | "button" | "submit" | "reset" | "image") => continue,
            ("input", "checkbox" | "radio") if no.presente("checked") => {
                vec![no.atributo("value").unwrap_or("on").to_owned()]
            }
            ("input", "checkbox" | "radio" | "file") => continue,
            ("input", _) => {
                if let Some(valor) = edicao::aplicar_campo_texto(no, nome, alvos)? {
                    vec![valor]
                } else {
                    vec![no.atributo("value").unwrap_or_default().to_owned()]
                }
            }
            ("select", _) => opcoes(no),
            ("textarea", _) => vec![edicao::aplicar_textarea(no, nome, alvos)?],
            _ => continue,
        };
        campos.extend(valores.into_iter().map(|valor| (nome.to_owned(), valor)));
    }
    ensure!(
        campos.iter().any(|(nome, _)| nome == "txtDescricao"),
        "DescricaoSemEdicao"
    );
    if alvos.pedido.nome_arvore.is_some() {
        ensure!(
            campos.iter().any(|(nome, _)| nome == "txtNomeArvore"),
            "NomeArvoreSemEdicao"
        );
    }
    if alvos.pedido.observacao.is_some() {
        ensure!(
            campos.iter().any(|(nome, _)| nome == "txaObservacoes"),
            "ObservacaoSemEdicao"
        );
    }
    if alvos.pedido.numero.is_some() {
        ensure!(
            campos.iter().any(|(nome, _)| nome == "txtNumero"),
            "NumeroSemEdicao"
        );
    }
    if alvos.pedido.data.is_some() {
        ensure!(
            campos.iter().any(|(nome, _)| nome == "txtDataElaboracao"),
            "DataSemEdicao"
        );
    }
    edicao::ajustar_nivel_e_hipotese(form, &mut campos, alvos);
    Ok(campos)
}

fn regra_css_oculta(html: &str, seletor: &str) -> bool {
    let mut cursor = html;
    while let Some(pos) = cursor.find(seletor) {
        let resto = &cursor[pos + seletor.len()..];
        let termina_seletor = resto
            .chars()
            .next()
            .is_some_and(|c| c.is_whitespace() || c == '{');
        if termina_seletor
            && let Some((_, corpo_e_resto)) = resto.split_once('{')
            && let Some((regra, _)) = corpo_e_resto.split_once('}')
        {
            let compacta: String = regra.chars().filter(|c| !c.is_whitespace()).collect();
            if compacta.to_ascii_lowercase().contains("display:none") {
                return true;
            }
        }
        cursor = resto;
    }
    false
}

fn derivar_alvos(
    instalacao: &Instalacao,
    acao: AcaoDoSei,
    tela: &TelaServida<'_>,
    (processo, documento): (&str, &str),
    unidade: Option<&str>,
    alvos: &edicao::Alvos<'_>,
) -> anyhow::Result<SubmissaoDerivada> {
    if alvos.pedido.numero.is_some() && regra_css_oculta(tela.html.as_str(), "#txtNumero") {
        anyhow::bail!("NumeroSemEdicao");
    }
    if alvos.pedido.data.is_some()
        && (regra_css_oculta(tela.html.as_str(), "#divSerieDataElaboracao")
            || regra_css_oculta(tela.html.as_str(), "#txtDataElaboracao"))
    {
        anyhow::bail!("DataSemEdicao");
    }
    ensure!(
        crate::documento_criar::cadastro_oferece_salvar(tela.html),
        "EnvioDeAlteracaoDesconhecido"
    );
    let dom = arvore(tela.html);
    let form = cadastro_do_documento(&dom, documento, processo)?;
    let campos = campos(form, alvos)?;
    let pares: Vec<_> = campos
        .iter()
        .map(|(nome, valor)| (nome.as_str(), valor.as_str()))
        .collect();
    let op = operacao(acao);
    let envio = derivar_submissao(&op, instalacao, tela, unidade, &pares)?;
    let endereco = envio
        .url()
        .strip_prefix(&format!("{}/", instalacao.url_base()))
        .context("EnvioDeAlteracaoInvalido")?;
    conferir_endereco_relativo_por(instalacao, endereco, acao, "id_procedimento", processo)?;
    Ok(envio)
}

fn retorno_confere(
    instalacao: &Instalacao,
    acao: AcaoDoSei,
    (processo, documento): (&str, &str),
    url: &str,
    localizacao: Option<&str>,
) -> anyhow::Result<()> {
    let consulta = localizacao
        .and_then(|loc| consulta_do_controlador(loc, url))
        .context(INCERTO)?;
    let href = format!("controlador.php?{consulta}");
    let acao_retorno = AcaoDoSei::ArvoreVisualizar;
    conferir_endereco_relativo_por(instalacao, &href, acao_retorno, "id_procedimento", processo)
        .context(INCERTO)?;
    conferir_endereco_relativo_por(instalacao, &href, acao_retorno, "id_documento", documento)
        .context(INCERTO)?;
    let consulta = ConsultaDoControlador::ler(consulta).context(INCERTO)?;
    ensure!(
        consulta.sem_chaves_repetidas()
            && consulta.acao_de_origem() == Ok(acao.como_na_url())
            && consulta.unico("atualizar_arvore") == Ok("1"),
        INCERTO
    );
    Ok(())
}

pub(crate) fn tentar_alterar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Documento(Documento {
        acao:
            Some(DocumentoAcao::Alterar {
                numero,
                descricao,
                observacao,
                nome_arvore,
                numero_documento,
                data,
                nivel,
                hipotese_legal,
                confirmar,
            }),
        processo,
        ..
    }) = &cli.command
    else {
        return None;
    };
    Some(com_sessao(cli, |sessao, indice| {
        if *confirmar {
            crate::origem_de_treinamento::exigir(
                crate::origem_de_treinamento::Escrita::DocumentoAlterar,
                sessao.origem,
            )?;
        }
        let pedido_alteracao = edicao::validar_pedido(
            descricao.as_deref(),
            observacao.as_deref(),
            nome_arvore.as_deref(),
            numero_documento.as_deref(),
            *data,
            *nivel,
            hipotese_legal.as_deref(),
        )?;
        let instalacao = Instalacao::interpretar(sessao.origem).context("InstalacaoInvalida")?;
        let pedido = PedidoDoDocumento {
            numero,
            processo: processo.as_ref(),
            unidade: cli.unidade.as_deref(),
            anexo: PedidoDoAnexo::default(),
        };
        let mut envio = EnvioHttps;
        let mut rede = Contador::novo(&mut envio);
        let aberto = abertura::abrir(sessao, &pedido, indice, &instalacao, &mut rede)?;
        let alvo = (aberto.processo.as_str(), aberto.documento.as_str());
        let antes = &aberto.propriedades;
        let antes_hipotese = super::ler_hipotese_selecionada(&aberto.html, alvo.1, alvo.0)?;
        let nivel_anterior = edicao::formatar_nivel(antes.nivel_de_acesso, antes_hipotese.as_ref());
        let (alterar, nivel_pedido_texto) =
            edicao::precisa_alterar(&pedido_alteracao, antes, &nivel_anterior);
        let mut alvos = edicao::Alvos {
            pedido: pedido_alteracao,
            id_hipotese_resolvida: None,
            nivel_pedido_texto,
        };
        let estado = if !alterar {
            "sem_alteracao"
        } else {
            let tela = TelaServida {
                url: &aberto.url,
                html: &aberto.html,
                codificacao: codificacao_da_tela(&aberto.mime)
                    .context("CharsetDeCadastroInesperado")?,
            };
            alvos.id_hipotese_resolvida = edicao::preparar_nivel(
                &mut rede,
                &instalacao,
                &tela,
                &aberto.cookie,
                alvo.1,
                alvo.0,
                &alvos.pedido,
            )?;
            let post = derivar_alvos(
                &instalacao,
                aberto.acao,
                &tela,
                alvo,
                aberto.unidade.as_deref(),
                &alvos,
            )?;
            if *confirmar {
                let resposta = enviar_submissao_via(post, sessao.cookie, |post, cookie| {
                    rede.post(post, cookie)
                })
                .context(INCERTO)?;
                let RespostaDoEnvio::Redirecionamento(retorno) = resposta else {
                    anyhow::bail!(INCERTO);
                };
                retorno_confere(
                    &instalacao,
                    aberto.acao,
                    alvo,
                    retorno.url_do_envio(),
                    retorno.localizacao(),
                )?;
                let (nova, _) =
                    obter_tela(&mut rede, &aberto.cookie, &aberto.url).context(INCERTO)?;
                let mut depois = ler_formulario(&nova, alvo.1, alvo.0).context(INCERTO)?;
                depois.fonte = aberto.acao;
                ensure!(
                    aberto.releitura_confere_unidade(&instalacao, &nova),
                    INCERTO
                );
                edicao::conferir_releitura_estendida(
                    aberto.propriedades.clone(),
                    depois,
                    &nova,
                    alvo,
                    antes_hipotese.as_ref(),
                    &alvos,
                    INCERTO,
                )?;
                "confirmado"
            } else {
                "previa"
            }
        };
        if cli.json {
            let mut mapa = serde_json::Map::new();
            mapa.insert("numero".into(), json!(numero.as_str()));
            mapa.insert("id_documento".into(), json!(alvo.1));
            mapa.insert("id_procedimento".into(), json!(alvo.0));
            edicao::montar_json(&mut mapa, &aberto.propriedades, &nivel_anterior, &alvos);
            mapa.insert("estado".into(), json!(estado));
            mapa.insert("requisicoes".into(), json!(rede.feitas()));
            let mut valor = serde_json::Value::Object(mapa);
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else {
            let resumo = alvos
                .pedido
                .descricao
                .or(alvos.pedido.nome_arvore)
                .or(alvos.pedido.numero)
                .or(alvos.pedido.data.as_deref())
                .or(alvos.pedido.observacao.as_deref())
                .or(alvos.nivel_pedido_texto.as_deref())
                .unwrap_or("");
            println!(
                "Alteração cadastral do documento {} ({estado}): {resumo}",
                numero.as_str()
            );
        }
        Ok(())
    }))
}

#[cfg(test)]
fn derivar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    alvo: (&str, &str),
    unidade: Option<&str>,
    descricao: &str,
) -> anyhow::Result<SubmissaoDerivada> {
    let alvos = edicao::Alvos {
        pedido: edicao::validar_pedido(Some(descricao), None, None, None, None, None, None)?,
        id_hipotese_resolvida: None,
        nivel_pedido_texto: None,
    };
    derivar_alvos(instalacao, ACAO, tela, alvo, unidade, &alvos)
}

#[cfg(test)]
fn conferir_releitura(
    mut antes: PropriedadesLidas,
    depois: PropriedadesLidas,
    descricao: &str,
) -> anyhow::Result<()> {
    descricao.clone_into(&mut antes.descricao);
    ensure!(antes == depois, INCERTO);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::regra_css_oculta;

    #[test]
    fn css_oculta_detecta_display_none_sem_falso_positivo() {
        let interno = "#divSerieDataElaboracao {display:none;}\n#txtNumero {position:absolute;display: none;}";
        assert!(regra_css_oculta(interno, "#divSerieDataElaboracao"));
        assert!(regra_css_oculta(interno, "#txtNumero"));
        assert!(!regra_css_oculta(interno, "#txtDescricao"));
        let externo = "#divSerieDataElaboracao {display:block;}\n#txtNumero {width:14%;}";
        assert!(!regra_css_oculta(externo, "#divSerieDataElaboracao"));
        assert!(!regra_css_oculta(externo, "#txtNumero"));
    }
}

#[cfg(test)]
mod acervo;
