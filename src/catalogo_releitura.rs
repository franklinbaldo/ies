//! Reconciliação entre aceite pós-POST e releitura independente em catálogos.
use crate::formulario_web::{
    ErroSubmissaoFormulario, FalhaNaTentativa, RespostaDoEnvio, RespostaDoPost, SubmissaoDerivada,
    tentar_submissao_via,
};
use crate::transporte::FalhaTransporte;
use crate::transporte::sessao::CookieDaSessao;
use anyhow::Context;
use std::io::Read;

pub(crate) fn descrever<T>(
    resultado: &anyhow::Result<T>,
    efeito: impl FnOnce(&T) -> String,
) -> String {
    match resultado {
        Ok(valor) => efeito(valor),
        Err(erro) => format!("inconclusiva ({erro:#})"),
    }
}

pub(crate) fn verificacao(resultado: &anyhow::Result<()>) -> String {
    descrever(resultado, |()| "estado solicitado observado".to_owned())
}

/// Submete uma única escrita de catálogo e reconcilia o aceite com uma
/// releitura independente.
///
/// - `AntesDoTransporte`: não houve POST; devolve `antes_do_transporte` sem
///   executar `conferir_releitura`.
/// - `RecusaExplicitaDoSei`, `AposChamarTransporte` ou falha em
///   `conferir_aceite`: executa `conferir_releitura(..., None)` como evidência
///   diagnóstica, nunca confirma a escrita e devolve
///   `sem_aceite(causa, releitura)`.
/// - Aceite confirmado: executa `conferir_releitura(..., Some(&aceite))` e
///   devolve `Ok((aceite, releitura))`.
#[expect(
    clippy::too_many_arguments,
    reason = "Callbacks explícitos de domínio para transporte, aceite, releitura e composição de erro (ADR 0001)"
)]
pub(crate) fn reconciliar_pos_envio<T, R: Read, A, B>(
    transporte: &mut T,
    submissao: SubmissaoDerivada,
    cookie: &CookieDaSessao,
    enviar: impl FnOnce(&mut T, SubmissaoDerivada, &str) -> Result<RespostaDoPost<R>, FalhaTransporte>,
    conferir_aceite: impl FnOnce(RespostaDoEnvio) -> anyhow::Result<A>,
    conferir_releitura: impl FnOnce(&mut T, Option<&A>) -> anyhow::Result<B>,
    antes_do_transporte: impl FnOnce(ErroSubmissaoFormulario) -> anyhow::Error,
    sem_aceite: impl FnOnce(anyhow::Error, anyhow::Result<B>) -> anyhow::Error,
) -> anyhow::Result<(A, anyhow::Result<B>)> {
    let aceite = match tentar_submissao_via(submissao, cookie, |s, c| enviar(transporte, s, c)) {
        Ok(resposta) => conferir_aceite(resposta),
        Err(FalhaNaTentativa::AntesDoTransporte(erro)) => return Err(antes_do_transporte(erro)),
        Err(FalhaNaTentativa::RecusaExplicitaDoSei(mensagem)) => {
            Err(ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(mensagem).into())
        }
        Err(FalhaNaTentativa::AposChamarTransporte(erro)) => Err(erro.into()),
    };
    let releitura = conferir_releitura(transporte, aceite.as_ref().ok());
    match aceite {
        Ok(valor) => Ok((valor, releitura)),
        Err(causa) => Err(sem_aceite(causa, releitura)),
    }
}

