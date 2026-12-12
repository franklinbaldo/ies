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

const ALTERAR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::MarcadorAlterar,
    formulario: "frmMarcadorCadastro",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmAlterarMarcador"),
    campos_ocultos_exigidos: &["hdnStaIcone"],
    campos_ocultos_reescritos: &["hdnStaIcone"],
    campos_usuario: &["txtNome", "txaDescricao"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::AlteraCadastroDeMarcadoresDaUnidade,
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

#[derive(serde::Serialize)]
struct Resultado {
    unidade: String,
    id: String,
    #[serde(flatten)]
    valores: Valores,
    previa: bool,
    alterado: bool,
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
    let input_opcional = |campo: &str, oculto: bool| -> anyhow::Result<Option<String>> {
        let mut entradas = f
            .elementos("input")
            .filter(|e| e.atributo("name") == Some(campo));
        let Some(e) = entradas.next() else {
            return Ok(None);
        };
        ensure!(
            entradas.next().is_none() && (e.atributo("type") == Some("hidden")) == oculto,
            "CampoAmbiguo"
        );
        Ok(Some(
            e.atributo("value").context("ValorAusente")?.to_owned(),
        ))
    };
    let id_action = id_decimal_do_controlador(action, "id_marcador").ok();
    let id_oculto = input_opcional("hdnIdMarcador", true)?;
    ensure!(
        id_action.is_none_or(|v| v == id)
            && id_oculto.as_deref().is_none_or(|v| v == id)
            && (id_action == Some(id) || id_oculto.as_deref() == Some(id)),
        "IdentidadeDoFormularioDivergente"
    );
    let input = |campo: &str, oculto: bool| -> anyhow::Result<String> {
        input_opcional(campo, oculto)?.context("CampoAusente")
    };
    let nome = input("txtNome", false)?;
    let codigo_cor = input("hdnStaIcone", true)?;
    let mut textos = f
        .elementos("textarea")
        .filter(|e| e.atributo("name") == Some("txaDescricao"));
    let descricao = textos.next().context("DescricaoAusente")?.texto();
    ensure!(textos.next().is_none(), "DescricaoAmbigua");
    if let Some(nome_ant) = input_opcional("hdnNomeAnterior", true)? {
        ensure!(
            nome_ant == nome
                && input("hdnIconeAnterior", true)? == codigo_cor
                && input("hdnDescricaoAnterior", true)? == descricao,
            "SnapshotDivergente"
        );
    }
    let mut selects = f
        .elementos("select")
        .filter(|e| e.atributo("name") == Some("selStaIcone"));
    let select = selects.next().context("PaletaAusente")?;
    ensure!(selects.next().is_none(), "PaletaAmbigua");
    let cores = select
        .elementos("option")
        .filter(|e| e.atributo("value") != Some("null"))
        .map(|e| -> anyhow::Result<_> {
            let codigo = e.atributo("value").context("CodigoAusente")?;
            ensure!(
                !codigo.is_empty() && codigo.bytes().all(|b| b.is_ascii_digit()),
                "CodigoInvalido"
            );
            Ok((codigo.to_owned(), e.texto().trim().to_owned()))
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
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
    let submissao = derivar_submissao(
        &ALTERAR,
        instalacao,
        tela,
        Some(unidade),
        &[
            ("txtNome", &v.nome),
            ("hdnStaIcone", &v.codigo_cor),
            ("txaDescricao", &v.descricao),
        ],
    )?;
    let campos = submissao.nomes_dos_campos();
    let obrigatorios = [
        "txtNome",
        "hdnStaIcone",
        "txaDescricao",
        "sbmAlterarMarcador",
    ];
    let opcionais = [
        "hdnNomeAnterior",
        "hdnIconeAnterior",
        "hdnDescricaoAnterior",
        "hdnInfraTipoPagina",
        "hdnIdMarcador",
    ];
    ensure!(
        obrigatorios
            .iter()
            .all(|n| campos.iter().any(|c| c.as_str() == *n))
            && campos
                .iter()
                .all(|c| obrigatorios.contains(&c.as_str()) || opcionais.contains(&c.as_str())),
        "PerfilSinteticoDoFormularioDivergente"
    );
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
    let sem_frag = confirmacao::aceitar_fragmento(local, Some(id))?;
    if url_publicada(
        sem_frag,
        r.url_do_envio(),
        instalacao,
        AcaoDoSei::MarcadorAlterar,
    )
    .is_ok()
    {
        ensure!(
            id_decimal_do_controlador(sem_frag, "id_marcador").ok() == Some(id),
            "RetornoDivergente"
        );
    } else {
        url_publicada(
            sem_frag,
            r.url_do_envio(),
            instalacao,
            AcaoDoSei::MarcadorListar,
        )?;
        let query = sem_frag
            .strip_prefix("controlador.php?")
            .context("RetornoDivergente")?;
        let consulta = crate::consulta_do_controlador::ConsultaDoControlador::ler(query)
            .map_err(|_| anyhow::anyhow!("RetornoDivergente"))?;
        ensure!(
            consulta.unico("acao_origem") == Ok("marcador_alterar"),
            "RetornoDivergente"
        );
    }
    Ok(())
}

fn operar(
    sessao: &ReferenciasDaSessao,
    indice: &crate::indice_local::IndiceLocal,
    p: &Pedido<'_>,
) -> anyhow::Result<Resultado> {
    confirmacao::exigir_para(
        crate::origem_de_treinamento::Escrita::MarcadorAlterar,
        sessao.origem(),
        "x",
        "",
    )?;
    ensure!(
        p.id.parse::<i64>()
            .is_ok_and(|id| id > 0 && id.to_string() == p.id),
        "IdInvalido"
    );
    let catalogo = super::catalogo::obter(sessao, indice, p.unidade)?;
    let unidade = catalogo.unidade;
    let instalacao = &catalogo.instalacao;
    let url_lista = catalogo.url;
    let base = format!("{}/", instalacao.url_base());
    let ler = |url: &str, acao| -> anyhow::Result<_> {
        let href = url.strip_prefix(&base).context("OrigemNaoSintetica")?;
        ensure!(
            url_publicada(href, sessao.url_do_controle(), instalacao, acao)? == url,
            "LinkInvalido"
        );
        let resposta = get_https(url, sessao.cookie().valor()?)?;
        let mime = resposta.mime.clone();
        Ok((crate::transporte::decodificar_resposta(resposta)?, mime))
    };
    let anterior = catalogo.html;
    unidade_exata(&anterior, &unidade)?;
    let (mut antes, filtro_inicial) = super::lista_acao::ler_catalogo_atual(&anterior)?;
    let mut requisicoes_extras = 0u8;
    let mut filtro_trocado = false;
    let mut html_catalogo = anterior;
    if filtro_inicial == Some(Estado::Inativo) {
        let (html_a, _, lista_a) = super::lista_acao::trocar_vista(
            sessao,
            instalacao,
            &unidade,
            &url_lista,
            &html_catalogo,
            &catalogo.mime,
            Estado::Ativo,
        )?;
        requisicoes_extras = requisicoes_extras.saturating_add(1);
        html_catalogo = html_a;
        antes = lista_a;
        filtro_trocado = true;
    }
    let m = alvo(&antes, p.id)?;
    let url = confirmacao::link_edicao(&html_catalogo, &url_lista, instalacao, p.id)?;
    let (html, mime) = ler(&url, AcaoDoSei::MarcadorAlterar)?;
    let d = detalhe(&html, &url, instalacao, &unidade, p.id)?;
    ensure!(
        d.valores.nome == m.nome && d.valores.cor == m.cor,
        "DetalheDivergenteDoCatalogo"
    );
    let v = d.pedido(p)?;
    confirmacao::exigir_para(
        crate::origem_de_treinamento::Escrita::MarcadorAlterar,
        sessao.origem(),
        &v.nome,
        &v.descricao,
    )?;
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
                let (mut posterior, mut mime_post) = ler(&url_lista, AcaoDoSei::MarcadorListar)?;
                unidade_exata(&posterior, &unidade)?;
                let (mut depois, filtro_post) = super::lista_acao::ler_catalogo_atual(&posterior)?;
                if filtro_post == Some(Estado::Inativo) {
                    let (html_a, mime_a, lista_a) = super::lista_acao::trocar_vista(
                        sessao,
                        instalacao,
                        &unidade,
                        &url_lista,
                        &posterior,
                        &mime_post,
                        Estado::Ativo,
                    )?;
                    posterior = html_a;
                    mime_post = mime_a;
                    depois = lista_a;
                }
                conferir_catalogo(&antes, &depois, p.id, &v)?;
                let url = confirmacao::link_edicao(&posterior, &url_lista, instalacao, p.id)?;
                let (html, _) = ler(&url, AcaoDoSei::MarcadorAlterar)?;
                ensure!(
                    detalhe(&html, &url, instalacao, &unidade, p.id)?.valores == v,
                    "DetalhePosteriorDivergente"
                );
                if filtro_trocado {
                    let _ = super::lista_acao::restaurar_se_trocado(
                        sessao,
                        instalacao,
                        &unidade,
                        &url_lista,
                        (&posterior, &mime_post),
                        Estado::Inativo,
                    );
                }
                Ok(())
            },
        )?;
    } else if filtro_trocado {
        let _ = super::lista_acao::restaurar_se_trocado(
            sessao,
            instalacao,
            &unidade,
            &url_lista,
            (&html_catalogo, &catalogo.mime),
            Estado::Inativo,
        );
    }
    Ok(Resultado {
        unidade,
        id: p.id.to_owned(),
        valores: v,
        previa: !p.confirmar,
        alterado,
        requisicoes: catalogo
            .requisicoes
            .saturating_add(requisicoes_extras)
            .saturating_add(if alterado { 4 } else { 1 }),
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
    } else if r.alterado {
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
