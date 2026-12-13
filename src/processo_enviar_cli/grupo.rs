//! Envio por grupo (#875): reutiliza a consulta de grupo e o envio plural.
//! A confirmação exige treinamento antes da primeira consulta,
//! mesmo para grupo de um único membro.
use super::{resultado_envio, sigla_de_destino};
use crate::Cli;
use crate::colheita_do_controle::Colheita;
use crate::grupo_envio_cli::{Grupo, Membro, obter_via};
use crate::processo::NumeroProcesso;
use crate::processo_concluir::escrita::Contador;
use crate::processo_concluir_cli::com_sessao_referencias;
use crate::processo_enviar::{PedidoDoEnvio, enviar_processo_com_membros};
use crate::visao_do_controle::EnvioHttps;

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum ErroGrupoDaPrevia {
    IdDeGrupoInvalido,
    GrupoSemMembros,
    MembroSemSigla { id: String },
}

pub(crate) fn id_de_grupo(id: &str) -> Result<String, ErroGrupoDaPrevia> {
    if id.is_empty() || id.trim() != id || id.chars().any(char::is_control) {
        return Err(ErroGrupoDaPrevia::IdDeGrupoInvalido);
    }
    Ok(id.to_owned())
}

fn sigla(membro: &Membro) -> Result<String, ErroGrupoDaPrevia> {
    let (sigla, _) =
        membro
            .nome
            .split_once(" - ")
            .ok_or_else(|| ErroGrupoDaPrevia::MembroSemSigla {
                id: membro.id.clone(),
            })?;
    sigla_de_destino(sigla).map_err(|_| ErroGrupoDaPrevia::MembroSemSigla {
        id: membro.id.clone(),
    })
}

