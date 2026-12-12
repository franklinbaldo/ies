//! Derivação exclusivamente sintética da inclusão de processo ausente.
//! A forma do formulário é hipótese do Todos, não corpo POST capturado no PEN1.
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{conferir_endereco_relativo, tela_do_no_da_raiz};
use crate::bloco::TipoBloco;
use crate::bloco_cli::{Leitura, ler_detalhe_tipado_via};
use crate::bloco_detalhe::BlocoDetalhado;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, TelaServida, consulta_do_controlador,
    derivar_submissao_com_action, enviar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo::NumeroProcesso;
use crate::processo_concluir::escrita::{Contador, FalhaDaTela, obter_tela};
use crate::processo_obter::EnvioDoProcesso;
use crate::tela_html::HtmlServido;
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::EnvioDoControle as _;

#[cfg(test)]
pub(super) fn origem_sintetica(origem: &str) -> bool {
    Instalacao::interpretar(origem).is_some_and(|i| i.url_base() == "https://sei.test/sei")
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(super) enum Erro {
    OrigemNaoSintetica,
    TelaDoNoNaoOferecida,
    Tela(#[from] FalhaDaTela),
    FormularioForaDaFormaSintetica,
    DestinoNaoOferecido,
    CharsetNaoSuportado,
    Formulario(#[from] crate::formulario_web::ErroSubmissaoFormulario),
    #[error(
        "NaoConfirmado: a inclusão processual não foi comprovada; consulte o bloco antes de decidir nova operação"
    )]
    NaoConfirmado,
}

const LUPA: &str = "objLupaBloco = new infraLupaText('txtBloco','hdnIdBloco','";
const ACTION: &str = "document.getElementById('frmVisualizar').action = '";
const CALLBACK: &str = "objLupaBloco.finalizarSelecao";
const SUBMIT: &str = "document.getElementById('frmVisualizar').submit();";

/// Extrai as duas declarações inline da hipótese sintética, sem executar JS.
/// Comentários, strings, declarações repetidas e scripts externos não autorizam.
fn enderecos(html: &HtmlServido) -> Result<(String, String), Erro> {
    let dom = crate::tela_html::arvore(html);
    let mut lupas = Vec::new();
    let mut actions = Vec::new();
    let mut callbacks = 0;
    let mut submits = 0;
    for script in dom.elementos("script") {
        if script.presente("src")
            || script
                .atributo("type")
                .is_some_and(|t| t != "text/javascript")
        {
            continue;
        }
        let texto = script.texto();
        if !texto.contains(LUPA) && !texto.contains(CALLBACK) && !texto.contains(ACTION) {
            continue;
        }
        let mut callback_profundidade: Option<u32> = None;
        crate::tela_html::javascript::visitar_codigo(&texto, |i, c, profundidade, ultimo| {
            if c == '}' && callback_profundidade.is_some_and(|p| profundidade == p + 1) {
                callback_profundidade = None;
            }
            if !matches!(c, 'o' | 'd')
                || !texto.get(..i)?.rsplit('\n').next()?.trim().is_empty()
                || !matches!(ultimo, ' ' | ';' | '}' | '{')
            {
                return Some(());
            }
            let linha = texto.get(i..)?.lines().next()?.trim_end();
            if callback_profundidade.is_none() && profundidade <= 1 {
                if let Some(url) = linha.strip_prefix(LUPA).and_then(|v| v.strip_suffix("');")) {
                    lupas.push(url.to_owned());
                } else if linha.starts_with(CALLBACK) {
                    if linha != "objLupaBloco.finalizarSelecao = function(){" {
                        return None;
                    }
                    callbacks += 1;
                    callback_profundidade = Some(profundidade);
                }
            } else if callback_profundidade.is_some_and(|p| profundidade == p + 1) {
                if let Some(url) = linha
                    .strip_prefix(ACTION)
                    .and_then(|v| v.strip_suffix("';"))
                {
                    if submits != 0 {
                        return None;
                    }
                    actions.push(url.to_owned());
                } else if linha == SUBMIT {
                    if actions.len() != 1 {
                        return None;
                    }
                    submits += 1;
                }
            }
            Some(())
        })
        .ok_or(Erro::FormularioForaDaFormaSintetica)?;
    }
    match (lupas.as_slice(), actions.as_slice(), callbacks, submits) {
        ([lupa], [action], 1, 1) => Ok((lupa.clone(), action.clone())),
        _ => Err(Erro::FormularioForaDaFormaSintetica),
    }
}

/// A mesma linha deve publicar número, tipo e controle de seleção.
fn conferir_lupa(html: &HtmlServido, bloco: &BlocoDetalhado) -> Result<(), Erro> {
    let dom = crate::tela_html::arvore(html);
    let tabelas: Vec<_> = dom.com_id("tblBlocos").collect();
    let [tabela] = tabelas.as_slice() else {
        return Err(Erro::DestinoNaoOferecido);
    };
    if tabela.nome() != "table" {
        return Err(Erro::DestinoNaoOferecido);
    }
    let tipo = match bloco.tipo {
        TipoBloco::Interno => "Interno",
        TipoBloco::Reuniao => "Reunião",
        TipoBloco::Assinatura => return Err(Erro::DestinoNaoOferecido),
    };
    let mut achados = 0;
    for linha in tabela.elementos("tr") {
        let celulas: Vec<_> = linha.filhos().filter(|c| c.nome() == "td").collect();
        let controles: Vec<_> = linha
            .elementos("input")
            .filter(|c| matches!(c.atributo("name"), Some("chkInfraItem" | "rdoBloco")))
            .collect();
        let numero_lido = celulas.get(1).map(|c| c.texto().trim().to_owned());
        if numero_lido.as_deref() != Some(bloco.numero.as_str())
            && !controles
                .iter()
                .any(|c| c.atributo("value") == Some(bloco.numero.as_str()))
        {
            continue;
        }
        let [controle] = controles.as_slice() else {
            return Err(Erro::DestinoNaoOferecido);
        };
        if numero_lido.as_deref() != Some(bloco.numero.as_str())
            || celulas.get(2).is_none_or(|c| c.texto().trim() != tipo)
            || controle.atributo("type") != Some("radio")
            || controle.atributo("value") != Some(bloco.numero.as_str())
        {
            return Err(Erro::DestinoNaoOferecido);
        }
        achados += 1;
    }
    if achados == 1 {
        Ok(())
    } else {
        Err(Erro::DestinoNaoOferecido)
    }
}

const INCLUIR_PROCESSO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::RelBlocoProtocoloCadastrar,
    formulario: "frmVisualizar",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnIdBloco"],
    campos_ocultos_reescritos: &["hdnIdBloco"],
    campos_usuario: &["txtBloco"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::ProcessoIncluidoNoBloco,
    },
};