/// Reconciliação padrão de catálogo usando `aviso` em pré-envio/releitura e
/// `"{aviso}. Releitura: {observacao}"` quando o aceite não se confirma.
#[expect(
    clippy::too_many_arguments,
    reason = "Callbacks explícitos de domínio para transporte, aceite, releitura e formatação da observação (ADR 0001)"
)]
pub(crate) fn conferir_com_observacao<T, R: Read, A, B>(
    transporte: &mut T,
    submissao: SubmissaoDerivada,
    cookie: &CookieDaSessao,
    aviso: &'static str,
    enviar: impl FnOnce(&mut T, SubmissaoDerivada, &str) -> Result<RespostaDoPost<R>, FalhaTransporte>,
    conferir_aceite: impl FnOnce(RespostaDoEnvio) -> anyhow::Result<A>,
    conferir_releitura: impl FnOnce(&mut T, Option<&A>) -> anyhow::Result<B>,
    observar: impl FnOnce(anyhow::Result<B>) -> String,
) -> anyhow::Result<(A, B)> {
    let (aceito, releitura) = reconciliar_pos_envio(
        transporte,
        submissao,
        cookie,
        enviar,
        conferir_aceite,
        conferir_releitura,
        |erro| anyhow::Error::new(erro).context(aviso),
        |causa, releitura| causa.context(format!("{aviso}. Releitura: {}", observar(releitura))),
    )?;
    let lido = releitura.context(aviso)?;
    Ok((aceito, lido))
}

