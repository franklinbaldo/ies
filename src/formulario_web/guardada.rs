//! Envio para o `action` assinado que uma tela da **mesma sessão** já
//! publicou e o índice local guardou literal (ADR 0003), sem o HTML do
//! formulário. Só serve a operações enviadas por script, sem ocultos
//! exigidos nem botão: o corpo é exatamente o dos campos do usuário.
//! O corpo é preservado como bytes, mantendo a codificação da tela original.
use super::leitura::{UrlHttps, conferir_consulta};
use super::{
    CodificacaoDaTela, EfeitoAvaliado, EnvioDoFormulario, ErroSubmissaoFormulario,
    OperacaoDeFormulario, SubmissaoDerivada, codificar_corpo,
};
use crate::instalacao::Instalacao;
use crate::transporte::FalhaTransporte;
use serde::{Deserialize, Serialize};

/// POST já derivado de um formulário servido. Guardado apenas no índice
/// local privado, sem HTML das linhas de resultado.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SubmissaoGuardada {
    url: String,
    referer: String,
    corpo: Vec<u8>,
}

impl std::fmt::Debug for SubmissaoGuardada {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SubmissaoGuardada")
            .field("corpo_bytes", &self.corpo.len())
            .finish_non_exhaustive()
    }
}

impl SubmissaoGuardada {
    pub(crate) fn guardar(submissao: &SubmissaoDerivada) -> Result<Self, ErroSubmissaoFormulario> {
        Ok(Self {
            url: submissao.url.clone(),
            referer: submissao.referer.clone(),
            corpo: submissao.corpo.clone(),
        })
    }

    /// Revalida destino, ação e nomes antes de reutilizar os campos locais.
    pub(crate) fn restaurar_paginacao(
        &self,
        operacao: &OperacaoDeFormulario,
        instalacao: &Instalacao,
        inicio: u64,
    ) -> Result<SubmissaoDerivada, ErroSubmissaoFormulario> {
        if self.corpo.len() > crate::MAX_HTML_BYTES {
            return Err(ErroSubmissaoFormulario::Transporte(
                FalhaTransporte::RespostaExcessiva,
            ));
        }
        let destino = UrlHttps::interpretar(&self.url)
            .ok_or(ErroSubmissaoFormulario::AcaoDoFormularioNaoEhUrlHttps)?;
        if !instalacao.autoriza_controlador(destino.host, destino.caminho) {
            return Err(ErroSubmissaoFormulario::AcaoDoFormularioForaDaInstalacao);
        }
        conferir_consulta(destino.consulta.unwrap_or_default(), operacao.acao)?;
        let servida = UrlHttps::interpretar(&self.referer).ok_or(
            ErroSubmissaoFormulario::Transporte(FalhaTransporte::UrlInvalida),
        )?;
        if !instalacao.autoriza_controlador(servida.host, servida.caminho) {
            return Err(ErroSubmissaoFormulario::Transporte(
                FalhaTransporte::OrigemNaoAutorizada,
            ));
        }

        let campos: Vec<(String, String)> = form_urlencoded::parse(&self.corpo)
            .map(|(nome, valor)| (nome.into_owned(), valor.into_owned()))
            .collect();
        let permitido = |nome: &str| {
            operacao.campos_ocultos_exigidos.contains(&nome)
                || operacao.campos_ocultos_reescritos.contains(&nome)
                || operacao.campos_usuario.iter().any(|permitido| {
                    *permitido == nome
                        || permitido
                            .strip_suffix('*')
                            .is_some_and(|prefixo| nome.starts_with(prefixo))
                })
        };
        if campos.is_empty() || campos.iter().any(|(nome, _)| !permitido(nome)) {
            return Err(ErroSubmissaoFormulario::FormularioAusenteNaTela);
        }
        for nome in operacao.campos_ocultos_exigidos {
            if campos.iter().filter(|(servido, _)| servido == nome).count() != 1 {
                return Err(ErroSubmissaoFormulario::FormularioAusenteNaTela);
            }
        }
        let inicios: Vec<_> = campos
            .iter()
            .filter(|(nome, _)| nome == "hdnInicio")
            .map(|(_, valor)| valor.as_str())
            .collect();
        let inicio_texto = inicio.to_string();
        if inicios.as_slice() != [inicio_texto.as_str()] {
            return Err(ErroSubmissaoFormulario::FormularioAusenteNaTela);
        }
        let multiplicos = [
            "selOrgaoPesquisa[]",
            "selTipoProcedimentoPesquisa",
            "selSeriePesquisa",
        ];
        for (indice, (nome, _)) in campos.iter().enumerate() {
            if !multiplicos.contains(&nome.as_str())
                && campos
                    .iter()
                    .take(indice)
                    .any(|(anterior, _)| anterior == nome)
            {
                return Err(ErroSubmissaoFormulario::FormularioAusenteNaTela);
            }
        }
        let corpo = self.corpo.clone();
        Ok(SubmissaoDerivada {
            url: self.url.clone(),
            host: destino.host.to_owned(),
            caminho: destino.caminho.to_owned(),
            acao: crate::acao_do_sei::AcaoDaSubmissao::Controlador(operacao.acao),
            referer: self.referer.clone(),
            nomes: campos.into_iter().map(|(nome, _)| nome).collect(),
            corpo,
            efeito: operacao.efeito,
            resultado: operacao.resultado,
        })
    }
}

