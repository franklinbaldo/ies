//! Confirmação sintética; um POST, releitura independente, sem retry.
use super::{Abertura, EnvioDoControle, FalhaLeitura};
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco::{ListaDeBlocos, TipoBloco};
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    derivar_submissao, enviar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::tela_html::arvore;

const ACAO: AcaoDoSei = AcaoDoSei::BlocoAssinaturaDevolverSintetico;
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ACAO,
    formulario: "frmBlocoDevolverSintetico",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmDevolverBloco"),
    campos_ocultos_exigidos: &["hdnIdBloco"],
    campos_ocultos_reescritos: &[],
    campos_usuario: &[],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::BlocoDevolvido,
    },
};

pub(super) fn derivar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    numero: &str,
) -> anyhow::Result<SubmissaoDerivada> {
    let dom = arvore(tela.html);
    let form = crate::formulario_web::localizar_formulario(&dom, OPERACAO.formulario)?;
    let mut ids = form
        .descendentes()
        .filter(|n| n.atributo("name") == Some("hdnIdBloco"));
    let id = ids.next().ok_or(FalhaLeitura::NaoConfirmado)?;
    anyhow::ensure!(
        ids.next().is_none()
            && id.nome() == "input"
            && id.atributo("type") == Some("hidden")
            && !id.presente("disabled")
            && id.atributo("value") == Some(numero),
        FalhaLeitura::NaoConfirmado
    );
    let s = derivar_submissao(&OPERACAO, instalacao, tela, Some(unidade), &[])?;
    let (_, query) = s.url().split_once('?').ok_or(FalhaLeitura::NaoConfirmado)?;
    let q = ConsultaDoControlador::ler(query)?;
    anyhow::ensure!(
        query.split('&').count() == 4
            && q.sem_chaves_repetidas()
            && q.unico("id_bloco") == Ok(numero)
            && q.acao_de_origem() == Ok(ACAO.como_na_url())
            && s.nomes_dos_campos()
                .iter()
                .map(String::as_str)
                .eq(["hdnIdBloco", "sbmDevolverBloco"]),
        FalhaLeitura::NaoConfirmado
    );
    let corpo = format!("hdnIdBloco={numero}&sbmDevolverBloco=Devolver");
    anyhow::ensure!(s.corpo() == corpo.as_bytes(), FalhaLeitura::NaoConfirmado);
    Ok(s)
}

const AVISO: &str =
    "Devolução não confirmada; a escrita pode ter ocorrido. Consulte o bloco antes de repetir";

fn efeito_incerto() -> anyhow::Error {
    anyhow::Error::new(FalhaLeitura::NaoConfirmado).context(AVISO)
}

pub(super) fn executar<V: EnvioDoControle>(
    abertura: Abertura<'_, '_, V>,
    unidade: &str,
    mut esperada: ListaDeBlocos,
    numero: &str,
    submissao: SubmissaoDerivada,
) -> anyhow::Result<()> {
    let era_unica_pagina = esperada.itens.len() == esperada.total_declarado;
    let total_esperado = esperada
        .total_declarado
        .checked_sub(1)
        .ok_or_else(efeito_incerto)?;
    let prefixo_antes: Vec<_> = esperada
        .itens
        .iter()
        .filter(|b| b.numero != numero)
        .cloned()
        .collect();
    esperada.itens.retain(|b| b.numero != numero);
    if era_unica_pagina {
        esperada.total_declarado = total_esperado;
        esperada.faixa_observada = (total_esperado > 0).then_some(crate::legenda::Faixa {
            inicio: 1,
            fim: total_esperado,
        });
    }
    let eh_sintetica = super::oferta_lista::eh_sintetica(abertura.sessao.origem());
    let resposta = enviar_submissao_via(submissao, abertura.sessao.cookie(), |s, c| {
        abertura.envio.post(s, c)
    })
    .map_err(|erro| anyhow::Error::new(erro).context(AVISO))?;
    let RespostaDoEnvio::Redirecionamento(r) = resposta else {
        return Err(efeito_incerto());
    };
    let aceite = super::oferta_lista::location_lista_aceita(
        r.localizacao(),
        ACAO,
        AcaoDoSei::BlocoRetornar,
        Some(numero),
        eh_sintetica,
    );
    let depois = super::super::ler_tipado(
        abertura,
        Some(unidade),
        TipoBloco::Assinatura,
        None,
        Some(1),
    )
    .map_err(|erro| anyhow::Error::new(erro).context(AVISO))?;
    let super::super::Leitura::Lista(lista) = depois.leitura else {
        return Err(efeito_incerto());
    };
    let lista_ok = if era_unica_pagina {
        lista == esperada
    } else {
        !eh_sintetica
            && lista.tipo == esperada.tipo
            && lista.total_declarado == total_esperado
            && !lista.itens.iter().any(|b| b.numero == numero)
            && lista.itens.starts_with(&prefixo_antes)
    };
    if !aceite || depois.unidade != unidade || !lista_ok {
        return Err(efeito_incerto());
    }
    Ok(())
}
