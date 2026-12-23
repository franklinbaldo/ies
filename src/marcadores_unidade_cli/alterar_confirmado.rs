//! #880: hipótese sintética de alteração de marcador.
use super::{confirmacao, url_publicada};
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::id_decimal_do_controlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, OperacaoDeFormulario, RespostaDoEnvio,
    ResultadoDoEnvio, SubmissaoDerivada, TelaServida, derivar_submissao,
};
use crate::instalacao::Instalacao;
use crate::marcadores_unidade::{self, Estado, Lista};
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::{get_https, sessao::ReferenciasDaSessao};
use anyhow::{Context, ensure};

const ORIGEM: &str = "https://sei.test/sei";
const ALTERAR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::MarcadorAlterar,
    formulario: "frmMarcadorCadastro",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmAlterarMarcador"),
    campos_ocultos_exigidos: &[
        "hdnStaIcone",
        "hdnNomeAnterior",
        "hdnIconeAnterior",
        "hdnDescricaoAnterior",
    ],
    campos_ocultos_reescritos: &["hdnStaIcone"],
    campos_usuario: &["txtNome", "txaDescricao"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::AlteraCadastroDeMarcadoresDaUnidade,
};

const ALTERAR_REAL: OperacaoDeFormulario = OperacaoDeFormulario {
    campos_ocultos_exigidos: &["hdnStaIcone", "hdnIdMarcador"],
    ..ALTERAR
};

pub(crate) struct Pedido<'a> {
    pub(crate) unidade: Option<&'a str>,
    pub(crate) id: &'a str,
    pub(crate) nome: Option<&'a str>,
    pub(crate) cor: Option<&'a str>,
    pub(crate) descricao: Option<&'a str>,
    pub(crate) confirmar: bool,
}

#[derive(Debug, PartialEq, Eq, serde::Serialize)]
struct Valores {
    nome: String,
    codigo_cor: String,
    cor: String,
    descricao: String,
}

struct Detalhe {
    valores: Valores,
    cores: Vec<(String, String)>,
}

impl Detalhe {
    fn cor(&self, rotulo: &str) -> anyhow::Result<String> {
        let mut candidatos = self.cores.iter().filter(|(_, r)| r == rotulo);
        let (codigo, _) = candidatos.next().context("CorNaoOferecida")?;
        ensure!(candidatos.next().is_none(), "CorAmbigua");
        Ok(codigo.clone())
    }

