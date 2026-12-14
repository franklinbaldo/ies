//! Resolução de destinos, derivação de formulário e releitura para `bloco criar` com `--grupo`/`--para`.
use super::super::abertura::Abertura;
use super::super::destinos::{self, cadastro::UnidadeAtual};
use super::super::{Colheita, EnvioDoControle, FalhaLeitura, ReferenciasDaSessao};
use super::{campo_descricao, derivar_cadastro_tipado};
use crate::bloco::TipoBloco;
use crate::formulario_web::{
    ConferenciaDaUnidade, ConsultaAjax, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, ResultadoDoEnvio, SubmissaoDerivada, TelaServida, derivar_consulta_ajax,
    derivar_submissao,
};
use crate::instalacao::Instalacao;
use crate::processo_enviar::ler_resposta_da_consulta;
use crate::transporte;

const CONSULTA_UNIDADE: ConsultaAjax = ConsultaAjax {
    acao_ajax: crate::acao_do_sei::AcaoAjaxDoSei::UnidadeAutoCompletarOutras,
    campos: &["palavras_pesquisa"],
    efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
        evidencia: "PEN3/UnB: POST consultivo; corpo derivado do Todos, não capturado",
    },
};

fn operacao_criar_com_destinos(tipo: TipoBloco) -> OperacaoDeFormulario {
    OperacaoDeFormulario {
        acao: tipo.acao_cadastrar(),
        formulario: "frmBlocoCadastro",
        envio: EnvioDoFormulario::BotaoDeEnvio("sbmCadastrarBloco"),
        campos_ocultos_exigidos: &[],
        campos_ocultos_reescritos: &["hdnUnidades"],
        campos_usuario: &[
            "txtDescricao",
            "txaDescricao",
            "selGrupoBloco",
            "txtUnidade",
            "selUnidades",
        ],
        resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
        unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
        efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
            o_que: EstadoDoProcesso::BlocoCriadoNaUnidade,
        },
    }
}

pub(super) fn resolver_destinos<V: EnvioDoControle>(
    envio: &mut V,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    cookie: &str,
    para: &[String],
) -> anyhow::Result<Vec<UnidadeAtual>> {
    if para.is_empty() {
        return Ok(Vec::new());
    }
    let declarada = destinos::ajax::url_publicada(tela.html)
        .ok_or_else(|| anyhow::anyhow!("Autocomplete de unidade não declarado no cadastro"))?;
    let mut out = Vec::new();
    for termo in para {
        let consulta = derivar_consulta_ajax(
            &CONSULTA_UNIDADE,
            instalacao,
            tela,
            &declarada,
            &[("palavras_pesquisa", termo.as_str())],
        )?;
        let itens = ler_resposta_da_consulta(envio.post(consulta, cookie)?)?;
        let escolhido = destinos::escolher(termo, &itens)?;
        if !out.iter().any(|d: &UnidadeAtual| d.id == escolhido.id) {
            out.push(escolhido);
        }
    }
    Ok(out)
}

pub(super) fn derivar_com_opcoes(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    descricao: &str,
    grupo: &str,
    tipo: TipoBloco,
    destinos_lista: &[UnidadeAtual],
) -> Result<SubmissaoDerivada, FalhaLeitura> {
    if destinos_lista.is_empty() {
        return derivar_cadastro_tipado(instalacao, tela, unidade, descricao, grupo, tipo);
    }
    let campo = campo_descricao(tela.html)?;
    let operacao = operacao_criar_com_destinos(tipo);
    let hdn_unidades = destinos_lista
        .iter()
        .map(|d| format!("{}±{}", d.id, d.nome))
        .collect::<Vec<_>>()
        .join("¥");
    let mut pares: Vec<(&str, &str)> = vec![
        (campo, descricao),
        ("selGrupoBloco", grupo),
        ("txtUnidade", ""),
        ("hdnUnidades", hdn_unidades.as_str()),
    ];
    for d in destinos_lista {
        pares.push(("selUnidades", d.id.as_str()));
    }
    Ok(derivar_submissao(
        &operacao,
        instalacao,
        tela,
        Some(unidade),
        &pares,
    )?)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn conferir_cadastro_persistido<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    colheita: &Colheita<'_>,
    envio: &mut V,
    tipo: TipoBloco,
    unidade: &str,
    id: &str,
    cookie: &str,
    grupo: &str,
    destinos_lista: &[UnidadeAtual],
) -> anyhow::Result<()> {
    let mut abertura_conf = Abertura::nova(sessao, colheita, envio);
    let (_, aberta) = abertura_conf.lista(tipo, Some(unidade))?;
    let url_alt = aberta
        .lista
        .url_de_alteracao_tipada(&aberta.tela.instalacao, &aberta.tela.url, id, tipo)
        .map_err(FalhaLeitura::from)?;
    let resp_alt = abertura_conf.envio.get(&url_alt, cookie)?;
    let html_alt = transporte::decodificar_resposta(resp_alt)?;
    let conf = destinos::cadastro::ler_confirmacao(&html_alt, id)?;
    if conf.grupo != grupo {
        return Err(FalhaLeitura::NaoConfirmado.into());
    }
    let mut esp: Vec<_> = destinos_lista
        .iter()
        .map(|d| (d.id.as_str(), d.nome.as_str()))
        .collect();
    let mut lidos: Vec<_> = conf
        .destinos
        .iter()
        .map(|d| (d.id.as_str(), d.nome.as_str()))
        .collect();
    esp.sort_unstable();
    lidos.sort_unstable();
    if esp != lidos {
        return Err(FalhaLeitura::NaoConfirmado.into());
    }
    Ok(())
}
