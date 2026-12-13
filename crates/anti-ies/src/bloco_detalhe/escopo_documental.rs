//! Autoridade e identidade documental compartilhadas pelas ações de bloco.
use iesei::bloco_detalhe::{Detalhe, Item};
use iesei::blocos::Tipo;
use iesei::{banco_cassettes, documento_versoes, instalacao::Instalacao};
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
    pub(super) fn tipo_gerado_na_geradora(&self) -> Option<(Tipo, String)> {
        if self.instalacao.url_base() != ORIGEM {
            return None;
        }
        let controle = banco_cassettes::ler(self.banco, self.instalacao, self.cenario).ok()??;
        let mut stmt = self
            .banco
            .prepare(
                "SELECT l.tipo, l.estado, g.unidade
                 FROM sim_bloco_linha l
                 LEFT JOIN sim_bloco_geradora_sintetica g USING (origem,cenario,tipo,numero)
                 WHERE l.origem=?1 AND l.cenario=?2 AND l.numero=?3",
            )
            .ok()?;
        let rows = stmt
            .query_map(params![ORIGEM, self.cenario, self.bloco], |linha| {
                Ok((
                    linha.get::<_, String>(0)?,
                    linha.get::<_, String>(1)?,
                    linha.get::<_, Option<String>>(2)?,
                ))
            })
            .ok()?
            .collect::<Result<Vec<_>, _>>()
            .ok()?;
        let [(tipo_str, estado, geradora)] = rows.as_slice() else {
            return None;
        };
        if estado != "Gerado" {
            return None;
        }
        let unidade = controle.unidade.as_str();
        match tipo_str.as_str() {
            "assinatura" if geradora.as_deref() == Some(unidade) => {
                Some((Tipo::Assinatura, unidade.to_owned()))
            }
            "interno" => Some((Tipo::Interno, unidade.to_owned())),
            "reuniao" => Some((Tipo::Reuniao, unidade.to_owned())),
            _ => None,
        }
    }

    pub(super) fn gerado_na_geradora(&self) -> Option<String> {
        self.tipo_gerado_na_geradora().map(|(_, u)| u)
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
        if item.documento.is_some() {
            return None;
        }
        let mut stmt = self
            .banco
            .prepare(
                "SELECT id_procedimento FROM sim_processo
                 WHERE origem=?1 AND cenario=?2 AND nup=?3",
            )
            .ok()?;
        let ids = stmt
            .query_map(params![ORIGEM, self.cenario, item.processo], |r| {
                r.get::<_, String>(0)
            })
            .ok()?
            .collect::<Result<Vec<_>, _>>()
            .ok()?;
        let [id] = ids.as_slice() else {
            return None;
        };
        decimal(id).then(|| id.clone())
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
        let mut itens = detalhe
            .itens
            .iter()
            .filter(|i| self.processo_do_item(i).as_deref() == Some(id));
        let item = itens.next()?;
        itens.next().is_none().then_some(item)
    }

    pub(super) fn ids_das_linhas(&self, detalhe: &Detalhe) -> Vec<Option<String>> {
        detalhe
            .itens
            .iter()
            .map(|item| match detalhe.tipo {
                Tipo::Assinatura => {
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
                }
                Tipo::Interno | Tipo::Reuniao => {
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
                }
            })
            .collect()
    }
}

pub(super) fn detalhe_integral(detalhe: &Detalhe) -> bool {
    detalhe.total == detalhe.itens.len()
}

pub(super) fn decimal(valor: &str) -> bool {
    !valor.is_empty() && valor.bytes().all(|b| b.is_ascii_digit())
}
