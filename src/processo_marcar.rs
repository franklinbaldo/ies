//! Decisão tipada de `ies processo marcar` (#255).
//! O módulo trabalha apenas com os marcadores que a tela Web efetivamente publicou.
//! Não executa escrita remota nem presume catálogo ausente na tela.
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo;
use crate::arvore_processo::{EnderecoDaArvore, ler_link_dos_marcadores};
use crate::colheita_do_controle::compativel_com_unidade;
use crate::consulta_do_controlador::id_decimal;
use crate::formulario_web::{CampoDeTexto, ErroSubmissaoFormulario, RespostaDoEnvio};
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::marcadores_processo::{EnderecoDosMarcadores, MarcadoresLidos, TelaDosMarcadores};
use crate::processo_concluir::escrita::Contador;
use crate::processo_obter::{
    EnvioDoProcesso, ErroProcessoObter, Marcadores, PedidoDoProcesso, SessaoDoProcesso,
    obter_processo, reler_html_da_arvore_publicada,
};
use crate::transporte::decodificar_resposta;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Rotulo {
    pub(crate) id: String,
    pub(crate) nome: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Operacao {
    Atribuir,
    Retirar,
}

impl Operacao {
    pub(crate) const fn como_texto(self) -> &'static str {
        match self {
            Self::Atribuir => "atribuir",
            Self::Retirar => "retirar",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Decisao {
    NadaAFazer,
    /// Atribuição ausente da árvore: a prévia depende do catálogo da unidade.
    PreviaDeAtribuicao,
    PreviaDeRetirada,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum ErroMarcar {
    RotuloSemSeparador,
    IdDoMarcadorNaoDecimal,
    NomeDoMarcadorVazio,
    NomeDoMarcadorComControle,
    TextoDoMarcadorLongo,
    ListaDeMarcadoresParcial,
    RotuloDiferenteDoMarcadorLido,
    RemocaoSemFormularioObservado,
    MarcadoresNaoLidos,
    UnidadeDaSessaoNaoPublicada,
    /// A releitura abriu outro processo ou outra unidade.
    ReleituraDeOutroProcessoOuUnidade,
    /// O botão `btnAdicionar` (ou o redirecionamento) não publica o destino do cadastro.
    DestinoDoCadastroAusente,
    /// O endereço do cadastro não é um endereço reconhecido da instalação.
    EnderecoDoCadastroNaoReconhecido,
    /// O endereço do cadastro pertence a outro processo.
    EnderecoDoCadastroDeOutroProcesso,
    /// A tela do cadastro não foi servida (redirecionada ou sessão encerrada).
    FormularioDeCadastroNaoLido,
    /// O MIME da tela não tem codificação suportada.
    CharsetDoFormularioNaoSuportado,
    /// O id do marcador não está no catálogo da unidade.
    OpcaoDoMarcadorNaoOferecida,
    /// O id existe no catálogo, mas o nome publicado é outro.
    NomeDoMarcadorDiferenteDoCatalogo,
    /// A barra da árvore não publicou o link de gerenciar marcadores.
    LinkDeMarcadoresNaoPublicado,
    /// A origem da sessão não é uma instalação reconhecida.
    OrigemNaoInterpretada,
    /// O formulário de gerenciamento não publica a ação de remoção do marcador.
    AcaoDeRemocaoAusente,
    /// A página de gerenciamento publica mais de uma ação de remoção.
    AcaoDeRemocaoAmbigua,
    /// A tela de gerenciamento não foi servida (redirecionada ou sessão encerrada).
    TelaDaRemocaoNaoLida,
}

/// Por que a releitura independente não provou o efeito do POST.
#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum ErroDaReleitura {
    /// O processo não pôde ser reaberto depois do POST.
    Processo(#[source] ErroProcessoObter),
    /// A releitura não traz a lista de marcadores que prova o efeito.
    Marcadores(ErroMarcar),
}
/// Falha depois de abrir o processo, com os pedidos já feitos.
#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum FalhaDaMarcacao {
    /// Recusa da tela ou dos dados; nenhum POST de escrita saiu.
    Recusada { causa: ErroMarcar, requisicoes: u8 },
    /// O transporte da retirada foi chamado e o efeito segue sem confirmação.
    RetiradaNaoConfirmada {
        requisicoes: u8,
        causa_envio: Option<ErroSubmissaoFormulario>,
        ausente_relido: Result<bool, ErroDaReleitura>,
    },
    /// O transporte da atribuição foi chamado e o efeito segue sem confirmação.
    AtribuicaoNaoConfirmada {
        requisicoes: u8,
        causa_envio: Option<ErroSubmissaoFormulario>,
        presente_relido: Result<bool, ErroDaReleitura>,
    },
    /// O SEI devolveu a recusa de validação; a releitura é mantida como
    /// evidência independente, mas nunca converte essa resposta em aceite.
    RecusadaPeloSei {
        causa: ErroSubmissaoFormulario,
        requisicoes: u8,
        efeito_relido: Result<bool, ErroDaReleitura>,
    },
}

fn falha_apos_releitura(
    operacao: Operacao,
    resposta: &Result<RespostaDoEnvio, ErroSubmissaoFormulario>,
    aceito: bool,
    requisicoes: u8,
    efeito_relido: Result<bool, ErroDaReleitura>,
) -> Option<FalhaDaMarcacao> {
    if let Err(causa @ ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(_)) = resposta {
        return Some(FalhaDaMarcacao::RecusadaPeloSei {
            causa: causa.clone(),
            requisicoes,
            efeito_relido,
        });
    }
    if aceito && matches!(&efeito_relido, Ok(true)) {
        return None;
    }
    let causa_envio = resposta.as_ref().err().cloned();
    Some(match operacao {
        Operacao::Atribuir => FalhaDaMarcacao::AtribuicaoNaoConfirmada {
            requisicoes,
            causa_envio,
            presente_relido: efeito_relido,
        },
        Operacao::Retirar => FalhaDaMarcacao::RetiradaNaoConfirmada {
            requisicoes,
            causa_envio,
            ausente_relido: efeito_relido,
        },
    })
}

pub(crate) fn recusa(causa: ErroMarcar, requisicoes: u8) -> anyhow::Error {
    FalhaDaMarcacao::Recusada { causa, requisicoes }.into()
}

pub(crate) fn interpretar_rotulo(texto: &str) -> Result<Rotulo, ErroMarcar> {
    let (id, nome) = texto
        .split_once('#')
        .ok_or(ErroMarcar::RotuloSemSeparador)?;
    if id.is_empty() || id.len() > 20 || !id.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ErroMarcar::IdDoMarcadorNaoDecimal);
    }
    if nome.trim().is_empty() {
        return Err(ErroMarcar::NomeDoMarcadorVazio);
    }
    if nome.chars().any(char::is_control) {
        return Err(ErroMarcar::NomeDoMarcadorComControle);
    }
    Ok(Rotulo {
        id: id.to_owned(),
        nome: nome.to_owned(),
    })
}

/// O textarea observado limita o texto a 250 caracteres.
/// A representabilidade depende do charset do formulário servido.
pub(crate) fn validar_texto(texto: &str) -> Result<(), ErroMarcar> {
    if texto.chars().count() > 250 {
        return Err(ErroMarcar::TextoDoMarcadorLongo);
    }
    Ok(())
}

/// A releitura mostra em `tdAndamentoMarcador<n>` o `txaTexto` enviado. A
/// célula vazia, que o leitor lê como `None`, é o que o SEI publica tanto
/// para o marcador sem texto quanto para o texto enviado vazio: na tela, os
/// dois são o mesmo fato.
pub(crate) fn texto_relido(lido: Option<&str>, enviado: CampoDeTexto<'_>) -> bool {
    match (lido, enviado.enviado()) {
        (None, enviado) => enviado.is_empty(),
        (Some(lido), enviado) => lido == enviado,
    }
}

/// `--texto`: o clap recusa o longo (saída 2) antes da sessão.
pub(crate) fn texto_do_marcador(texto: &str) -> Result<String, ErroMarcar> {
    validar_texto(texto)?;
    Ok(texto.to_owned())
}

/// Só decide ausência se o número observado igualar o total declarado.
/// O id é a identidade da unidade; o nome protege contra reutilização.
pub(crate) fn decidir(
    lidos: &MarcadoresLidos,
    rotulo: &Rotulo,
    operacao: Operacao,
) -> Result<Decisao, ErroMarcar> {
    if lidos.itens.len() != lidos.total_declarado {
        return Err(ErroMarcar::ListaDeMarcadoresParcial);
    }
    let encontrado = lidos.itens.iter().find(|item| item.id == rotulo.id);
    if let Some(item) = encontrado {
        if item.nome != rotulo.nome {
            return Err(ErroMarcar::RotuloDiferenteDoMarcadorLido);
        }
        return match operacao {
            Operacao::Atribuir => Ok(Decisao::NadaAFazer),
            Operacao::Retirar => Ok(Decisao::PreviaDeRetirada),
        };
    }
    match operacao {
        Operacao::Retirar => Ok(Decisao::NadaAFazer),
        Operacao::Atribuir => Ok(Decisao::PreviaDeAtribuicao),
    }
}

/// Marcadores da releitura independente: prova só com a lista completa do
/// mesmo processo e da mesma unidade.
pub(crate) fn releitura_de_marcadores<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    indice: &IndiceLocal,
    pedido: &PedidoDoProcesso<'_>,
    rede: &mut Contador<'_, V>,
    processo: (&str, &str),
    oferta: Option<&EnderecoDosMarcadores>,
    arvore_validada: Option<&EnderecoDaArvore>,
) -> Result<MarcadoresLidos, ErroDaReleitura> {
    let (id, unidade) = processo;
    if let Some(oferta) = oferta
        && let Some(lidos) = ler_lista_publicada(sessao, pedido, rede, oferta, (id, unidade))
    {
        return Ok(lidos);
    }
    if let (Some(oferta), Some(arvore)) = (oferta, arvore_validada)
        && let Some(lidos) = reler_lista_pela_arvore_fresca(
            sessao,
            indice,
            pedido,
            rede,
            (id, unidade),
            oferta,
            arvore,
        )?
    {
        return Ok(lidos);
    }
    let novo = obter_processo(sessao, pedido, indice, rede).map_err(ErroDaReleitura::Processo)?;
    if novo.arvore.processo.id != id || novo.unidade.as_deref() != Some(unidade) {
        return Err(ErroDaReleitura::Marcadores(
            ErroMarcar::ReleituraDeOutroProcessoOuUnidade,
        ));
    }
    match novo.marcadores {
        Marcadores::Lidos(lidos) if lidos.itens.len() == lidos.total_declarado => Ok(lidos),
        Marcadores::Lidos(_) => Err(ErroDaReleitura::Marcadores(
            ErroMarcar::ListaDeMarcadoresParcial,
        )),
        Marcadores::Omitidos => Err(ErroDaReleitura::Marcadores(ErroMarcar::MarcadoresNaoLidos)),
    }
}

