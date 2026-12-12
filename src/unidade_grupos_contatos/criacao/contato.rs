//! Seleciona o contato existente oferecido pelo autocomplete do cadastro.
use super::super::consulta::{Contato, limpo};
use super::super::web::Contexto;
use crate::acao_do_sei::AcaoAjaxDoSei;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    CodificacaoDaTela, ConsultaAjax, EfeitoAvaliado, SubmissaoDerivada, TelaServida,
    derivar_consulta_ajax,
};
use crate::instalacao::Instalacao;
use crate::visao_do_controle::EnvioDoControle;
use anyhow::{Context, ensure};

const AUTOCOMPLETAR: ConsultaAjax = ConsultaAjax {
    acao_ajax: AcaoAjaxDoSei::ContatoAutoCompletarContextoRi1225,
    campos: &["palavras_pesquisa"],
    efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
        evidencia: "ciclos de grupo de contatos, XML da interação 7 e contato relido na 10",
    },
};
const INICIALIZADOR: &str =
    "objAutoCompletarContato = new infraAjaxAutoCompletar('hdnIdContato','txtContato','";
const LUPA: &str = "objLupaContatos = new infraLupaSelect('selContatos','hdnContatos',";
const CONSULTA: &str =
    "return 'palavras_pesquisa='+encodeURIComponent(document.getElementById('txtContato').value);";
const ADICAO: &str =
    "objLupaContatos.adicionar(id,descricao,document.getElementById('txtContato'));";

pub(in crate::unidade_grupos_contatos) fn preparar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    termo: &str,
) -> anyhow::Result<SubmissaoDerivada> {
    let mut urls = tela
        .html
        .lines()
        .map(str::trim)
        .filter_map(|linha| linha.strip_prefix(INICIALIZADOR))
        .filter_map(|linha| linha.strip_suffix("');"));
    let url = urls.next().context("AutocompleteDosContatosAusente")?;
    let pagina = tela.html.as_str();
    ensure!(
        urls.next().is_none()
            && pagina.contains(LUPA)
            && pagina.contains(CONSULTA)
            && pagina.contains(ADICAO),
        "AutocompleteDosContatosDivergente"
    );
    let contexto =
        Contexto::do_controle(instalacao, tela.url).context("CadastroDeContatosSemContexto")?;
    let (_, query) = url
        .split_once('?')
        .context("AutocompleteDosContatosSemConsulta")?;
    ensure!(
        contexto.confere_parametros(&ConsultaDoControlador::ler(query)?),
        "AutocompleteDeOutraUnidade"
    );
    let consulta = TelaServida {
        url: tela.url,
        html: tela.html,
        codificacao: CodificacaoDaTela::Utf8,
    };
    Ok(derivar_consulta_ajax(
        &AUTOCOMPLETAR,
        instalacao,
        &consulta,
        url,
        &[("palavras_pesquisa", termo)],
    )?)
}

pub(in crate::unidade_grupos_contatos) fn escolher(
    termo: &str,
    itens: &[(String, String)],
) -> anyhow::Result<Contato> {
    let mut candidatos = itens
        .iter()
        .filter(|(_, nome)| nome_corresponde(termo, nome));
    let (id, nome) = candidatos.next().context("ContatoNaoOferecido")?;
    ensure!(
        candidatos.next().is_none()
            && super::super::exclusao::id_lexical(id).is_ok()
            && !nome.contains(['±', '¥']),
        "ContatoAmbiguoOuInvalido"
    );
    Ok(Contato {
        id: id.clone(),
        nome: nome.clone(),
    })
}

pub(in crate::unidade_grupos_contatos) fn nome_corresponde(termo: &str, rotulo: &str) -> bool {
    let termo = limpo(termo).to_lowercase();
    let rotulo = limpo(rotulo);
    rotulo.to_lowercase() == termo
        || rotulo
            .strip_suffix(')')
            .and_then(|s| s.rsplit_once(" ("))
            .is_some_and(|(nome, sigla)| {
                (2..=12).contains(&sigla.len())
                    && sigla
                        .bytes()
                        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
                    && nome.to_lowercase() == termo
            })
}

fn sem_diacriticos(texto: &str) -> String {
    let mut out = String::with_capacity(texto.len());
    for c in texto.chars() {
        let folded = match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'A',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'É' | 'È' | 'Ê' | 'Ë' => 'E',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'Í' | 'Ì' | 'Î' | 'Ï' => 'I',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'O',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'Ú' | 'Ù' | 'Û' | 'Ü' => 'U',
            'ç' => 'c',
            'Ç' => 'C',
            'ñ' => 'n',
            'Ñ' => 'N',
            _ => c,
        };
        out.push(folded);
    }
    out
}

fn consulta_alternativa(termo: &str) -> Option<String> {
    let limpo = limpo(termo);
    let base = limpo
        .strip_suffix(')')
        .and_then(|s| s.rsplit_once(" ("))
        .filter(|(_, sigla)| {
            (2..=12).contains(&sigla.len())
                && sigla
                    .bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        })
        .map_or(limpo.as_str(), |(nome, _)| nome);
    let alternativa = sem_diacriticos(base);
    (alternativa != termo && !alternativa.is_empty()).then_some(alternativa)
}

pub(in crate::unidade_grupos_contatos) fn consultar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    termo: &str,
    cookie: &str,
    envio: &mut impl EnvioDoControle,
) -> anyhow::Result<Contato> {
    let consulta = preparar(instalacao, tela, termo)?;
    let mut itens =
        crate::processo_enviar::ler_resposta_da_consulta(envio.post(consulta, cookie)?)?;
    if itens.is_empty()
        && let Some(alternativa) = consulta_alternativa(termo)
    {
        let consulta = preparar(instalacao, tela, &alternativa)?;
        itens = crate::processo_enviar::ler_resposta_da_consulta(envio.post(consulta, cookie)?)?;
    }
    escolher(termo, &itens)
}

#[cfg(test)]
mod testes {
    use super::consulta_alternativa;

    #[test]
    fn alternativa_remove_diacriticos_e_sigla_final() {
        assert_eq!(
            consulta_alternativa("Academia Brasileira de Ciências").as_deref(),
            Some("Academia Brasileira de Ciencias")
        );
        assert_eq!(
            consulta_alternativa("Administração Central (ADCENTRAL)").as_deref(),
            Some("Administracao Central")
        );
        assert_eq!(consulta_alternativa("Banco Central do Brasil"), None);
    }
}
