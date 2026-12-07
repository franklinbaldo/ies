//! Cenários sintéticos de período de geração sem texto contra o anti-IES.
use super::*;

const INICIO_ZERO: &str = "01/12/2026";

#[derive(Clone, Copy)]
pub(crate) enum Caso {
    Paginado,
    Zero,
}

pub(super) fn cenario(caso: Caso) -> Gravacao {
    let base = Gravacao {
        texto: "",
        ..InstalacaoGravada::Goias.gravacao()
    };
    match caso {
        Caso::Paginado => Gravacao {
            deslocamento_identidades: 400,
            total: 11,
            faixas: &[(1, 10), (11, 11)],
            processos: &[&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10], &[11]],
            ..base
        },
        Caso::Zero => Gravacao {
            periodo_geracao: Some((INICIO_ZERO, goias::ATE)),
            total: 0,
            faixas: &[],
            processos: &[],
            ..base
        },
    }
}

pub(super) fn post(caso: Caso, formulario: &str) -> String {
    // O formulário de Goiás fornece os órgãos padrão e os controles de paginação.
    let sem_texto = formulario.replace("&q=oficio", "&q=");
    assert_ne!(sem_texto, formulario);
    match caso {
        Caso::Paginado => sem_texto,
        Caso::Zero => {
            let intervalo = sem_texto.replace(
                "txtDataInicio=01%2F01%2F2026",
                "txtDataInicio=01%2F12%2F2026",
            );
            assert_ne!(intervalo, sem_texto);
            intervalo
        }
    }
}

#[test]
fn cli_reproduz_periodo_de_geracao_sem_texto_com_paginacao_e_zero() {
    let paginado = InstalacaoGravada::PeriodoSintetico(Caso::Paginado);
    conferir_cli(paginado, 0);
    conferir_cli(paginado, 1);
    conferir_cli(InstalacaoGravada::PeriodoSintetico(Caso::Zero), 0);
}