/// Se a URL da lista deixar de publicar a tabela, a árvore validada na
/// abertura pode publicar uma URL renovada. A árvore é relida depois do POST;
/// seu HTML só serve para extrair a nova oferta assinada.
fn reler_lista_pela_arvore_fresca<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    indice: &IndiceLocal,
    pedido: &PedidoDoProcesso<'_>,
    rede: &mut Contador<'_, V>,
    processo: (&str, &str),
    oferta_desmentida: &EnderecoDosMarcadores,
    arvore: &EnderecoDaArvore,
) -> Result<Option<MarcadoresLidos>, ErroDaReleitura> {
    let (id, _) = processo;
    let Some(html) = reler_html_da_arvore_publicada(sessao, pedido, indice, rede, arvore, id)
        .map_err(ErroDaReleitura::Processo)?
    else {
        return Ok(None);
    };
    let Some(instalacao) = Instalacao::interpretar(sessao.origem) else {
        return Ok(None);
    };
    let Ok(Some(oferta)) = ler_link_dos_marcadores(&instalacao, html.as_str(), id) else {
        return Ok(None);
    };
    if oferta.as_str() == oferta_desmentida.as_str() {
        return Ok(None);
    }
    Ok(ler_lista_publicada(sessao, pedido, rede, &oferta, processo))
}

