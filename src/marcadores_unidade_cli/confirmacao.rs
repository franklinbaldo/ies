//! Evidências de aceite e releitura do catálogo de marcadores.
use super::{FalhaLeitura, url_publicada};
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::{id_decimal_do_controlador, menciona_acao};
use crate::formulario_web::{
    FalhaNaTentativa, RespostaDoEnvio, SubmissaoDerivada, tentar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::marcadores_unidade::{Estado, Lista, Marcador};
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::{envio_post, sessao::CookieDaSessao};
use anyhow::Context;

pub(super) fn conferir_escrita(
    submissao: SubmissaoDerivada,
    cookie: &CookieDaSessao,
    aviso: &'static str,
    conferir_aceite: impl FnOnce(RespostaDoEnvio) -> anyhow::Result<()>,
    conferir_releitura: impl FnOnce() -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    let aceite = match tentar_submissao_via(submissao, cookie, envio_post::enviar_post) {
        Ok(resposta) => conferir_aceite(resposta),
        Err(FalhaNaTentativa::AntesDoTransporte(erro)) => return Err(erro).context(aviso),
        Err(FalhaNaTentativa::RecusaExplicitaDoSei(mensagem)) => Err(
            crate::formulario_web::ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(mensagem)
                .into(),
        ),
        Err(FalhaNaTentativa::AposChamarTransporte(erro)) => Err(erro.into()),
    };
    let releitura = conferir_releitura();
    if let Err(causa) = aceite {
        return Err(causa.context(format!(
            "{aviso}. Releitura: {}",
            crate::catalogo_releitura::verificacao(&releitura)
        )));
    }
    releitura.context(aviso)
}

pub(super) fn aceitar_fragmento<'a>(local: &'a str, id: Option<&str>) -> anyhow::Result<&'a str> {
    let Some((base, frag)) = local.split_once('#') else {
        return Ok(local);
    };
    if let Some(id) = id {
        anyhow::ensure!(frag == format!("ID-{id}"), "RetornoDivergente");
    } else {
        anyhow::ensure!(
            frag.strip_prefix("ID-")
                .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())),
            "RetornoDivergente"
        );
    }
    Ok(base)
}

pub(super) fn aceite_da_lista(
    resposta: RespostaDoEnvio,
    instalacao: &Instalacao,
) -> anyhow::Result<()> {
    let RespostaDoEnvio::Redirecionamento(r) = resposta else {
        anyhow::bail!("RetornoInesperado");
    };
    let local = aceitar_fragmento(r.localizacao().context("RetornoAusente")?, None)?;
    url_publicada(
        local,
        r.url_do_envio(),
        instalacao,
        AcaoDoSei::MarcadorListar,
    )?;
    Ok(())
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub(super) enum ErroConfirmacao {
    #[error("OrigemNaoSintetica")]
    OrigemNaoSintetica,
    #[error("NomeOuDescricaoNaoRepresentavel")]
    NomeOuDescricaoNaoRepresentavel,
    #[error("CatalogoAnteriorIncompleto")]
    CatalogoAnteriorIncompleto,
    #[error("NomeAtivoJaObservado")]
    NomeAtivoJaObservado,
    #[error("IdentidadeNaoConfirmada: confira antes de repetir")]
    IdentidadeNaoConfirmada,
    #[error("DetalheNaoConfirmado: confira antes de repetir")]
    DetalheNaoConfirmado,
}

pub(super) fn exigir_para(
    escrita: crate::origem_de_treinamento::Escrita,
    origem: &str,
    nome: &str,
    descricao: &str,
) -> Result<(), ErroConfirmacao> {
    if crate::origem_de_treinamento::exigir(escrita, origem).is_err() {
        return Err(ErroConfirmacao::OrigemNaoSintetica);
    }
    // CR/CRLF não são testemunhados literalmente pelo DOM da textarea.
    // Não mudar a prévia nem normalizar silenciosamente o pedido.
    if nome.is_empty()
        || nome.encode_utf16().count() > 50
        || nome.chars().any(char::is_control)
        || descricao.encode_utf16().count() > 250
        || descricao.contains(['\r', '\0'])
    {
        return Err(ErroConfirmacao::NomeOuDescricaoNaoRepresentavel);
    }
    Ok(())
}

pub(super) fn exigir_bancada(
    origem: &str,
    nome: &str,
    descricao: &str,
) -> Result<(), ErroConfirmacao> {
    exigir_para(
        crate::origem_de_treinamento::Escrita::MarcadorCriar,
        origem,
        nome,
        descricao,
    )
}

pub(super) fn exigir_anterior(antes: &Lista, nome: &str) -> Result<(), ErroConfirmacao> {
    if antes.itens.len() != antes.total_declarado {
        return Err(ErroConfirmacao::CatalogoAnteriorIncompleto);
    }
    if antes
        .itens
        .iter()
        .any(|m| m.estado == Estado::Ativo && m.nome.to_lowercase() == nome.to_lowercase())
    {
        return Err(ErroConfirmacao::NomeAtivoJaObservado);
    }
    Ok(())
}

/// Exige adição singular e nenhuma perda/alteração das linhas já observadas.
/// Conservador: concorrência ou segunda criação tornam a confirmação incerta.
pub(super) fn candidato<'a>(
    antes: &Lista,
    depois: &'a Lista,
    nome: &str,
) -> Result<&'a Marcador, ErroConfirmacao> {
    let erro = || ErroConfirmacao::IdentidadeNaoConfirmada;
    if antes.itens.len() != antes.total_declarado
        || depois.itens.len() != depois.total_declarado
        || antes.itens.len().checked_add(1) != Some(depois.itens.len())
        || !antes.itens.iter().all(|m| depois.itens.contains(m))
    {
        return Err(erro());
    }
    let mut novos = depois
        .itens
        .iter()
        .filter(|m| !antes.itens.iter().any(|a| a.id == m.id));
    let novo = novos.next().ok_or_else(erro)?;
    if novos.next().is_some()
        || novo.nome != nome
        || novo.estado != Estado::Ativo
        || novo.id.is_empty()
        || novo.id.len() > 20
        || !novo.id.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(erro());
    }
    // Rótulos Cinza/Cinza Escuro podem compartilhar código.
    // A cor literal deve ser conferida no GET de edição, não inferida aqui.
    Ok(novo)
}

