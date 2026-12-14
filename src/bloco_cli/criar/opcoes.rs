//! Resolução de destinos, derivação de formulário e releitura para `bloco criar` com `--grupo`/`--para`.
use super::super::destinos::{self, cadastro::UnidadeAtual};
use super::super::{EnvioDoControle, FalhaLeitura};
use super::{campo_descricao, derivar_cadastro_tipado};
use crate::bloco::{self, TipoBloco};
use crate::formulario_web::{
    ConferenciaDaUnidade, ConsultaAjax, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, ResultadoDoEnvio, SubmissaoDerivada, TelaServida, derivar_consulta_ajax,
    derivar_submissao, valor_da_lupa,
};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo_enviar::ler_resposta_da_consulta;
use crate::transporte;

const CONSULTA_UNIDADE: ConsultaAjax = ConsultaAjax {
    acao_ajax: crate::acao_do_sei::AcaoAjaxDoSei::UnidadeAutoCompletarOutras,
    campos: &["palavras_pesquisa"],
    efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
        evidencia: "PEN3/UnB: POST consultivo; corpo derivado do Todos, não capturado",
    },
};

const fn operacao_criar_com_destinos(tipo: TipoBloco) -> OperacaoDeFormulario {
    OperacaoDeFormulario {
        acao: tipo.acao_cadastrar(),
        formulario: "frmBlocoCadastro",
        envio: EnvioDoFormulario::BotaoDeEnvio("sbmCadastrarBloco"),
        campos_ocultos_exigidos: &["hdnUnidades"],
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
) -> Result<Vec<UnidadeAtual>, FalhaLeitura> {
    if para.is_empty() {
        return Ok(Vec::new());
    }
    let declarada = destinos::ajax::url_publicada(tela.html).ok_or_else(|| {
        FalhaLeitura::Destino("Autocomplete de unidade não declarado no cadastro".to_owned())
    })?;
    let mut out = Vec::new();
    for termo in para {
        let consulta = derivar_consulta_ajax(
            &CONSULTA_UNIDADE,
            instalacao,
            tela,
            &declarada,
            &[("palavras_pesquisa", termo.as_str())],
        )?;
        let itens = ler_resposta_da_consulta(envio.post(consulta, cookie)?)
            .map_err(|e| FalhaLeitura::Destino(e.to_string()))?;
        let escolhido =
            destinos::escolher(termo, &itens).map_err(|e| FalhaLeitura::Destino(e.to_string()))?;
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
    let hdn_unidades = valor_da_lupa(
        destinos_lista
            .iter()
            .map(|d| (d.id.as_str(), d.nome.as_str())),
    );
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

pub(super) fn conferir_cadastro<V: EnvioDoControle>(
    envio: &mut V,
    instalacao: &Instalacao,
    cookie: &str,
    (url_lista, lista): (&str, &bloco::ListaComLinks),
    (id, tipo): (&str, TipoBloco),
    grupo_esperado: &str,
    destinos_esperados: &[UnidadeAtual],
) -> Result<Vec<UnidadeAtual>, FalhaLeitura> {
    let url = lista.url_de_alteracao_tipada(instalacao, url_lista, id, tipo)?;
    let resposta = envio.get(&url, cookie)?;
    let _ = codificacao_da_tela(&resposta.mime).ok_or(FalhaLeitura::NaoConfirmado)?;
    let html =
        transporte::decodificar_resposta(resposta).map_err(|_| FalhaLeitura::NaoConfirmado)?;
    let conf =
        destinos::cadastro::ler_confirmacao(&html, id).map_err(|_| FalhaLeitura::NaoConfirmado)?;
    if conf.grupo != grupo_esperado {
        return Err(FalhaLeitura::NaoConfirmado);
    }
    let mut esp: Vec<_> = destinos_esperados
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
        return Err(FalhaLeitura::NaoConfirmado);
    }
    Ok(conf.destinos)
}