/// Relê a oferta assinada do processo na instalação e unidade da sessão.
/// Quando o comando pede uma sigla, compara-a com a unidade lida na abertura.
fn ler_lista_publicada<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoProcesso<'_>,
    rede: &mut Contador<'_, V>,
    oferta: &EnderecoDosMarcadores,
    processo: (&str, &str),
) -> Option<MarcadoresLidos> {
    let (id, unidade_lida) = processo;
    if pedido.unidade.is_some_and(|unidade| {
        !unidade
            .split_whitespace()
            .eq(unidade_lida.split_whitespace())
    }) {
        return None;
    }
    let instalacao = Instalacao::interpretar(sessao.origem)?;
    let prefixo = format!("{}/", instalacao.url_base());
    let relativo = oferta.as_str().strip_prefix(&prefixo)?;
    let url = conferir_endereco_relativo(
        &instalacao,
        relativo,
        AcaoDoSei::AndamentoMarcadorGerenciar,
        id,
    )
    .ok()?;
    let sistema = id_decimal(sessao.url_do_controle, "infra_sistema").ok()?;
    let unidade = id_decimal(sessao.url_do_controle, "infra_unidade_atual").ok()?;
    if id_decimal(&url, "infra_sistema").ok()? != sistema
        || id_decimal(&url, "infra_unidade_atual").ok()? != unidade
        || !compativel_com_unidade(&url, sistema, unidade)
    {
        return None;
    }
    let resposta = rede
        .get_sem_seguir(&url, sessao.cookie.valor().ok()?)
        .ok()?;
    if resposta.resposta.status_code == 302 {
        let local = resposta.localizacao.as_deref()?;
        let prefixo = format!("{}/", instalacao.url_base());
        let relativo = local.strip_prefix(&prefixo).unwrap_or(local);
        let destino = conferir_endereco_relativo(
            &instalacao,
            relativo,
            AcaoDoSei::AndamentoMarcadorCadastrar,
            id,
        )
        .ok()?;
        if id_decimal(&destino, "infra_sistema").ok()? != sistema
            || id_decimal(&destino, "infra_unidade_atual").ok()? != unidade
        {
            return None;
        }
        return Some(MarcadoresLidos {
            total_declarado: 0,
            itens: Vec::new(),
        });
    }
    let html = decodificar_resposta(resposta.resposta).ok()?;
    let TelaDosMarcadores::Lidos(lidos) =
        crate::marcadores_processo::ler_marcadores(&html, pedido.nup.as_str(), id).ok()?
    else {
        return None;
    };
    (lidos.itens.len() == lidos.total_declarado).then_some(lidos)
}

mod catalogo;
mod escrita;
#[cfg(test)]
pub(crate) use catalogo::aceite_da_atribuicao as aceite_302_da_atribuicao;
pub(crate) use catalogo::executar_atribuicao;
#[cfg(test)]
pub(crate) use escrita::aceite_da_remocao as aceite_302_da_remocao;
pub(crate) use escrita::confirmar_retirada;

#[cfg(test)]
#[path = "processo_marcar/tests.rs"]
mod tests;

#[cfg(test)]
mod acervo;

#[cfg(test)]
mod testes_recibo {
    use super::*;

    #[test]
    fn operacao_serializa_com_strings_legadas() {
        assert_eq!(
            serde_json::json!(Operacao::Atribuir),
            serde_json::json!("atribuir")
        );
        assert_eq!(
            serde_json::json!(Operacao::Retirar),
            serde_json::json!("retirar")
        );
    }
}
