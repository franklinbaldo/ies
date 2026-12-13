//! Entrada pública de documento criar (#246).
//! A confirmação deriva um único POST do cadastro e só reconhece o efeito
//! depois de releitura da árvore. Não há retry.
use crate::documento_criar::{
    CamposExtrasCriacao, EstadoCriacao, PedidoCriacao, ResultadoCriacao, executar_criacao_com,
    validar_nivel_de_confirmacao,
};
use crate::processo_concluir::escrita::Contador;
use crate::processo_concluir_cli::com_sessao;
use crate::visao_do_controle::EnvioHttps;
use crate::{Cli, Documento, DocumentoAcao, Domain};
use serde_json::json;

#[path = "documento_criar/copia_editavel.rs"]
mod copia_editavel;
pub(crate) use copia_editavel::CopiaEditavel;
#[cfg(test)]
pub(crate) use copia_editavel::contem_estilos;

pub(crate) fn preparar_copia_editavel(
    pasta: &std::path::Path,
    numero_sei: &str,
    nup: &crate::processo::NumeroProcesso,
    sessao: &crate::processo_obter::SessaoDoProcesso<'_>,
    indice: &crate::indice_local::IndiceLocal,
    envio: &mut impl crate::processo_obter::EnvioDoProcesso,
    arvore: &crate::processo_obter::ArvoreDoLote,
) -> anyhow::Result<CopiaEditavel> {
    copia_editavel::preparar(pasta, numero_sei, nup, sessao, indice, envio, arvore).map_err(
        |erro| {
            anyhow::Error::from(erro).context(CriadoSemCopia {
                numero_sei: numero_sei.to_owned(),
            })
        },
    )
}

pub(crate) fn tentar_criar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Documento(Documento {
        acao:
            Some(DocumentoAcao::Criar {
                processo,
                tipo,
                descricao,
                numero,
                nome_arvore,
                observacao,
                nivel,
                hipotese_legal,
                texto_padrao,
                modelo,
                copia_editavel,
                confirmar,
            }),
        ..
    }) = &cli.command
    else {
        return None;
    };
    if hipotese_legal.is_some() && *nivel != Some(crate::dominio::NivelDeAcesso::Restrito) {
        return Some(Err(
            crate::documento_criar::ErroNivelDeConfirmacao::HipoteseExigeNivelRestrito.into(),
        ));
    }
    // O nível de escrita é pré-condição independente da sessão: a recusa
    // vem antes de abrir arquivos privados.
    if *confirmar && let Err(erro) = validar_nivel_de_confirmacao(*nivel, hipotese_legal.as_deref())
    {
        return Some(Err(erro.into()));
    }
    if let Some(pasta_destino) = copia_editavel.as_deref()
        && let Err(erro) = crate::foto_documento::conferir_pasta(pasta_destino)
    {
        return Some(Err(erro.into()));
    }
    if let Some(escrita) = if texto_padrao.is_some() {
        Some(crate::origem_de_treinamento::Escrita::DocumentoCriarTextoPadrao)
    } else if modelo.is_some() {
        Some(crate::origem_de_treinamento::Escrita::DocumentoCriarModelo)
    } else {
        None
    } && let Err(erro) = conferir_origem_da_previa(escrita)
    {
        return Some(Err(erro));
    }
    Some(com_sessao(cli, |sessao, indice| {
        let pasta = if *confirmar {
            let pasta = match copia_editavel.as_deref() {
                Some(pasta) => pasta.to_path_buf(),
                None => std::env::current_dir()?,
            };
            crate::foto_documento::conferir_pasta(&pasta)?;
            Some(pasta)
        } else {
            None
        };
        let pedido = PedidoCriacao {
            nup: processo,
            unidade: cli.unidade.as_deref(),
            tipo,
            descricao: descricao.as_deref(),
            nivel: *nivel,
            hipotese_legal: hipotese_legal.as_deref(),
            texto_padrao: texto_padrao.as_deref(),
            modelo: modelo.as_ref(),
        };
        let extras = CamposExtrasCriacao {
            numero: numero.as_deref(),
            nome_arvore: nome_arvore.as_deref(),
            observacao: observacao.as_deref(),
        };
        // A contagem externa sobrevive ao erro, inclusive depois do POST.
        let mut envio = EnvioHttps;
        let mut contagem = Contador::novo(&mut envio);
        let resultado =
            executar_criacao_com(sessao, &pedido, extras, indice, &mut contagem, *confirmar);
        let requisicoes = contagem.feitas();
        let mut resultado = resultado.map_err(|erro| {
            anyhow::Error::from(erro).context(TentativaDeCriacao { requisicoes })
        })?;
        let copia = match (&resultado.estado, pasta) {
            (EstadoCriacao::Criado { numero_sei, arvore }, Some(pasta)) => {
                copia_editavel::preparar(
                    &pasta,
                    numero_sei,
                    processo,
                    sessao,
                    indice,
                    &mut contagem,
                    arvore,
                )
                .map(Some)
                .map_err(|erro| {
                    anyhow::Error::from(erro).context(CriadoSemCopia {
                        numero_sei: numero_sei.clone(),
                    })
                })
            }
            _ => Ok(None),
        };
        resultado.requisicoes = contagem.feitas();
        publicar_resultado(
            cli.json,
            &resultado,
            extras,
            indice,
            copia.as_ref().ok().and_then(Option::as_ref),
        );
        copia.map(|_| ())
    }))
}

