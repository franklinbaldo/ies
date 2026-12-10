//! Observação oportunista de unidade ativa; falha do índice não falha o GET.
use super::IndiceLocal;
use crate::instalacao::Instalacao;
use iesei::observacao::{UnidadeExibida, VisaoDoControle};

impl IndiceLocal {
    pub(crate) fn unidade_observada(
        &self,
        instalacao: &Instalacao,
        contexto: &str,
    ) -> Option<String> {
        self.consultar(None, |banco, _| {
            match iesei::sqlite::consultar_unidade(banco, instalacao, contexto) {
                Ok(observada) => Ok(observada.map(|valor| valor.unidade.as_str().to_owned())),
                Err(iesei::sqlite::FalhaDeLeitura::Sqlite(erro)) => Err(erro),
                Err(_) => Ok(None),
            }
        })
    }

    pub(crate) fn registrar_unidade_observada(
        &self,
        instalacao: &Instalacao,
        contexto: &str,
        unidade: &UnidadeExibida,
        visao: VisaoDoControle,
    ) {
        self.executar((), |banco, agora| {
            iesei::sqlite::registrar_unidade(banco, instalacao, contexto, unidade, visao, agora)
        });
    }
}
