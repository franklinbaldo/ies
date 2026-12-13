//! Validação de alterações parciais, conferência de catálogo e recibo de alteração.
use super::super::consulta::{Contato, ler_detalhes, limpo};
use super::super::criacao::{contato, contatos_iguais, formatar_contatos};
use super::super::exclusao::Pagina;
use super::super::{Grupo, web};
use super::Alteracao;
use crate::transporte::decodificar_resposta;
use crate::visao_do_controle::EnvioDoControle;
use anyhow::{Context, ensure};
use serde::Serialize;

pub(super) const ALTERACAO_INCERTA: &str =
    "Alteração do grupo de contatos não confirmada. Consulte o grupo antes de repetir";

pub(super) fn conferir_catalogo_editado(
    antes: &[Grupo],
    depois: &[Grupo],
    id: &str,
    nome_esperado: &str,
) -> anyhow::Result<()> {
    ensure!(
        antes.len() == depois.len()
            && antes.iter().all(|a| {
                let esperado = if a.id == id {
                    limpo(nome_esperado)
                } else {
                    a.nome.clone()
                };
                depois.iter().any(|d| d.id == a.id && d.nome == esperado)
            }),
        "AlteracaoMudouOIdOuOsNomesDoCatalogo"
    );
    Ok(())
}

pub(super) fn encontrar_grupo<'a>(pagina: &'a Pagina, id: &str) -> anyhow::Result<&'a Grupo> {
    pagina
        .grupos
        .iter()
        .find(|g| g.id == id)
        .context("Grupo de contatos não encontrado")
}

pub(super) fn detalhes(
    pagina: &Pagina,
    grupo: &Grupo,
    contexto: &web::Contexto<'_>,
    cookie: &str,
    envio: &mut impl EnvioDoControle,
) -> anyhow::Result<super::super::consulta::Detalhes> {
    ensure!(
        web::Contexto::do_controle(&pagina.instalacao, &grupo.consulta).as_ref() == Some(contexto),
        "ConsultaDoGrupoEmOutraUnidade"
    );
    let html = decodificar_resposta(envio.get(&grupo.consulta, cookie)?)?;
    ler_detalhes(&html, &pagina.unidade, grupo)
}

pub(super) fn aplicar_remocoes(
    atuais: &[Contato],
    remover: &[String],
) -> anyhow::Result<Vec<Contato>> {
    let mut restantes = atuais.to_vec();
    for pedido in remover {
        let alvo = pedido.trim();
        let mut indices = restantes
            .iter()
            .enumerate()
            .filter(|(_, m)| m.id == alvo || contato::nome_corresponde(&m.nome, alvo))
            .map(|(i, _)| i);
        let Some(pos) = indices.next() else {
            anyhow::bail!("Contato não encontrado no grupo: {pedido:?}");
        };
        ensure!(
            indices.next().is_none(),
            "Mais de um contato no grupo corresponde a {pedido:?}"
        );
        restantes.remove(pos);
    }
    Ok(restantes)
}

pub(super) fn validar_pedidos_nao_vazios(pedidos: &[String]) -> anyhow::Result<()> {
    ensure!(
        pedidos.iter().all(|p| !p.trim().is_empty()),
        "Informe o nome completo do contato"
    );
    Ok(())
}

pub(super) fn conferir_mudanca_minima(
    anterior: &super::super::consulta::Detalhes,
    nome_destino: &str,
    descricao_destino: &str,
    contatos: &[Contato],
) -> anyhow::Result<()> {
    ensure!(
        !contatos.is_empty(),
        "O grupo de contatos precisa manter ao menos um contato"
    );
    ensure!(
        limpo(nome_destino) != anterior.nome
            || limpo(descricao_destino) != anterior.descricao
            || !contatos_iguais(&anterior.contatos, contatos),
        "Nenhuma alteração efetiva informada em relação ao estado atual do grupo"
    );
    Ok(())
}

#[derive(Debug)]
pub(super) struct AlteracaoRelida {
    pub(super) nome_confere: bool,
    pub(super) descricao_confere: bool,
    pub(super) contatos_conferem: bool,
}

impl std::fmt::Display for AlteracaoRelida {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let conferir = |confere| if confere { "confere" } else { "diverge" };
        write!(
            f,
            "nome {}, descrição {}, contato {}",
            conferir(self.nome_confere),
            conferir(self.descricao_confere),
            conferir(self.contatos_conferem)
        )
    }
}

fn descrever_alteracao(releitura: &anyhow::Result<AlteracaoRelida>) -> String {
    crate::catalogo_releitura::descrever(releitura, ToString::to_string)
}

#[derive(Debug, thiserror::Error)]
#[error("{ALTERACAO_INCERTA}. Releitura: {}", descrever_alteracao(.releitura))]
pub(super) struct AlteracaoSemAceite {
    #[source]
    pub(super) causa_do_envio: anyhow::Error,
    pub(super) releitura: anyhow::Result<AlteracaoRelida>,
}

#[derive(Serialize)]
pub(super) struct Resultado<'a> {
    pub(super) unidade: String,
    pub(super) id_grupo: &'a str,
    pub(super) nome_anterior: String,
    pub(super) nome: String,
    pub(super) descricao_anterior: String,
    pub(super) descricao: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) contato_anterior: Option<Contato>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) contato: Option<Contato>,
    pub(super) contatos_anteriores: Vec<Contato>,
    pub(super) contatos: Vec<Contato>,
    pub(super) confirmado: bool,
    pub(super) requisicoes: usize,
}

pub(super) fn imprimir(cli: &crate::Cli, recibo: &Resultado<'_>) -> anyhow::Result<()> {
    if cli.json {
        println!("{}", serde_json::to_string(recibo)?);
    } else {
        let etapa = if recibo.confirmado {
            "Alteração confirmada"
        } else {
            "Prévia de alteração"
        };
        println!(
            "{etapa} do grupo {} ({:?} → {:?}) na unidade {:?}.\nDescrição: {:?} → {:?}\nContatos: {} → {}",
            recibo.id_grupo,
            recibo.nome_anterior,
            recibo.nome,
            recibo.unidade,
            recibo.descricao_anterior,
            recibo.descricao,
            formatar_contatos(&recibo.contatos_anteriores),
            formatar_contatos(&recibo.contatos)
        );
    }
    Ok(())
}

pub(super) fn destino_texto(
    alteracao: &Alteracao,
    anterior: &super::super::consulta::Detalhes,
) -> (String, String) {
    let nome_destino = alteracao
        .nome
        .as_deref()
        .unwrap_or(&anterior.nome)
        .to_owned();
    let descricao_destino = alteracao
        .descricao
        .as_deref()
        .unwrap_or(&anterior.descricao)
        .to_owned();
    (nome_destino, descricao_destino)
}
