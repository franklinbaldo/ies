use super::super::destinos::{self, cadastro::UnidadeAtual};
use super::super::{EnvioDoControle, FalhaLeitura};
use crate::bloco::{self, TipoBloco};
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, ResultadoDoEnvio, SubmissaoDerivada, TelaServida, derivar_submissao,
    valor_da_lupa,
};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::transporte;

pub(in crate::bloco_cli) struct OpcoesCriacao<'a> {
    pub(in crate::bloco_cli) grupo: Option<&'a str>,
    pub(in crate::bloco_cli) para: &'a [String],
}

const fn operacao_criar_com_destinos(tipo: TipoBloco) -> OperacaoDeFormulario {
    OperacaoDeFormulario {
        acao: tipo.acao_cadastrar(),
        formulario: "frmBlocoCadastro",
        envio: EnvioDoFormulario::BotaoDeEnvio("sbmCadastrarBloco"),
        campos_ocultos_exigidos: &["hdnUnidades"],
        campos_ocultos_reescritos: &["hdnUnidades"],
        campos_usuario: &["txtDescricao", "txaDescricao", "selGrupoBloco"],
        resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
        unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
        efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
            o_que: EstadoDoProcesso::BlocoCriadoNaUnidade,
        },
    }
}

pub(super) fn derivar_com_destinos(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    descricao: &str,
    grupo: &str,
    destinos: &[UnidadeAtual],
    tipo: TipoBloco,
) -> Result<SubmissaoDerivada, FalhaLeitura> {
    let campo = super::campo_descricao(tela.html)?;
    let operacao = operacao_criar_com_destinos(tipo);
    let hdn_unidades = valor_da_lupa(destinos.iter().map(|d| (d.id.as_str(), d.nome.as_str())));
    Ok(derivar_submissao(
        &operacao,
        instalacao,
        tela,
        Some(unidade),
        &[
            (campo, descricao),
            ("selGrupoBloco", grupo),
            ("hdnUnidades", &hdn_unidades),
        ],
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
    for d in destinos_esperados {
        if !conf
            .destinos
            .iter()
            .any(|atual| atual.id == d.id && atual.nome == d.nome)
        {
            return Err(FalhaLeitura::NaoConfirmado);
        }
    }
    Ok(conf.destinos)
}