/// Extrai somente href de edição contido na própria linha do ID novo.
/// Exige tabela/cabeçalho/linha não ambíguos; não inventa href nem usa Location.
pub(super) fn link_edicao(
    html: &HtmlServido,
    servida: &str,
    instalacao: &Instalacao,
    id: &str,
) -> Result<String, FalhaLeitura> {
    let dom = arvore(html);
    let mut tabelas = dom
        .elementos("table")
        .filter(|t| t.atributo("summary") == Some("Tabela de Marcadores."));
    let tabela = tabelas.next().ok_or(FalhaLeitura::LinkAusente)?;
    if tabelas.next().is_some() {
        return Err(FalhaLeitura::LinkAmbiguo);
    }
    let mut linhas = tabela.elementos("tr");
    let cabecalho = linhas.next().ok_or(FalhaLeitura::LinkAusente)?;
    let mut ids = cabecalho
        .filhos()
        .filter(|e| e.nome() == "th")
        .enumerate()
        .filter(|(_, e)| e.texto().trim() == "ID");
    let (coluna, _) = ids.next().ok_or(FalhaLeitura::LinkAusente)?;
    if ids.next().is_some() {
        return Err(FalhaLeitura::LinkAmbiguo);
    }
    let mut alvos = linhas.filter(|r| {
        r.filhos()
            .filter(|e| e.nome() == "td")
            .nth(coluna)
            .is_some_and(|e| e.texto().trim() == id)
    });
    let linha = alvos.next().ok_or(FalhaLeitura::LinkAusente)?;
    if alvos.next().is_some() {
        return Err(FalhaLeitura::LinkAmbiguo);
    }
    let mut links = linha
        .elementos("a")
        .filter_map(|e| e.atributo("href"))
        .filter(|href| menciona_acao(href, AcaoDoSei::MarcadorAlterar));
    let href = links.next().ok_or(FalhaLeitura::LinkAusente)?;
    if links.next().is_some() {
        return Err(FalhaLeitura::LinkAmbiguo);
    }
    if id_decimal_do_controlador(href, "id_marcador").ok() != Some(id) {
        return Err(FalhaLeitura::LinkInvalido);
    }
    url_publicada(href, servida, instalacao, AcaoDoSei::MarcadorAlterar)
}