pub(super) struct Destino<'a> {
    pub(super) bloco: &'a BlocoDetalhado,
    pub(super) unidade: &'a str,
    pub(super) nup: &'a NumeroProcesso,
    pub(super) url_lista: Option<&'a str>,
}

/// Confirma o POST único de inclusão na barra do processo.
/// Mesmo se o transporte falhar, a releitura não transforma uma aceitação ausente em sucesso.
pub(super) fn confirmar<V: EnvioDoProcesso>(
    referencias: &ReferenciasDaSessao,
    colheita: &Colheita<'_>,
    destino: &Destino<'_>,
    id: &str,
    arvore: &HtmlServido,
    cookie: &str,
    rede: &mut Contador<'_, V>,
) -> Result<(), Erro> {
    let instalacao =
        Instalacao::interpretar(referencias.origem()).ok_or(Erro::OrigemNaoSintetica)?;
    let no = tela_do_no_da_raiz(&instalacao, arvore, id).ok_or(Erro::TelaDoNoNaoOferecida)?;
    let (html, mime) = obter_tela(rede, cookie, no.as_str())?;
    let (lupa, action) = enderecos(&html)?;
    let url_lupa =
        conferir_endereco_relativo(&instalacao, &lupa, AcaoDoSei::BlocoSelecionarProcesso, id)
            .map_err(|_| Erro::FormularioForaDaFormaSintetica)?;
    conferir_endereco_relativo(
        &instalacao,
        &action,
        AcaoDoSei::RelBlocoProtocoloCadastrar,
        id,
    )
    .map_err(|_| Erro::FormularioForaDaFormaSintetica)?;
    let (ofertas, _) = obter_tela(rede, cookie, &url_lupa)?;
    conferir_lupa(&ofertas, destino.bloco)?;
    let tela = TelaServida {
        url: no.as_str(),
        html: &html,
        codificacao: codificacao_da_tela(&mime).ok_or(Erro::CharsetNaoSuportado)?,
    };
    let numero = destino.bloco.numero.as_str();
    let submissao = derivar_submissao_com_action(
        &INCLUIR_PROCESSO,
        &instalacao,
        &tela,
        Some(destino.unidade),
        &[("txtBloco", numero), ("hdnIdBloco", numero)],
        Some(&action),
    )?;
    let resposta = enviar_submissao_via(submissao, referencias.cookie(), |s, c| rede.post(s, c));
    let aceita = matches!(
        resposta,
        Ok(RespostaDoEnvio::Redirecionamento(r))
            if aceite_302(r.localizacao(), r.url_do_envio(), id, numero)
    );
    let reler_tipado = |rede: &mut Contador<'_, V>| {
        ler_detalhe_tipado_via(
            referencias,
            Some(destino.unidade),
            destino.bloco.tipo,
            numero,
            colheita,
            rede,
        )
    };
    let relido = match destino.url_lista {
        Some(url) => match crate::bloco_cli::ler_detalhe_da_lista_via(
            referencias,
            destino.unidade,
            destino.bloco.tipo,
            numero,
            url,
            colheita,
            rede,
        ) {
            Ok(lido) => Ok(lido),
            Err(erro) if lista_publicada_desmentida(&erro) => {
                colheita.esquecer_link_lido(destino.bloco.tipo.acao(), destino.unidade, url);
                reler_tipado(rede)
            }
            Err(erro) => Err(erro),
        },
        None => reler_tipado(rede),
    };
    let conferido = matches!(
        relido,
        Ok(crate::bloco_cli::Lido { unidade, leitura: Leitura::Detalhe(depois), .. })
            if unidade == destino.unidade && depois.numero == numero
                && depois.tipo == destino.bloco.tipo
                && depois.itens.iter().any(|i| i.processo == destino.nup.as_str())
    );
    if aceita && conferido {
        Ok(())
    } else {
        Err(Erro::NaoConfirmado)
    }
}

