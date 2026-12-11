//! Compara catálogos completos da mesma unidade após uma tentativa de criação.
use anyhow::ensure;
use std::collections::HashMap;

pub(crate) struct Linha<'a> {
    id: &'a str,
    nome: &'a str,
    descricao: &'a str,
}

impl<'a> Linha<'a> {
    pub(crate) fn nova(id: &'a str, nome: &'a str, descricao: &'a str) -> Self {
        Self {
            id,
            nome,
            descricao,
        }
    }
}

pub(crate) fn candidato<'a, 'b>(
    antes: impl Iterator<Item = Linha<'b>>,
    depois: impl Iterator<Item = Linha<'a>>,
    nome: &str,
    descricao: &str,
) -> anyhow::Result<Option<&'a str>> {
    let mut anteriores: HashMap<_, _> = antes
        .map(|linha| (linha.id, (linha.nome, linha.descricao)))
        .collect();
    let mut candidato = None;
    for linha in depois {
        if let Some(anterior) = anteriores.remove(linha.id) {
            ensure!(
                anterior == (linha.nome, linha.descricao),
                "O catálogo relido mudou um item anterior"
            );
        } else {
            ensure!(
                candidato.is_none() && (linha.nome, linha.descricao) == (nome, descricao),
                "O catálogo relido não contém um único candidato compatível"
            );
            candidato = Some(linha.id);
        }
    }
    ensure!(
        anteriores.is_empty(),
        "O catálogo relido perdeu um item anterior"
    );
    Ok(candidato)
}

pub(crate) fn observacao(releitura: anyhow::Result<Option<String>>, alvo: Option<&str>) -> String {
    if alvo.is_some() {
        return crate::catalogo_releitura::verificacao(&releitura.map(|_| ()));
    }
    crate::catalogo_releitura::descrever(&releitura, |candidato| match candidato {
        Some(id) => format!("candidato {id}"),
        None => "catálogo sem novo item".to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exige_um_novo_item_compativel_e_preserva_os_anteriores() {
        let antes = || [Linha::nova("007", "anterior", "descrição anterior")].into_iter();
        let comparar = |depois: Vec<_>| candidato(antes(), depois.into_iter(), "novo", "descrição");
        assert_eq!(comparar(antes().collect()).unwrap(), None);
        let mut unica: Vec<_> = antes().collect();
        unica.push(Linha::nova("008", "novo", "descrição"));
        assert_eq!(comparar(unica).unwrap(), Some("008"));
        let mut duas: Vec<_> = antes().collect();
        duas.extend([
            Linha::nova("008", "novo", "descrição"),
            Linha::nova("009", "novo", "descrição"),
        ]);
        assert!(comparar(duas).is_err());
        assert!(comparar(vec![Linha::nova("008", "novo", "descrição")]).is_err());
        assert!(comparar(vec![Linha::nova("007", "anterior", "mudou")]).is_err());
    }
}