/// Atalho para escritas de catálogo cujo aceite e releitura validam `()` e
/// cuja evidência usa [`verificacao`].
pub(crate) fn conferir_escrita<T, R: Read>(
    transporte: &mut T,
    submissao: SubmissaoDerivada,
    cookie: &CookieDaSessao,
    aviso: &'static str,
    enviar: impl FnOnce(&mut T, SubmissaoDerivada, &str) -> Result<RespostaDoPost<R>, FalhaTransporte>,
    conferir_aceite: impl FnOnce(RespostaDoEnvio) -> anyhow::Result<()>,
    conferir_releitura: impl FnOnce(&mut T) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    conferir_com_observacao(
        transporte,
        submissao,
        cookie,
        aviso,
        enviar,
        conferir_aceite,
        |transporte, _| conferir_releitura(transporte),
        |releitura| verificacao(&releitura),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::acao_do_sei::AcaoDoSei;
    use crate::formulario_web::{
        CodificacaoDaTela, ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario,
        OperacaoDeFormulario, ResultadoDoEnvio, TelaServida, derivar_submissao,
    };
    use crate::instalacao::Instalacao;
    use crate::tela_html::HtmlServido;
    use crate::transporte::StatusHttpRecusado;
    use crate::transporte::testes_http::resposta_post;
    use std::cell::Cell;
    use std::io::Cursor;
    use std::path::PathBuf;

    const AVISO: &str =
        "Escrita sem confirmação por releitura. Confira o catálogo antes de repetir";
    const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
        acao: AcaoDoSei::GrupoBlocoExcluir,
        formulario: "frmCatalogo",
        envio: EnvioDoFormulario::BotaoDeEnvio("sbmSalvar"),
        campos_ocultos_exigidos: &["hdnId"],
        campos_ocultos_reescritos: &[],
        campos_usuario: &[],
        resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
        unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
        efeito: EfeitoAvaliado::AlteraCadastroDeMarcadoresDaUnidade,
    };

    #[derive(Default)]
    struct Contadores {
        envios: usize,
        releituras: usize,
    }

    fn submissao() -> SubmissaoDerivada {
        let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let hash = "a".repeat(64);
        let url = format!(
            "https://sei.test/sei/controlador.php?acao=grupo_bloco_excluir&infra_hash={hash}"
        );
        let html = HtmlServido::de_teste(&format!(
            "<html><a id='lnkInfraUnidade'>TESTE</a>\
             <form id='frmCatalogo' method='post' action='controlador.php?acao=grupo_bloco_excluir&amp;infra_hash={hash}'>\
             <input type='hidden' name='hdnId' value='1'>\
             <button type='submit' name='sbmSalvar' value='Salvar'>Salvar</button>\
             </form></html>"
        ));
        derivar_submissao(
            &OPERACAO,
            &instalacao,
            &TelaServida {
                url: &url,
                html: &html,
                codificacao: CodificacaoDaTela::Iso88591,
            },
            Some("TESTE"),
            &[],
        )
        .unwrap()
    }

    fn post_302(localizacao: &str) -> RespostaDoPost<Cursor<Vec<u8>>> {
        resposta_post(
            302,
            "text/html; charset=utf-8",
            Vec::new(),
            Some(0),
            Some(localizacao.to_owned()),
        )
    }

    fn post_validacao_sei(mensagem: &str) -> RespostaDoPost<Cursor<Vec<u8>>> {
        let corpo = format!(
            "<html><body><textarea id='txaInfraValidacao'>{mensagem}</textarea></body></html>"
        );
        let len = corpo.len();
        resposta_post(
            200,
            "text/html; charset=utf-8",
            corpo.into_bytes(),
            Some(len),
            None,
        )
    }

    fn cookie_sintetico() -> CookieDaSessao {
        CookieDaSessao::sintetico("PHPSESSID=SINTETICO")
    }

    fn erro_submissao(erro: &anyhow::Error) -> Option<&ErroSubmissaoFormulario> {
        erro.chain()
            .find_map(|causa| causa.downcast_ref::<ErroSubmissaoFormulario>())
    }

    fn tem_validacao_sei(erro: &anyhow::Error, esperada: &str) -> bool {
        matches!(
            erro_submissao(erro),
            Some(ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(m)) if m == esperada
        )
    }

    #[test]
    fn descrever_e_verificacao_formatam_sucesso_e_erro() {
        assert_eq!(verificacao(&Ok(())), "estado solicitado observado");
        assert_eq!(
            verificacao(&Err(anyhow::anyhow!("502"))),
            "inconclusiva (502)"
        );
        assert_eq!(
            descrever(&Ok(Some("42")), |id| match id {
                Some(id) => format!("candidato {id}"),
                None => "sem novo".to_owned(),
            }),
            "candidato 42"
        );
    }

    #[test]
    fn antes_do_transporte_pula_releitura_e_preserva_causa() {
        let mut cnt = Contadores::default();
        let ausente = PathBuf::from(format!(
            "/tmp/ies-catalogo-releitura-ausente-{}.cookie",
            std::process::id()
        ));
        let cookie = CookieDaSessao::ler(&ausente);
        let erro = conferir_escrita(
            &mut cnt,
            submissao(),
            &cookie,
            AVISO,
            |c, _, _| {
                c.envios += 1;
                Ok(post_302("controlador.php?acao=grupo_bloco_listar"))
            },
            |_| unreachable!("conferir_aceite não deve rodar sem transporte"),
            |c| {
                c.releituras += 1;
                Ok(())
            },
        )
        .unwrap_err();
        assert_eq!((cnt.envios, cnt.releituras), (0, 0));
        assert!(format!("{erro:#}").contains(AVISO));
        assert!(matches!(
            erro_submissao(&erro),
            Some(ErroSubmissaoFormulario::Transporte(
                FalhaTransporte::CookieDaSessaoIlegivel(_)
            ))
        ));

        // Padrão de alteracao.rs: AntesDoTransporte sem `.context(aviso)`.
        let mut sem_aviso = Contadores::default();
        let erro_sem_aviso = reconciliar_pos_envio(
            &mut sem_aviso,
            submissao(),
            &cookie,
            |c, _, _| {
                c.envios += 1;
                Ok(post_302("controlador.php?acao=grupo_bloco_listar"))
            },
            |_| Ok(()),
            |c, _: Option<&()>| {
                c.releituras += 1;
                Ok(())
            },
            Into::into,
            |causa, _| causa,
        )
        .unwrap_err();
        assert_eq!((sem_aviso.envios, sem_aviso.releituras), (0, 0));
        assert!(!format!("{erro_sem_aviso:#}").contains(AVISO));
        assert!(matches!(
            erro_sem_aviso.downcast_ref::<ErroSubmissaoFormulario>(),
            Some(ErroSubmissaoFormulario::Transporte(
                FalhaTransporte::CookieDaSessaoIlegivel(_)
            ))
        ));
    }

    #[test]
    fn recusa_explicita_do_sei_sempre_executa_releitura_e_nunca_retorna_ok() {
        let cookie = cookie_sintetico();
        for (msg, resultado_releitura, sufixo_esperado) in [
            ("Item já cadastrado.", Ok(()), "estado solicitado observado"),
            (
                "Recusa de validação.",
                Err("502 na releitura"),
                "inconclusiva (502 na releitura)",
            ),
        ] {
            let mut cnt = Contadores::default();
            let aceites = Cell::new(0usize);
            let erro = conferir_escrita(
                &mut cnt,
                submissao(),
                &cookie,
                AVISO,
                |c, _, _| {
                    c.envios += 1;
                    Ok(post_validacao_sei(msg))
                },
                |_| {
                    aceites.set(aceites.get() + 1);
                    Ok(())
                },
                |c| {
                    c.releituras += 1;
                    resultado_releitura.map_err(|e| anyhow::anyhow!(e))
                },
            )
            .unwrap_err();
            assert_eq!((cnt.envios, aceites.get(), cnt.releituras), (1, 0, 1));
            let texto = format!("{erro:#}");
            assert!(
                texto.contains(&format!("{AVISO}. Releitura: {sufixo_esperado}")),
                "{texto}"
            );
            assert!(tem_validacao_sei(&erro, msg), "{texto}");
        }

        // Em conferir_com_observacao, a releitura recebe None e preserva ValidacaoRecusadaPeloSei.
        let mut cnt = Contadores::default();
        let erro = conferir_com_observacao(
            &mut cnt,
            submissao(),
            &cookie,
            AVISO,
            |c, _, _| {
                c.envios += 1;
                Ok(post_validacao_sei("Nome duplicado."))
            },
            |_| Ok("99".to_owned()),
            |c, id_aceito| {
                c.releituras += 1;
                assert!(id_aceito.is_none());
                Ok(Some("42".to_owned()))
            },
            |releitura| {
                descrever(&releitura, |candidato| match candidato {
                    Some(id) => format!("candidato {id}"),
                    None => "catálogo sem novo item".to_owned(),
                })
            },
        )
        .unwrap_err();
        assert_eq!((cnt.envios, cnt.releituras), (1, 1));
        let texto = format!("{erro:#}");
        assert!(
            texto.contains(&format!("{AVISO}. Releitura: candidato 42")),
            "{texto}"
        );
        assert!(tem_validacao_sei(&erro, "Nome duplicado."), "{texto}");
    }

    #[test]
    fn apos_chamar_transporte_executa_releitura_e_preserva_causa() {
        let cookie = cookie_sintetico();
        for (falha, resultado_releitura, sufixo_esperado) in [
            (
                FalhaTransporte::Status(StatusHttpRecusado::sem_mensagem(503)),
                Ok(()),
                "estado solicitado observado",
            ),
            (
                FalhaTransporte::Rede,
                Err("timeout"),
                "inconclusiva (timeout)",
            ),
        ] {
            let mut cnt = Contadores::default();
            let aceites = Cell::new(0usize);
            let erro = conferir_escrita(
                &mut cnt,
                submissao(),
                &cookie,
                AVISO,
                |c, _, _| {
                    c.envios += 1;
                    Err::<RespostaDoPost<Cursor<Vec<u8>>>, _>(falha.clone())
                },
                |_| {
                    aceites.set(aceites.get() + 1);
                    Ok(())
                },
                |c| {
                    c.releituras += 1;
                    resultado_releitura.map_err(|e| anyhow::anyhow!(e))
                },
            )
            .unwrap_err();
            assert_eq!((cnt.envios, aceites.get(), cnt.releituras), (1, 0, 1));
            let texto = format!("{erro:#}");
            assert!(
                texto.contains(&format!("{AVISO}. Releitura: {sufixo_esperado}")),
                "{texto}"
            );
            assert_eq!(
                erro_submissao(&erro),
                Some(&ErroSubmissaoFormulario::Transporte(falha))
            );
        }
    }

    #[test]
    fn ok_valida_aceite_e_releitura_e_falhas_de_cada_etapa() {
        let cookie = cookie_sintetico();

        // Caminho nominal com aceite de ID e releitura emparelhada.
        let mut ok_cnt = Contadores::default();
        let (aceito, relido) = conferir_com_observacao(
            &mut ok_cnt,
            submissao(),
            &cookie,
            AVISO,
            |c, _, _| {
                c.envios += 1;
                Ok(post_302("controlador.php?acao=grupo_bloco_listar#ID-42"))
            },
            |resposta| match resposta {
                RespostaDoEnvio::Redirecionamento(r) => {
                    assert_eq!(
                        r.localizacao(),
                        Some("controlador.php?acao=grupo_bloco_listar#ID-42")
                    );
                    Ok("42".to_owned())
                }
                RespostaDoEnvio::Html(_) => anyhow::bail!("302 esperado"),
            },
            |c, id| {
                c.releituras += 1;
                assert_eq!(id.map(String::as_str), Some("42"));
                Ok(Some("42".to_owned()))
            },
            |_| unreachable!("observação não é chamada no sucesso"),
        )
        .unwrap();
        assert_eq!((aceito.as_str(), relido.as_deref()), ("42", Some("42")));
        assert_eq!((ok_cnt.envios, ok_cnt.releituras), (1, 1));

        // Aceite falha na validação do 302: releitura ainda executa e erro agrega observação.
        let mut aceite_err_cnt = Contadores::default();
        let aceites = Cell::new(0usize);
        let erro_aceite = conferir_escrita(
            &mut aceite_err_cnt,
            submissao(),
            &cookie,
            AVISO,
            |c, _, _| {
                c.envios += 1;
                Ok(post_302("controlador.php?acao=outra"))
            },
            |_| {
                aceites.set(aceites.get() + 1);
                anyhow::bail!("Location divergente")
            },
            |c| {
                c.releituras += 1;
                Ok(())
            },
        )
        .unwrap_err();
        assert_eq!(
            (
                aceite_err_cnt.envios,
                aceites.get(),
                aceite_err_cnt.releituras
            ),
            (1, 1, 1)
        );
        let texto = format!("{erro_aceite:#}");
        assert!(
            texto.contains(&format!("{AVISO}. Releitura: estado solicitado observado")),
            "{texto}"
        );
        assert!(texto.contains("Location divergente"), "{texto}");

        // Aceite OK, mas releitura falha: preserva aviso e causa da releitura (sem "Releitura: ...").
        let mut rel_err_cnt = Contadores::default();
        let aceites_rel = Cell::new(0usize);
        let erro_rel = conferir_escrita(
            &mut rel_err_cnt,
            submissao(),
            &cookie,
            AVISO,
            |c, _, _| {
                c.envios += 1;
                Ok(post_302("controlador.php?acao=grupo_bloco_listar"))
            },
            |_| {
                aceites_rel.set(aceites_rel.get() + 1);
                Ok(())
            },
            |c| {
                c.releituras += 1;
                anyhow::bail!("EstadoDivergente")
            },
        )
        .unwrap_err();
        assert_eq!(
            (
                rel_err_cnt.envios,
                aceites_rel.get(),
                rel_err_cnt.releituras
            ),
            (1, 1, 1)
        );
        let texto = format!("{erro_rel:#}");
        assert!(texto.contains(AVISO), "{texto}");
        assert!(texto.contains("EstadoDivergente"), "{texto}");
        assert!(!texto.contains("Releitura:"), "{texto}");
    }
}