// A hipótese experimental é restrita antes de ler a sessão. O núcleo
// confere novamente a origem efetiva, inclusive após troca de sessão.
fn conferir_origem_da_previa(escrita: crate::origem_de_treinamento::Escrita) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let origem = crate::arquivo_privado::ler(&arquivos.origem, 512)
        .map_err(crate::transporte::FalhaTransporte::OrigemIlegivel)?;
    crate::origem_de_treinamento::exigir(escrita, origem.trim())?;
    Ok(())
}

#[derive(Debug, thiserror::Error)]
#[error(
    "Documento SEI {numero_sei} criado e confirmado. A cópia editável falhou; recupere o documento pelo número SEI."
)]
struct CriadoSemCopia {
    numero_sei: String,
}

/// Requisições feitas até a falha: depois do POST, a criação pode ter
/// ocorrido. Confira o processo antes de nova confirmação.
#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
struct TentativaDeCriacao {
    requisicoes: u8,
}

/// Tipo vazio é erro de uso (saída 2), antes de qualquer arquivo.
pub(crate) fn tipo_de_documento(valor: &str) -> Result<String, TipoDeDocumentoVazio> {
    if valor.trim().is_empty() {
        Err(TipoDeDocumentoVazio)
    } else {
        Ok(valor.to_owned())
    }
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(crate) struct TipoDeDocumentoVazio;

#[cfg(test)]
fn resultado_json(resultado: &ResultadoCriacao) -> serde_json::Value {
    resultado_json_com(resultado, CamposExtrasCriacao::default())
}

fn resultado_json_com(
    resultado: &ResultadoCriacao,
    extras: CamposExtrasCriacao<'_>,
) -> serde_json::Value {
    let numero_sei = match &resultado.estado {
        EstadoCriacao::Previa => None,
        EstadoCriacao::Criado { numero_sei, .. } => Some(numero_sei.as_str()),
    };
    let mut saida = json!({
        "nup": resultado.nup,
        "tipo": resultado.tipo,
        "descricao": resultado.descricao,
        "nivel": resultado.nivel,
        "hipotese_legal": resultado.hipotese_legal,
        "unidade": resultado.unidade,
        "origem": "web",
        "confirmado": numero_sei.is_some(),
        "alterado": numero_sei.is_some(),
        "numero_sei": numero_sei,
        "requisicoes": resultado.requisicoes
    });
    if let (Some(numero), Some(objeto)) = (extras.numero, saida.as_object_mut()) {
        objeto.insert("numero".to_owned(), json!(numero));
    }
    if let (Some(nome_arvore), Some(objeto)) = (extras.nome_arvore, saida.as_object_mut()) {
        objeto.insert("nome_arvore".to_owned(), json!(nome_arvore));
    }
    if let (Some(observacao), Some(objeto)) = (extras.observacao, saida.as_object_mut()) {
        objeto.insert("observacao".to_owned(), json!(observacao));
    }
    if let (Some(texto), Some(objeto)) = (&resultado.texto_padrao, saida.as_object_mut()) {
        objeto.insert("texto_padrao".to_owned(), json!(texto));
    }
    if let (Some(modelo), Some(objeto)) = (&resultado.modelo, saida.as_object_mut()) {
        objeto.insert("modelo_solicitado".to_owned(), json!(modelo));
    }
    saida
}

fn publicar_resultado(
    json_mode: bool,
    resultado: &ResultadoCriacao,
    extras: CamposExtrasCriacao<'_>,
    indice: &crate::indice_local::IndiceLocal,
    copia: Option<&CopiaEditavel>,
) {
    let numero_sei = match &resultado.estado {
        EstadoCriacao::Previa => None,
        EstadoCriacao::Criado { numero_sei, .. } => Some(numero_sei.as_str()),
    };
    if json_mode {
        let mut valor = resultado_json_com(resultado, extras);
        if let (Some(copia), Some(objeto)) = (copia, valor.as_object_mut()) {
            objeto.insert("copia_editavel".to_owned(), json!(copia));
        }
        crate::indice_local::anexar_avisos(&mut valor, indice);
        println!("{valor}");
        return;
    }
    if let Some(numero_sei) = numero_sei {
        println!(
            "Documento {} criado no processo {} (unidade {}), número SEI {}.",
            resultado.tipo, resultado.nup, resultado.unidade, numero_sei
        );
    } else {
        println!(
            "Prévia: criar documento {} no processo {} (unidade {}).",
            resultado.tipo, resultado.nup, resultado.unidade
        );
        println!("Nenhum documento foi criado.");
    }
    if let Some(descricao) = &resultado.descricao {
        println!("Descrição: {descricao}");
    }
    if let Some(numero) = extras.numero {
        println!("Número: {numero}");
    }
    if let Some(nome_arvore) = extras.nome_arvore {
        println!("Nome na árvore: {nome_arvore}");
    }
    if let Some(observacao) = extras.observacao {
        println!("Observação: {observacao}");
    }
    if let Some(nivel) = resultado.nivel {
        println!("Nível: {}", nivel.como_texto());
    }
    if let Some(hipotese) = &resultado.hipotese_legal {
        println!("Hipótese legal (ID): {hipotese}");
    }
    if let Some(texto) = &resultado.texto_padrao {
        println!("Texto padrão: {} (ID {})", texto.nome, texto.id);
    }
    if let Some(modelo) = &resultado.modelo {
        println!("Modelo solicitado: {modelo} (identidade e conteúdo não conferidos).");
    }
    if let Some(copia) = copia {
        println!("Cópia editável: {}", copia.arquivo);
        if let Some(orientacao) = copia.orientacao {
            println!("{orientacao}");
        }
    }
    println!("Requisições: {}", resultado.requisicoes);
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum FalhaTextoCriacao {
    Vazio,
    Controle,
}

pub(crate) fn texto_campo_livre(valor: &str) -> Result<String, FalhaTextoCriacao> {
    if crate::documento_externo_incluir::contem_controle_de_apresentacao(valor)
        || valor.chars().any(char::is_control)
    {
        return Err(FalhaTextoCriacao::Controle);
    }
    if valor.trim().is_empty() {
        return Err(FalhaTextoCriacao::Vazio);
    }
    Ok(valor.to_owned())
}

pub(crate) fn texto_observacao(valor: &str) -> Result<String, FalhaTextoCriacao> {
    if valor
        .chars()
        .any(|c| (c.is_control() && c != '\n' && c != '\r' && c != '\t') || c == '\0')
        || crate::documento_externo_incluir::contem_controle_de_apresentacao(
            &valor.replace(['\n', '\r', '\t'], " "),
        )
    {
        return Err(FalhaTextoCriacao::Controle);
    }
    if valor.trim().is_empty() {
        return Err(FalhaTextoCriacao::Vazio);
    }
    Ok(valor.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dado_previa_quando_json_entao_expoe_descricao_nivel_e_nenhuma_escrita() {
        // Dado pedido de criacao com descricao/nivel conferidos no cadastro;
        // Quando publico a previa; Entao o usuario ve o que sera gravado.
        let resultado = ResultadoCriacao {
            nup: "00001.000001/2026-01".to_owned(),
            tipo: "Despacho".to_owned(),
            unidade: "UNIDADE TESTE".to_owned(),
            descricao: Some("Ensaio de despacho".to_owned()),
            nivel: Some(crate::dominio::NivelDeAcesso::Publico),
            hipotese_legal: None,
            requisicoes: 5,
            texto_padrao: None,
            modelo: None,
            estado: EstadoCriacao::Previa,
        };
        let saida = resultado_json(&resultado);
        assert_eq!(saida["descricao"], "Ensaio de despacho");
        assert_eq!(saida["nivel"], "publico");
        assert_eq!(saida["confirmado"], false);
        assert_eq!(saida["alterado"], false);
        assert!(saida["numero_sei"].is_null());
        assert_eq!(saida["requisicoes"], 5);
    }

    #[test]
    fn tipo_em_branco_e_erro_de_uso() {
        assert!(tipo_de_documento("  ").is_err());
        assert_eq!(tipo_de_documento("Despacho").unwrap(), "Despacho");
    }
}