/// Deriva o POST para `url_guardada` com `campos` na ordem dada.
/// `referer` é a tela da sessão que publica o formulário (o Controle).
pub(crate) fn derivar_submissao_guardada(
    operacao: &OperacaoDeFormulario,
    instalacao: &Instalacao,
    url_guardada: &str,
    referer: &str,
    campos: &[(&str, &str)],
) -> Result<SubmissaoDerivada, ErroSubmissaoFormulario> {
    if operacao.efeito == EfeitoAvaliado::Desconhecido {
        return Err(ErroSubmissaoFormulario::EfeitoDaOperacaoNaoAvaliado);
    }
    // Sem o formulário não há ocultos nem botão para reproduzir.
    if operacao.envio != EnvioDoFormulario::SubmitPorScript
        || !operacao.campos_ocultos_exigidos.is_empty()
        || !operacao.campos_ocultos_reescritos.is_empty()
    {
        return Err(ErroSubmissaoFormulario::FormularioAusenteNaTela);
    }
    let alvo = UrlHttps::interpretar(url_guardada)
        .ok_or(ErroSubmissaoFormulario::AcaoDoFormularioNaoEhUrlHttps)?;
    if !instalacao.autoriza_controlador(alvo.host, alvo.caminho) {
        return Err(ErroSubmissaoFormulario::AcaoDoFormularioForaDaInstalacao);
    }
    conferir_consulta(alvo.consulta.unwrap_or_default(), operacao.acao)?;
    let servida = UrlHttps::interpretar(referer).ok_or(ErroSubmissaoFormulario::Transporte(
        FalhaTransporte::UrlInvalida,
    ))?;
    if !instalacao.autoriza_controlador(servida.host, servida.caminho) {
        return Err(ErroSubmissaoFormulario::Transporte(
            FalhaTransporte::OrigemNaoAutorizada,
        ));
    }
    for (i, (nome, valor)) in campos.iter().enumerate() {
        let campo = (*nome).to_owned();
        if !operacao.campos_usuario.contains(nome) {
            return Err(ErroSubmissaoFormulario::CampoForaDaListaDaOperacao { campo });
        }
        if campos.iter().take(i).any(|(anterior, _)| anterior == nome) {
            return Err(ErroSubmissaoFormulario::CampoInformadoMaisDeUmaVez { campo });
        }
        if !valor.bytes().all(|b| (32..=126).contains(&b)) {
            return Err(ErroSubmissaoFormulario::ValorNaoRepresentavelNaCodificacao { campo });
        }
    }
    let corpo = codificar_corpo(campos, CodificacaoDaTela::Utf8)?;
    Ok(SubmissaoDerivada {
        url: url_guardada.to_owned(),
        host: alvo.host.to_owned(),
        caminho: alvo.caminho.to_owned(),
        acao: crate::acao_do_sei::AcaoDaSubmissao::Controlador(operacao.acao),
        referer: referer.to_owned(),
        nomes: campos.iter().map(|(n, _)| (*n).to_owned()).collect(),
        corpo: corpo.into_bytes(),
        efeito: operacao.efeito,
        resultado: operacao.resultado,
    })
}

#[cfg(test)]
#[path = "tests_guardada.rs"]
mod tests;