fn siglas_do_grupo(grupo: &Grupo) -> Result<Vec<String>, ErroGrupoDaPrevia> {
    if grupo.unidades.is_empty() {
        return Err(ErroGrupoDaPrevia::GrupoSemMembros);
    }
    grupo.unidades.iter().map(sigla).collect()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn executar(
    cli: &Cli,
    nup: &NumeroProcesso,
    ids: &[String],
    para: &[String],
    manter_aberto: bool,
    remover_anotacoes: bool,
    notificar_email: bool,
    retorno_programado: Option<crate::processo_enviar::PrazoRetorno>,
    reabertura_programada: Option<crate::processo_prazo::PrazoProgramado>,
    confirmar: bool,
) -> anyhow::Result<()> {
    com_sessao_referencias(cli, |sessao, indice, referencias| {
        if confirmar {
            crate::origem_de_treinamento::exigir(
                crate::origem_de_treinamento::Escrita::ProcessoEnviarGrupo,
                sessao.origem,
            )?;
        }
        let mut https = EnvioHttps;
        let mut rede = Contador::novo(&mut https);
        let colheita = Colheita::das_referencias(indice, referencias);
        let mut controle = None;
        let mut grupos_unicos: Vec<String> = Vec::new();
        for id in ids {
            if !grupos_unicos.contains(id) {
                grupos_unicos.push(id.clone());
            }
        }
        let mut unidade_observada: Option<String> = None;
        let mut grupos_resolvidos: Vec<String> = Vec::with_capacity(grupos_unicos.len());
        let mut membros_dados: Vec<(String, String)> = Vec::new();
        for id in &grupos_unicos {
            let unidade_esperada = cli.unidade.as_deref().or(unidade_observada.as_deref());
            let (unidade, grupo) = obter_via(
                referencias,
                unidade_esperada,
                id,
                &colheita,
                &mut rede,
                |tela| {
                    if controle.is_none() {
                        controle = Some(tela);
                    }
                },
            )?;
            if unidade_observada.is_none() {
                unidade_observada = Some(unidade);
            }
            let siglas_grupo = siglas_do_grupo(&grupo)?;
            for (membro, sigla) in grupo.unidades.into_iter().zip(siglas_grupo) {
                if let Some((_, anterior)) =
                    membros_dados.iter().find(|(mid, _)| *mid == membro.id)
                {
                    anyhow::ensure!(
                        anterior.eq_ignore_ascii_case(&sigla),
                        "IdentidadeDoMembroDivergente"
                    );
                } else {
                    membros_dados.push((membro.id, sigla));
                }
            }
            grupos_resolvidos.push(grupo.id);
        }
        let unidade = unidade_observada.ok_or(ErroGrupoDaPrevia::GrupoSemMembros)?;
        let mut siglas: Vec<String> = membros_dados
            .iter()
            .map(|(_, sigla)| sigla.clone())
            .collect();
        siglas.extend_from_slice(para);
        let (primeiro, outros) = siglas
            .split_first()
            .ok_or(ErroGrupoDaPrevia::GrupoSemMembros)?;
        let outros: Vec<_> = outros.iter().map(String::as_str).collect();
        let membros: Vec<_> = membros_dados
            .iter()
            .map(|(id, sigla)| (id.as_str(), sigla.as_str()))
            .collect();
        let pedido = PedidoDoEnvio {
            nup,
            unidade: Some(&unidade),
            para: primeiro,
            outros: &outros,
            manter_aberto,
            remover_anotacoes,
            notificar_email,
            retorno_programado,
            reabertura_programada,
            confirmar,
        };
        let mut feito =
            enviar_processo_com_membros(sessao, &pedido, indice, &mut rede, &membros, controle)?;
        feito.requisicoes = rede.feitas();
        if cli.json {
            let mut valor = serde_json::to_value(resultado_envio(&feito))?;
            let objeto = valor
                .as_object_mut()
                .ok_or_else(|| anyhow::anyhow!("Resultado do envio não é um objeto JSON"))?;
            match grupos_resolvidos.as_slice() {
                [unico] => {
                    objeto.insert(
                        "grupo_id".into(),
                        serde_json::Value::String(unico.clone()),
                    );
                }
                varios => {
                    objeto.insert("grupo_ids".into(), serde_json::json!(varios));
                }
            }
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{}", serde_json::to_string_pretty(&valor)?);
        } else {
            println!(
                "{}",
                super::humano::humano_com_grupos(&feito, &grupos_resolvidos)
            );
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::processo_enviar::{Destino, conferir_membros};

    fn grupo(membros: &[(&str, &str)]) -> Grupo {
        Grupo {
            id: "004".into(),
            nome: "Grupo".into(),
            descricao: String::new(),
            unidades: membros
                .iter()
                .map(|(id, nome)| Membro {
                    id: (*id).into(),
                    nome: (*nome).into(),
                })
                .collect(),
        }
    }

    fn destino(id: &str, sigla: &str) -> Destino {
        Destino {
            id_unidade: id.into(),
            sigla: sigla.into(),
            descricao: format!("{sigla} - Unidade"),
        }
    }

    #[test]
    fn grupo_preserva_identidade_lexical_e_recusa_homonimo() {
        let g = grupo(&[("001", "X - Unidade"), ("002", "Y - Unidade")]);
        assert_eq!(id_de_grupo("004").unwrap(), "004");
        assert_eq!(siglas_do_grupo(&g).unwrap(), ["X", "Y"]);
        let membros = [("001", "X"), ("002", "Y")];
        assert!(conferir_membros(&membros, &[destino("001", "x"), destino("002", "Y")]).is_ok());
        for destinos in [
            vec![destino("1", "X"), destino("002", "Y")],
            vec![destino("002", "X"), destino("001", "Y")],
            vec![destino("001", "X")],
        ] {
            assert!(conferir_membros(&membros, &destinos).is_err());
        }
    }

    #[test]
    fn grupo_vazio_ou_sem_sigla_nao_define_destinos() {
        assert!(siglas_do_grupo(&grupo(&[])).is_err());
        assert!(siglas_do_grupo(&grupo(&[("001", "Homônimo")])).is_err());
        for id in ["", " 004", "004 ", "0\t04"] {
            assert!(id_de_grupo(id).is_err());
        }
    }
}
