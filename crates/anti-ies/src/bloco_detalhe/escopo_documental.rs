//! Autoridade e identidade documental compartilhadas pelas ações de bloco.
use iesei::bloco_detalhe::{Detalhe, Item};
use iesei::blocos::Tipo;
use iesei::{banco_cassettes, documento_versoes, instalacao::Instalacao, processos};
use rusqlite::{Connection, params};

pub(super) const ORIGEM: &str = "https://sei.test/sei";
pub(super) const LISTA: &str = "rel_bloco_protocolo_listar";
pub(super) const SISTEMA: &str = "100000100";
pub(super) const UNIDADE: &str = "110000001";

pub(super) struct Escopo<'a> {
    pub banco: &'a Connection,
    pub instalacao: &'a Instalacao,
    pub cenario: &'a str,
    pub bloco: &'a str,
}

impl Escopo<'_> {
    pub(super) fn gerado_na_geradora(&self) -> Option<String> {
        if self.instalacao.url_base() != ORIGEM {
            return None;
        }
        let controle = banco_cassettes::ler(self.banco, self.instalacao, self.cenario).ok()??;
        let (linhas, elegiveis): (i64, i64) = self.banco.query_row(
            "SELECT count(*), count(CASE WHEN l.tipo='assinatura' AND l.estado='Gerado' AND g.unidade=?4 THEN 1 END)
             FROM sim_bloco_linha l LEFT JOIN sim_bloco_geradora_sintetica g
               USING (origem,cenario,tipo,numero)
             WHERE l.origem=?1 AND l.cenario=?2 AND l.numero=?3",
            params![ORIGEM, self.cenario, self.bloco, controle.unidade.as_str()],
            |linha| Ok((linha.get(0)?, linha.get(1)?)),
        ).ok()?;
        ((linhas, elegiveis) == (1, 1)).then(|| controle.unidade.as_str().to_owned())
    }

    pub(super) fn processo_gerado_na_geradora(&self, tipo: Tipo) -> Option<String> {
        if self.instalacao.url_base() != ORIGEM || !matches!(tipo, Tipo::Interno | Tipo::Reuniao) {
            return None;
        }
        let controle = banco_cassettes::ler(self.banco, self.instalacao, self.cenario).ok()??;
        let (linhas, elegiveis): (i64, i64) = self
            .banco
            .query_row(
                "SELECT count(*), count(CASE WHEN tipo=?4 AND estado='Gerado' THEN 1 END)
                 FROM sim_bloco_linha
                 WHERE origem=?1 AND cenario=?2 AND numero=?3",
                params![ORIGEM, self.cenario, self.bloco, tipo.nome()],
                |linha| Ok((linha.get(0)?, linha.get(1)?)),
            )
            .ok()?;
        ((linhas, elegiveis) == (1, 1)).then(|| controle.unidade.as_str().to_owned())
    }

    fn documento_do_item(&self, item: &Item) -> Option<String> {
        let numero = item.documento.as_deref().filter(|v| decimal(v))?;
        let ids =
            documento_versoes::ids_por_numero(self.banco, self.instalacao, self.cenario, numero)
                .ok()?;
        let [id] = ids.as_slice() else { return None };
        let documento =
            documento_versoes::ler(self.banco, self.instalacao, self.cenario, id).ok()??;
        (decimal(&documento.id_documento)
            && documento.numero_processo == item.processo
            && item.tipo.as_deref() == Some(documento.tipo.as_str()))
        .then_some(documento.id_documento)
    }

    fn processo_do_item(&self, item: &Item) -> Option<String> {
        let ids = processos::ids_por_nup(self.banco, self.instalacao, self.cenario, &item.processo)
            .ok()?;
        let [id] = ids.as_slice() else { return None };
        let processo = processos::ler(self.banco, self.instalacao, self.cenario, id).ok()??;
        (decimal(&processo.id) && processo.numero == item.processo).then_some(processo.id)
    }

    pub(super) fn alvo<'d>(&self, detalhe: &'d Detalhe, id: &str) -> Option<&'d Item> {
        let doc = documento_versoes::ler(self.banco, self.instalacao, self.cenario, id).ok()??;
        let mut itens = detalhe
            .itens
            .iter()
            .filter(|i| i.documento.as_deref() == Some(doc.numero.as_str()));
        let item = itens.next()?;
        (itens.next().is_none() && self.documento_do_item(item).as_deref() == Some(id))
            .then_some(item)
    }

    pub(super) fn alvo_processual<'d>(&self, detalhe: &'d Detalhe, id: &str) -> Option<&'d Item> {
        let proc = processos::ler(self.banco, self.instalacao, self.cenario, id).ok()??;
        let mut itens = detalhe.itens.iter().filter(|i| i.processo == proc.numero);
        let item = itens.next()?;
        (itens.next().is_none() && self.processo_do_item(item).as_deref() == Some(id))
            .then_some(item)
    }

    pub(super) fn ids_das_linhas(&self, detalhe: &Detalhe) -> Vec<Option<String>> {
        detalhe
            .itens
            .iter()
            .map(|item| {
                let numero = item.documento.as_deref()?;
                if detalhe
                    .itens
                    .iter()
                    .filter(|outro| outro.documento.as_deref() == Some(numero))
                    .count()
                    != 1
                {
                    return None;
                }
                self.documento_do_item(item)
            })
            .collect()
    }

    pub(super) fn ids_dos_processos(&self, detalhe: &Detalhe) -> Vec<Option<String>> {
        detalhe
            .itens
            .iter()
            .map(|item| {
                if detalhe
                    .itens
                    .iter()
                    .filter(|outro| outro.processo == item.processo)
                    .count()
                    != 1
                {
                    return None;
                }
                self.processo_do_item(item)
            })
            .collect()
    }
}

pub(super) fn detalhe_integral(detalhe: &Detalhe) -> bool {
    detalhe.tipo == Tipo::Assinatura && detalhe.total == detalhe.itens.len()
}

pub(super) fn decimal(valor: &str) -> bool {
    !valor.is_empty() && valor.bytes().all(|b| b.is_ascii_digit())
}