    fn pedido(&self, p: &Pedido<'_>) -> anyhow::Result<Valores> {
        let cor = p.cor.unwrap_or(&self.valores.cor);
        Ok(Valores {
            nome: p.nome.unwrap_or(&self.valores.nome).to_owned(),
            codigo_cor: self.cor(cor)?,
            cor: cor.to_owned(),
            descricao: p.descricao.unwrap_or(&self.valores.descricao).to_owned(),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DesfechoAlteracao {
    Previa,
    SemAlteracao,
    Alterado,
}

impl DesfechoAlteracao {
    fn de(confirmar: bool, alterado: bool) -> Self {
        match (confirmar, alterado) {
            (false, _) => Self::Previa,
            (true, false) => Self::SemAlteracao,
            (true, true) => Self::Alterado,
        }
    }
}

impl serde::Serialize for DesfechoAlteracao {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap as _;
        let (previa, alterado) = match self {
            Self::Previa => (true, false),
            Self::SemAlteracao => (false, false),
            Self::Alterado => (false, true),
        };
        let mut map = serializer.serialize_map(Some(2))?;
        map.serialize_entry("previa", &previa)?;
        map.serialize_entry("alterado", &alterado)?;
        map.end()
    }
}

#[derive(serde::Serialize)]
struct Resultado {
    unidade: String,
    id: String,
    #[serde(flatten)]
    valores: Valores,
    #[serde(flatten)]
    desfecho: DesfechoAlteracao,
    requisicoes: u8,
}

fn unidade_exata(html: &HtmlServido, unidade: &str) -> anyhow::Result<()> {
    ensure!(
        crate::controle_contexto::unidade_html(&arvore(html))?.as_deref() == Some(unidade),
        "UnidadeNaoConfirmada"
    );
    Ok(())
}

fn detalhe(
    html: &HtmlServido,
    url: &str,
    instalacao: &Instalacao,
    unidade: &str,
    id: &str,
) -> anyhow::Result<Detalhe> {
    unidade_exata(html, unidade)?;
    let dom = arvore(html);
    let mut forms = dom.com_id("frmMarcadorCadastro");
    let f = forms.next().context("FormularioAusente")?;
    ensure!(
        forms.next().is_none() && f.nome() == "form" && f.atributo("method") == Some("post"),
        "FormularioAmbiguo"
    );
    let action = f.atributo("action").context("ActionAusente")?;
    url_publicada(action, url, instalacao, AcaoDoSei::MarcadorAlterar)?;
    if instalacao.url_base() == ORIGEM {
        ensure!(
            id_decimal_do_controlador(action, "id_marcador").ok() == Some(id),
            "IdentidadeDoFormularioDivergente"
        );
    }
    let input = |campo: &str, oculto: bool| -> anyhow::Result<String> {
        let mut entradas = f
            .elementos("input")
            .filter(|e| e.atributo("name") == Some(campo));
        let e = entradas.next().context("CampoAusente")?;
        ensure!(
            entradas.next().is_none() && (e.atributo("type") == Some("hidden")) == oculto,
            "CampoAmbiguo"
        );
        Ok(e.atributo("value").context("ValorAusente")?.to_owned())
    };
    let nome = input("txtNome", false)?;
    let codigo_cor = input("hdnStaIcone", true)?;
    let mut textos = f
        .elementos("textarea")
        .filter(|e| e.atributo("name") == Some("txaDescricao"));
    let descricao = textos.next().context("DescricaoAusente")?.texto();
    ensure!(textos.next().is_none(), "DescricaoAmbigua");
    if instalacao.url_base() == ORIGEM {
        ensure!(
            input("hdnNomeAnterior", true)? == nome
                && input("hdnIconeAnterior", true)? == codigo_cor
                && input("hdnDescricaoAnterior", true)? == descricao,
            "SnapshotDivergente"
        );
    } else {
        ensure!(
            input("hdnIdMarcador", true)? == id,
            "IdentidadeCadastroDivergente"
        );
    }
    let mut selects = f
        .elementos("select")
        .filter(|e| e.atributo("name") == Some("selStaIcone"));
    let select = selects.next().context("PaletaAusente")?;
    ensure!(selects.next().is_none(), "PaletaAmbigua");
    let mut cores = Vec::new();
    for e in select.elementos("option") {
        let codigo = e.atributo("value").context("CodigoAusente")?;
        if (codigo == "null" || codigo.is_empty())
            && instalacao.url_base() != ORIGEM
            && e.texto().replace('\u{a0}', "").trim().is_empty()
        {
            continue;
        }
        ensure!(
            !codigo.is_empty() && codigo.bytes().all(|b| b.is_ascii_digit()),
            "CodigoInvalido"
        );
        cores.push((codigo.to_owned(), e.texto().trim().to_owned()));
    }
    let mut atuais = cores.iter().filter(|(c, _)| c == &codigo_cor);
    let cor = atuais.next().context("CorAtualAusente")?.1.clone();
    ensure!(atuais.next().is_none(), "CorAtualAmbigua");
    Ok(Detalhe {
        valores: Valores {
            nome,
            codigo_cor,
            cor,
            descricao,
        },
        cores,
    })
}

fn alvo<'a>(lista: &'a Lista, id: &str) -> anyhow::Result<&'a marcadores_unidade::Marcador> {
    ensure!(
        lista.itens.len() == lista.total_declarado,
        "CatalogoIncompleto"
    );
    let alvo = lista
        .itens
        .iter()
        .find(|m| m.id == id)
        .context("MarcadorAusente")?;
    ensure!(alvo.estado == Estado::Ativo, "MarcadorInativo");
    Ok(alvo)
}

fn conferir_catalogo(antes: &Lista, depois: &Lista, id: &str, v: &Valores) -> anyhow::Result<()> {
    let m = alvo(depois, id)?;
    ensure!(
        m.nome == v.nome
            && m.cor == v.cor
            && antes.itens.len() == depois.itens.len()
            && antes
                .itens
                .iter()
                .filter(|a| a.id != id)
                .all(|a| depois.itens.contains(a)),
        "CatalogoPosteriorDivergente"
    );
    Ok(())
}

fn preparar_submissao(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    v: &Valores,
) -> anyhow::Result<SubmissaoDerivada> {
    let sintetico = instalacao.url_base() == ORIGEM;
    let operacao = if sintetico { &ALTERAR } else { &ALTERAR_REAL };
    let submissao = derivar_submissao(
        operacao,
        instalacao,
        tela,
        Some(unidade),
        &[
            ("txtNome", &v.nome),
            ("hdnStaIcone", &v.codigo_cor),
            ("txaDescricao", &v.descricao),
        ],
    )?;
    if sintetico {
        let campos = submissao.nomes_dos_campos();
        let esperados = [
            "txtNome",
            "hdnStaIcone",
            "txaDescricao",
            "sbmAlterarMarcador",
            "hdnNomeAnterior",
            "hdnIconeAnterior",
            "hdnDescricaoAnterior",
        ];
        ensure!(
            campos.len() == esperados.len()
                && esperados
                    .iter()
                    .all(|n| campos.iter().any(|c| c.as_str() == *n)),
            "PerfilSinteticoDoFormularioDivergente"
        );
    }
    Ok(submissao)
}

fn conferir_aceite(
    resposta: RespostaDoEnvio,
    instalacao: &Instalacao,
    id: &str,
) -> anyhow::Result<()> {
    let RespostaDoEnvio::Redirecionamento(r) = resposta else {
        anyhow::bail!("RetornoSemIdentidade");
    };
    let local = r.localizacao().context("RetornoSemIdentidade")?;
    if instalacao.url_base() == ORIGEM {
        url_publicada(
            local,
            r.url_do_envio(),
            instalacao,
            AcaoDoSei::MarcadorAlterar,
        )?;
        ensure!(
            id_decimal_do_controlador(local, "id_marcador").ok() == Some(id),
            "RetornoDivergente"
        );
    } else {
        let sem_frag = local.split('#').next().unwrap_or(local);
        url_publicada(
            sem_frag,
            r.url_do_envio(),
            instalacao,
            AcaoDoSei::MarcadorListar,
        )?;
    }
    Ok(())
}

fn operar(
    sessao: &ReferenciasDaSessao,
    indice: &crate::indice_local::IndiceLocal,
    p: &Pedido<'_>,
) -> anyhow::Result<Resultado> {
    if p.confirmar {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::MarcadorAlterar,
            sessao.origem(),
        )?;
    }
    ensure!(
        p.id.parse::<i64>()
            .is_ok_and(|id| id > 0 && id.to_string() == p.id),
        "IdInvalido"
    );
    let catalogo = super::catalogo::obter(sessao, indice, p.unidade)?;
    let unidade = catalogo.unidade;
    let instalacao = &catalogo.instalacao;
    let url_lista = catalogo.url;
    let base = instalacao.url_base();
    let ler = |url: &str, acao| -> anyhow::Result<_> {
        let href = url
            .strip_prefix(&base)
            .and_then(|s| s.strip_prefix('/'))
            .context("LinkInvalido")?;
        ensure!(
            url_publicada(href, sessao.url_do_controle(), instalacao, acao)? == url,
            "LinkInvalido"
        );
        let resposta = get_https(url, sessao.cookie().valor()?)?;
        let mime = resposta.mime.clone();
        Ok((crate::transporte::decodificar_resposta(resposta)?, mime))
    };
    let mut requisicoes = catalogo.requisicoes;
    let vista_inicial = super::filtro_sn::valor(&catalogo.html)?;
    let (anterior, mime_lista) = if vista_inicial == Some(Estado::Inativo) {
        let (html, mime, reqs) = super::filtro_sn::mudar(
            sessao,
            instalacao,
            &unidade,
            &url_lista,
            &catalogo.html,
            &catalogo.mime,
            Estado::Ativo,
        )?;
        requisicoes = requisicoes.saturating_add(reqs);
        (html, mime)
    } else {
        (catalogo.html, catalogo.mime)
    };
    unidade_exata(&anterior, &unidade)?;
    let antes_cat = super::paginacao::ler_todas_lista(
        instalacao,
        sessao.cookie(),
        &unidade,
        &url_lista,
        anterior.clone(),
        &mime_lista,
    )?;
    requisicoes = requisicoes.saturating_add(antes_cat.requisicoes);
    let (m, pagina_alvo) = super::paginacao::localizar(&antes_cat, p.id)?;
    let url = confirmacao::link_edicao(&pagina_alvo.html, &pagina_alvo.url, instalacao, p.id)?;
    let antes = &antes_cat.lista;
    let (html, mime) = ler(&url, AcaoDoSei::MarcadorAlterar)?;
    requisicoes = requisicoes.saturating_add(1);
    let d = detalhe(&html, &url, instalacao, &unidade, p.id)?;
    ensure!(
        d.valores.nome == m.nome && d.valores.cor == m.cor,
        "DetalheDivergenteDoCatalogo"
    );
    let v = d.pedido(p)?;
    confirmacao::exigir_texto(&v.nome, &v.descricao)?;
    ensure!(v.nome.trim() == v.nome, "NomeNaoRepresentavel");
    ensure!(
        !antes.itens.iter().any(|m| m.id != p.id
            && m.estado == Estado::Ativo
            && m.nome.to_lowercase() == v.nome.to_lowercase()),
        "NomeAtivoJaObservado"
    );
    let alterado = p.confirmar && v != d.valores;
    if alterado {
        let codificacao =
            crate::pagina_do_controle::codificacao_da_tela(&mime).context("CharsetNaoSuportado")?;
        let tela = TelaServida {
            url: &url,
            html: &html,
            codificacao,
        };
        let incerta = "AlteracaoNaoConfirmada: confira antes de repetir";
        let submissao = preparar_submissao(instalacao, &tela, &unidade, &v).context(incerta)?;
        confirmacao::conferir_escrita(
            submissao,
            sessao.cookie(),
            incerta,
            |resposta| conferir_aceite(resposta, instalacao, p.id),
            || {
                let (posterior, mime_post) = ler(&url_lista, AcaoDoSei::MarcadorListar)?;
                unidade_exata(&posterior, &unidade)?;
                let depois_cat = super::paginacao::ler_todas_lista(
                    instalacao,
                    sessao.cookie(),
                    &unidade,
                    &url_lista,
                    posterior,
                    &mime_post,
                )?;
                conferir_catalogo(antes, &depois_cat.lista, p.id, &v)?;
                let (_, pag_depois) = super::paginacao::localizar(&depois_cat, p.id)?;
                let url =
                    confirmacao::link_edicao(&pag_depois.html, &pag_depois.url, instalacao, p.id)?;
                let (html, _) = ler(&url, AcaoDoSei::MarcadorAlterar)?;
                ensure!(
                    detalhe(&html, &url, instalacao, &unidade, p.id)?.valores == v,
                    "DetalhePosteriorDivergente"
                );
                Ok(())
            },
        )?;
        requisicoes = requisicoes.saturating_add(3);
    }
    if vista_inicial == Some(Estado::Inativo) {
        let (_, _, reqs) = super::filtro_sn::mudar(
            sessao,
            instalacao,
            &unidade,
            &url_lista,
            &anterior,
            &mime_lista,
            Estado::Inativo,
        )?;
        requisicoes = requisicoes.saturating_add(reqs);
    }
    Ok(Resultado {
        unidade,
        id: p.id.to_owned(),
        valores: v,
        desfecho: DesfechoAlteracao::de(p.confirmar, alterado),
        requisicoes,
    })
}

