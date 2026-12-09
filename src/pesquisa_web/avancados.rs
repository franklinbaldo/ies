//! Opções compartilhadas da pesquisa de processos e documentos.
use super::filtros::{ErroFiltro, texto_da_cli};
use clap::{Args, ValueEnum};

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum, serde::Serialize, serde::Deserialize)]
pub(crate) enum TipoDeData {
    Inclusao,
    Geracao,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum, serde::Serialize, serde::Deserialize)]
pub(crate) enum PapelDoContato {
    Interessado,
    Remetente,
    Destinatario,
}

impl PapelDoContato {
    pub(super) const TODOS: [Self; 3] = [Self::Interessado, Self::Remetente, Self::Destinatario];

    pub(super) fn campo(self) -> &'static str {
        match self {
            Self::Interessado => "chkSinInteressado",
            Self::Remetente => "chkSinRemetente",
            Self::Destinatario => "chkSinDestinatario",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct ValorDaPesquisa {
    pub(super) exibido: String,
    centavos: u64,
}

fn valor_da_cli(valor: &str) -> Result<ValorDaPesquisa, &'static str> {
    let invalido = "Informe um valor no formato 1234,56 ou 1.234,56";
    let (inteiro, fracao) = valor.split_once(',').ok_or(invalido)?;
    if fracao.len() != 2 || !fracao.bytes().all(|b| b.is_ascii_digit()) {
        return Err(invalido);
    }
    let mut grupos = inteiro.split('.');
    let primeiro = grupos.next().filter(|s| !s.is_empty()).ok_or(invalido)?;
    let agrupado = inteiro.contains('.');
    if (agrupado && primeiro.len() > 3)
        || !primeiro.bytes().all(|b| b.is_ascii_digit())
        || !grupos.all(|s| s.len() == 3 && s.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(invalido);
    }
    let inteiro: u64 = inteiro.replace('.', "").parse().map_err(|_| invalido)?;
    let fracao: u64 = fracao.parse().map_err(|_| invalido)?;
    let centavos = inteiro
        .checked_mul(100)
        .and_then(|r| r.checked_add(fracao))
        .filter(|valor| *valor < 1_000_000_000_000_000)
        .ok_or(invalido)?;
    Ok(ValorDaPesquisa {
        exibido: valor.to_owned(),
        centavos,
    })
}

#[derive(Args, Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct OpcoesAvancadas {
    /// Nome exato ou ID oferecido na lista de órgãos geradores (repetível).
    #[arg(long, value_name = "ORGAO", value_parser = texto_da_cli)]
    pub(super) orgao_gerador: Vec<String>,
    /// Restringe a pesquisa aos órgãos geradores selecionados.
    #[arg(long)]
    pub(super) restringir_orgao: bool,
    /// Pesquisa também nas tramitações.
    #[arg(long)]
    pub(super) em_tramitacoes: bool,
    /// Unidade geradora oferecida pelo autocomplete da pesquisa.
    #[arg(long, value_name = "UNIDADE", value_parser = texto_da_cli)]
    pub(super) unidade_geradora: Option<String>,
    /// Assinante oferecido pelo autocomplete da pesquisa.
    #[arg(long, value_name = "PESSOA", value_parser = texto_da_cli)]
    pub(super) assinante: Option<String>,
    /// Contato oferecido pelo autocomplete da pesquisa.
    #[arg(long, value_name = "PESSOA", value_parser = texto_da_cli)]
    pub(super) contato: Option<String>,
    /// Papel do contato (repetível). Ao omitir, pesquisa nos três papéis.
    #[arg(long, value_enum, requires = "contato")]
    pub(super) papel_contato: Vec<PapelDoContato>,
    /// Usuário gerador oferecido pelo autocomplete (até três, na ordem).
    #[arg(long, value_name = "USUARIO", value_parser = texto_da_cli)]
    pub(super) gerador: Vec<String>,
    /// Usa a data de inclusão no SEI ou a data do processo/documento.
    #[arg(long, value_enum)]
    pub(super) tipo_data: Option<TipoDeData>,
    /// Valor inicial no formato 1234,56.
    #[arg(long, value_name = "VALOR", value_parser = valor_da_cli)]
    pub(super) valor_minimo: Option<ValorDaPesquisa>,
    /// Valor final no formato 1234,56.
    #[arg(long, value_name = "VALOR", value_parser = valor_da_cli, requires = "valor_minimo")]
    pub(super) valor_maximo: Option<ValorDaPesquisa>,
}

impl OpcoesAvancadas {
    pub(super) fn tem_criterio(&self) -> bool {
        !self.orgao_gerador.is_empty()
            || self.unidade_geradora.is_some()
            || self.assinante.is_some()
            || self.contato.is_some()
            || !self.gerador.is_empty()
            || self.valor_minimo.is_some()
    }

    pub(crate) fn conferir(&self) {
        use crate::uso_invalido::{UsoInvalido, recusar};
        if self.gerador.len() > 3 {
            recusar(UsoInvalido::MaisDeTresGeradoresNaPesquisa);
        }
        if let (Some(minimo), Some(maximo)) = (&self.valor_minimo, &self.valor_maximo)
            && minimo.centavos > maximo.centavos
        {
            recusar(UsoInvalido::FaixaDeValoresDaPesquisaInvertida);
        }
    }

    pub(super) fn pede_campo_documental(&self) -> bool {
        self.assinante.is_some() || self.valor_minimo.is_some() || self.valor_maximo.is_some()
    }

    pub(super) fn campos(
        &self,
        tags: &[crate::tela_html::Elemento<'_>],
    ) -> Result<Vec<(&'static str, String)>, ErroFiltro> {
        let mut campos = Vec::new();
        for (ativo, nome) in [
            (self.restringir_orgao, "chkSinRestringirOrgao"),
            (self.em_tramitacoes, "chkSinTramitacao"),
        ] {
            if ativo {
                campos.push((nome, super::filtros::valor_da_caixa(tags, nome)?));
            }
        }
        if let Some(tipo) = self.tipo_data {
            let valor = match tipo {
                TipoDeData::Inclusao => "I",
                TipoDeData::Geracao => "G",
            };
            campos.push((
                "selData",
                super::filtros::opcao_por_valor(tags, "selData", valor)?,
            ));
        }
        for (valor, nome) in [
            (&self.valor_minimo, "txtDinValorInicio"),
            (&self.valor_maximo, "txtDinValorFim"),
        ] {
            if let Some(valor) = valor {
                let campo = super::filtros::campo_de_texto(tags, nome)?;
                if campo.atributo("onkeydown")
                    != Some("return infraMascaraDinheiro(this, event, 2, 15)")
                {
                    return Err(ErroFiltro::CriterioNaoOferecidoPelaTela);
                }
                campos.push((nome, valor.exibido.clone()));
            }
        }
        Ok(campos)
    }
}