fn lista_publicada_desmentida(erro: &crate::bloco_cli::FalhaLeitura) -> bool {
    match erro {
        crate::bloco_cli::FalhaLeitura::UnidadeInesperada
        | crate::bloco_cli::FalhaLeitura::Bloco(
            crate::bloco::ErroBloco::BlocoNaoEncontradoNaPagina,
        ) => true,
        crate::bloco_cli::FalhaLeitura::Transporte(erro) => erro
            .status_http()
            .is_some_and(|r| matches!(r.status, 404 | 410)),
        _ => false,
    }
}

fn aceite_302(location: Option<&str>, envio: &str, id: &str, bloco: &str) -> bool {
    let Some(q) = location.and_then(|l| consulta_do_controlador(l, envio)) else {
        return false;
    };
    ConsultaDoControlador::ler(q).is_ok_and(|q| {
        q.acao() == Ok("arvore_visualizar")
            && q.unico("id_procedimento") == Ok(id)
            && (q.unico("id_bloco") == Ok(bloco)
                || (q.acao_de_origem() == Ok("rel_bloco_protocolo_cadastrar")
                    && !q.valores("id_bloco").any(|v| v != bloco)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origem_exclusiva_nao_herda_treinamento() {
        assert!(origem_sintetica("https://sei.test/sei"));
        for origem in [
            "https://sei.treinamento.unb.br/sei",
            "https://sei.test.exemplo/sei",
            "https://sei.test/outro",
            "https://sei.test:443/sei",
            "http://sei.test/sei",
        ] {
            assert!(!origem_sintetica(origem));
        }
    }

    #[test]
    fn action_precisa_pertencer_ao_callback_da_lupa() {
        let script = r"<script>
objLupaBloco = new infraLupaText('txtBloco','hdnIdBloco','lupa');
objLupaBloco.finalizarSelecao = function(){
    document.getElementById('frmVisualizar').action = 'cadastro';
    document.getElementById('frmVisualizar').submit();
}
</script>";
        assert_eq!(
            enderecos(&HtmlServido::de_teste(script)).unwrap(),
            ("lupa".into(), "cadastro".into())
        );
        let estranho = script.replace("objLupaBloco.finalizarSelecao", "outro.finalizarSelecao");
        assert!(enderecos(&HtmlServido::de_teste(&estranho)).is_err());
        let segundo = "objLupaBloco.finalizarSelecao = function(){\n}\n";
        for invalido in [
            script.replace("</script>", &format!("{segundo}</script>")),
            format!("{script}<script>\n{segundo}</script>"),
            script.replace(SUBMIT, ""),
            script.replace(SUBMIT, &format!("{SUBMIT}\n    {SUBMIT}")),
            script.replace(
                "    document.getElementById('frmVisualizar').action",
                &format!("    {SUBMIT}\n    document.getElementById('frmVisualizar').action"),
            ),
        ] {
            assert!(enderecos(&HtmlServido::de_teste(&invalido)).is_err());
        }
        let dentro_inicializar = format!(
            "<script>\nfunction inicializar(){{\n{}</script>",
            script
                .trim_start_matches("<script>\n")
                .replace("</script>", "\n}\n")
        );
        assert_eq!(
            enderecos(&HtmlServido::de_teste(&dentro_inicializar)).unwrap(),
            ("lupa".into(), "cadastro".into())
        );
    }

    #[test]
    fn aceite_exige_as_duas_identidades() {
        let envio = "https://sei.test/sei/controlador.php?acao=rel_bloco_protocolo_cadastrar";
        for (loc, esperado) in [
            (
                "controlador.php?acao=arvore_visualizar&id_procedimento=7&id_bloco=31",
                true,
            ),
            (
                "controlador.php?acao=arvore_visualizar&acao_origem=rel_bloco_protocolo_cadastrar&id_procedimento=7&id_bloco=31",
                true,
            ),
            (
                "controlador.php?acao=arvore_visualizar&id_procedimento=8&id_bloco=31",
                false,
            ),
            (
                "controlador.php?acao=arvore_visualizar&id_procedimento=7&id_bloco=32",
                false,
            ),
            (
                "controlador.php?acao=arvore_visualizar&id_procedimento=7&id_bloco=31&id_bloco=32",
                false,
            ),
            (
                "https://outro.test/sei/controlador.php?acao=arvore_visualizar&id_procedimento=7&id_bloco=31",
                false,
            ),
        ] {
            assert_eq!(aceite_302(Some(loc), envio, "7", "31"), esperado);
        }
        assert!(!aceite_302(None, envio, "7", "31"));
    }
}