/// Chamador deve fornecer somente a resposta 200 do GET exato `link_edicao`,
/// sem redirect, em nova leitura depois do POST. A action do formulário
/// observado não contém `id_marcador`; não serve de identidade independente.
pub(super) fn conferir_detalhe(
    html: &HtmlServido,
    unidade: &str,
    nome: &str,
    codigo: &str,
    descricao: &str,
) -> Result<(), ErroConfirmacao> {
    let erro = || ErroConfirmacao::DetalheNaoConfirmado;
    let dom = arvore(html);
    if crate::controle_contexto::unidade_html(&dom)
        .ok()
        .flatten()
        .as_deref()
        != Some(unidade)
    {
        return Err(erro());
    }
    let mut forms = dom.com_id("frmMarcadorCadastro");
    let form = forms.next().ok_or_else(erro)?;
    if forms.next().is_some() || form.nome() != "form" || form.atributo("method") != Some("post") {
        return Err(erro());
    }
    let action = form.atributo("action").ok_or_else(erro)?;
    if !menciona_acao(action, AcaoDoSei::MarcadorAlterar) {
        return Err(erro());
    }
    for (campo, esperado, oculto) in [("txtNome", nome, false), ("hdnStaIcone", codigo, true)] {
        let mut entradas = form
            .elementos("input")
            .filter(|e| e.atributo("name") == Some(campo));
        let e = entradas.next().ok_or_else(erro)?;
        if entradas.next().is_some()
            || e.atributo("value") != Some(esperado)
            || (oculto && e.atributo("type") != Some("hidden"))
        {
            return Err(erro());
        }
    }
    let mut textos = form
        .elementos("textarea")
        .filter(|e| e.atributo("name") == Some("txaDescricao"));
    let texto = textos.next().ok_or_else(erro)?;
    if textos.next().is_some() || texto.texto() != descricao {
        return Err(erro());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::marcadores_unidade::ler;

    fn lista(linhas: &str, total: &str) -> Lista {
        ler(&HtmlServido::de_teste(&format!(
            "<table summary='Tabela de Marcadores.'><caption>Lista de Marcadores ({total}):</caption><tr><th>ID</th><th>Nome</th><th>Ícone</th><th>Ações</th></tr>{linhas}</table>"
        ))).unwrap()
    }

    const ANTES: &str = "<tr><td>501</td><td>Anterior</td><td><img title='Branco'></td><td><img title='Desativar Marcador'></td></tr>";
    const NOVO: &str = "<tr><td>502</td><td>Novo</td><td><img title='Cinza'></td><td><img title='Desativar Marcador'></td></tr>";

    #[test]
    fn somente_novo_id_e_preservacao_das_linhas() {
        let antes = lista(ANTES, "1 registro");
        assert!(exigir_anterior(&antes, "Novo").is_ok());
        assert!(exigir_anterior(&antes, "anterior").is_err());
        assert!(exigir_anterior(&lista(ANTES, "2 registros - 1 a 1"), "Novo").is_err());
        let depois = lista(&format!("{ANTES}{NOVO}"), "2 registros");
        assert_eq!(candidato(&antes, &depois, "Novo").unwrap().id, "502");
        assert!(candidato(&antes, &antes, "Novo").is_err());
        let alterado = lista(
            &format!("{}{NOVO}", ANTES.replace("Branco", "Amarelo")),
            "2 registros",
        );
        assert!(candidato(&antes, &alterado, "Novo").is_err());
        let extra = NOVO.replace("502", "503");
        let duplo = lista(&format!("{ANTES}{NOVO}{extra}"), "3 registros");
        assert!(candidato(&antes, &duplo, "Novo").is_err());
    }

    #[test]
    fn detalhe_literal_inclusive_lf_e_codigo_zero() {
        let html = "<a id='lnkInfraUnidade'>TESTE</a><form id='frmMarcadorCadastro' method='post' action='controlador.php?acao=marcador_alterar'><input name='txtNome' value='Novo'><input type='hidden' name='hdnStaIcone' value='0'><textarea name='txaDescricao'>\n\nx</textarea></form>";
        let conferir =
            |h: &str, d: &str| conferir_detalhe(&HtmlServido::de_teste(h), "TESTE", "Novo", "0", d);
        assert!(conferir(html, "\nx").is_ok());
        assert!(conferir(html, "x").is_err());
        assert!(conferir(&html.replace("value='0'", "value='2'"), "\nx").is_err());
        assert!(conferir(&html.replace("TESTE", "OUTRA"), "\nx").is_err());
        assert!(conferir(&html.replace("\n\nx", ""), "").is_ok());
    }

    #[test]
    fn link_da_linha_deve_citar_id_literal() {
        let origem = "https://sei.test/sei";
        let instalacao = Instalacao::interpretar(origem).unwrap();
        let servida = format!("{origem}/controlador.php?acao=marcador_listar");
        let montar = |id: &str| {
            format!(
                "<table summary='Tabela de Marcadores.'><tr><th>ID</th><th>Ações</th></tr><tr><td>502</td><td><a href='controlador.php?acao=marcador_alterar&amp;id_marcador={id}&amp;infra_hash={}'>Editar</a></td></tr></table>",
                "a".repeat(64)
            )
        };
        assert!(
            link_edicao(
                &HtmlServido::de_teste(&montar("502")),
                &servida,
                &instalacao,
                "502"
            )
            .is_ok()
        );
        assert!(
            link_edicao(
                &HtmlServido::de_teste(&montar("501")),
                &servida,
                &instalacao,
                "502"
            )
            .is_err()
        );
    }

    #[test]
    fn somente_bancada_e_texto_observavel() {
        assert!(exigir_bancada("https://sei.test/sei", "Novo", "\nx").is_ok());
        assert!(exigir_bancada("https://sei.test/sei", "Novo", "\rx").is_err());
        assert!(exigir_bancada("https://sei.test/sei", "Novo\n", "").is_err());
        assert!(exigir_bancada("https://sei.exemplo.gov.br/sei", "Novo", "").is_ok());
    }
}