pub(crate) fn executar(p: &Pedido<'_>, json: bool) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let r = operar(&sessao, &indice, p)?;
    if json {
        println!("{}", serde_json::to_string(&r)?);
    } else if r.desfecho == DesfechoAlteracao::Alterado {
        println!(
            "Marcador {}#{} alterado e confirmado.",
            r.id, r.valores.nome
        );
    } else {
        println!(
            "Marcador {}#{}: nenhuma escrita realizada. Cor: {}. Descrição: {}.",
            r.id, r.valores.nome, r.valores.cor, r.valores.descricao
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn omitir_descricao_preserva_e_vazio_explicito_limpa() {
        let d = Detalhe {
            valores: Valores {
                nome: "Nome".into(),
                codigo_cor: "0".into(),
                cor: "Preto".into(),
                descricao: "Original".into(),
            },
            cores: vec![("0".into(), "Preto".into())],
        };
        let mut p = Pedido {
            unidade: None,
            id: "501",
            nome: None,
            cor: None,
            descricao: None,
            confirmar: true,
        };
        assert_eq!(d.pedido(&p).unwrap(), d.valores);
        p.descricao = Some("");
        let v = d.pedido(&p).unwrap();
        assert_eq!(v.descricao, "");
        assert_eq!(v.nome, d.valores.nome);
        assert_eq!(v.codigo_cor, d.valores.codigo_cor);
    }
}
