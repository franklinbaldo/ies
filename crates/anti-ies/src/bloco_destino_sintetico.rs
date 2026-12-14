//! WIP privado #876: GET, autocomplete e POST do cadastro sintético no anti-IES.
//! Não é implementação do cliente, não é replay SEI.
use crate::{Estado, Resposta, escapar, parametro_unico, protocolo_sintetico::INFRA_HASH};
use iesei::{
    bloco_destino_sintetico::{self, Cadastro},
    blocos::Tipo,
    instalacao::Instalacao,
};
use rusqlite::{Connection, Transaction, TransactionBehavior};
use std::fmt::Write as _;

pub(crate) const ORIGEM: &str = "https://sei.test/sei";

fn tipo_e_acao(alvo: &str) -> Option<(Tipo, &'static str)> {
    match parametro_unico(alvo, "acao") {
        Some("bloco_assinatura_alterar") => Some((Tipo::Assinatura, "bloco_assinatura_alterar")),
        Some("bloco_interno_alterar") => Some((Tipo::Interno, "bloco_interno_alterar")),
        Some("bloco_reuniao_alterar") => Some((Tipo::Reuniao, "bloco_reuniao_alterar")),
        _ => None,
    }
}

pub(crate) fn cadastro_observado(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    tipo: Tipo,
    numero: &str,
) -> rusqlite::Result<Option<Cadastro>> {
    if instalacao.url_base() != ORIGEM {
        return Ok(None);
    }
    let tx = Transaction::new_unchecked(banco, TransactionBehavior::Deferred)?;
    let cadastro = bloco_destino_sintetico::ler_tipado(&tx, instalacao, cenario, tipo, numero)?;
    tx.commit()?;
    Ok(cadastro)
}

pub(crate) fn grupos_unidade(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Result<Vec<iesei::grupos_bloco::Grupo>, Estado> {
    let Ok(Some(controle)) = iesei::banco_cassettes::ler(banco, instalacao, cenario) else {
        return Ok(Vec::new());
    };
    iesei::grupos_bloco::listar(
        banco,
        iesei::grupos_bloco::Escopo {
            instalacao,
            cenario,
            unidade: controle.unidade.as_str(),
        },
    )
    .map(|opt| opt.unwrap_or_default())
    .map_err(|_| Estado::DadosInsuficientes)
}

pub(crate) fn select_grupo_html(
    selecionado: &str,
    grupos: &[iesei::grupos_bloco::Grupo],
) -> String {
    let mut html = String::from("<select name='selGrupoBloco'>");
    let nenhum_sel = if selecionado == "null" {
        " selected"
    } else {
        ""
    };
    write!(html, "<option value='null'{nenhum_sel}>Nenhum</option>").expect("String");
    let mut achou = selecionado == "null";
    for g in grupos {
        let sel = if g.id == selecionado {
            achou = true;
            " selected"
        } else {
            ""
        };
        write!(
            html,
            "<option value='{}'{sel}>{}</option>",
            escapar(&g.id),
            escapar(&g.nome)
        )
        .expect("String");
    }
    if !achou && !selecionado.is_empty() {
        write!(
            html,
            "<option value='{}' selected>Grupo</option>",
            escapar(selecionado)
        )
        .expect("String");
    }
    html.push_str("</select>");
    html
}

fn pagina(
    acao: &str,
    numero: &str,
    cadastro: &Cadastro,
    grupos: &[iesei::grupos_bloco::Grupo],
) -> String {
    let numero = escapar(numero);
    let descricao = escapar(&cadastro.descricao);
    let grupo_select = select_grupo_html(&cadastro.grupo, grupos);
    // LF sacrificial para a regra de parsing HTML do textarea.
    let mut html = format!(
        "<html><body><form id='frmBlocoCadastro' method='post' action='controlador.php?acao={acao}&amp;acao_origem={acao}&amp;id_bloco={numero}&amp;infra_hash={INFRA_HASH}'>\
         <input type='hidden' name='hdnIdBloco' value='{numero}'>\
         <input type='text' name='txtUnidade' id='txtUnidade'>\
         <input type='hidden' name='hdnIdUnidade' id='hdnIdUnidade' value=''>\
         <textarea id='txtDescricao' name='txtDescricao'>\n{descricao}</textarea>\
         {grupo_select}\
         <input type='hidden' name='hdnUnidades' id='hdnUnidades' value=''>\
         <button type='submit' name='sbmAlterarBloco' value='Salvar'>Salvar</button>\
         <select name='selUnidades' id='selUnidades' multiple>"
    );
    for destino in &cadastro.destinos {
        write!(
            html,
            "<option value='{}'>{}</option>",
            escapar(&destino.id),
            escapar(&destino.nome)
        )
        .expect("String");
    }
    write!(
        html,
        "</select></form><script>objAutoCompletarUnidade = new infraAjaxAutoCompletar('hdnIdUnidade','txtUnidade','controlador_ajax.php?acao_ajax=unidade_auto_completar_outras&infra_hash={INFRA_HASH}');</script></body></html>"
    ).expect("String");
    html
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if instalacao.url_base() != ORIGEM {
        return Resposta::nova(Estado::AcessoNegado);
    }
    if !matches!(metodo, "GET" | "POST") {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some((tipo, acao)) = tipo_e_acao(alvo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let caminho = alvo.split_once('?').map_or(alvo, |(c, _)| c);
    if caminho != "/sei/controlador.php"
        || parametro_unico(alvo, "infra_hash") != Some(INFRA_HASH)
        || (metodo == "GET" && !corpo.is_empty())
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Some(numero) =
        parametro_unico(alvo, "id_bloco").filter(|n| n.bytes().all(|b| b.is_ascii_digit()))
    else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if metodo == "POST" {
        if parametro_unico(alvo, "acao_origem") != Some(acao) {
            return Resposta::nova(Estado::RequisicaoInvalida);
        }
        return confirmar_post(corpo, banco, instalacao, cenario, tipo, acao, numero);
    }
    let grupos = match grupos_unidade(banco, instalacao, cenario) {
        Ok(g) => g,
        Err(estado) => return Resposta::nova(estado),
    };
    match cadastro_observado(banco, instalacao, cenario, tipo, numero) {
        Ok(Some(cadastro)) => Resposta::html(pagina(acao, numero, &cadastro, &grupos)),
        _ => Resposta::nova(Estado::DadosInsuficientes),
    }
}

// Fronteira POST sintética R447. A ordem do cliente é verificada no E2E;
// o servidor admite permutação dos sete nomes literais, não aliases.
const CAMPOS: [&str; 7] = [
    "hdnIdBloco",
    "txtUnidade",
    "hdnIdUnidade",
    "txtDescricao",
    "selGrupoBloco",
    "hdnUnidades",
    "sbmAlterarBloco",
];

fn campos_post(corpo: &str) -> Option<[String; 7]> {
    use crate::processo_envio::{decodificar_formulario, pares};
    let pares = pares(corpo)?;
    if pares.len() != CAMPOS.len() {
        return None;
    }
    let mut valores: [Option<String>; 7] = Default::default();
    for (nome, valor) in pares {
        let indice = CAMPOS.iter().position(|k| *k == nome)?;
        if valores[indice].is_some() {
            return None;
        }
        valores[indice] = Some(decodificar_formulario(valor)?);
    }
    let [
        Some(id),
        Some(txt),
        Some(hdn),
        Some(descricao),
        Some(grupo),
        Some(unidades),
        Some(botao),
    ] = valores
    else {
        return None;
    };
    Some([id, txt, hdn, descricao, grupo, unidades, botao])
}

pub(crate) fn parse_unidades(
    unidades: &str,
) -> Option<Vec<iesei::bloco_destino_sintetico::Destino>> {
    use iesei::bloco_destino_sintetico::Destino;
    let mut destinos = Vec::new();
    if !unidades.is_empty() {
        for item in unidades.split('¥') {
            let (id, nome) = item.split_once('±')?;
            if id.is_empty()
                || !id.bytes().all(|b| b.is_ascii_digit())
                || nome.is_empty()
                || nome.contains('±')
                || destinos.iter().any(|d: &Destino| d.id == id)
            {
                return None;
            }
            destinos.push(Destino {
                id: id.to_owned(),
                nome: nome.to_owned(),
            });
        }
    }
    Some(destinos)
}

pub(crate) fn grupo_permitido(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    grupo: &str,
) -> bool {
    if grupo == "null" {
        return true;
    }
    iesei::banco_cassettes::ler(banco, instalacao, cenario)
        .ok()
        .flatten()
        .and_then(|c| {
            iesei::grupos_bloco::listar(
                banco,
                iesei::grupos_bloco::Escopo {
                    instalacao,
                    cenario,
                    unidade: c.unidade.as_str(),
                },
            )
            .ok()
            .flatten()
        })
        .is_some_and(|grupos| grupos.iter().any(|g| g.id == grupo))
}

fn pedido_post(corpo: &str, tipo: Tipo, numero: &str) -> Option<Cadastro> {
    let [id, txt, hdn, descricao, grupo, unidades, botao] = campos_post(corpo)?;
    if id != numero
        || !txt.is_empty()
        || !hdn.is_empty()
        || botao != "Salvar"
        || grupo.is_empty()
        || descricao.trim().is_empty()
    {
        return None;
    }
    if tipo == Tipo::Interno && !unidades.is_empty() {
        return None;
    }
    let destinos = parse_unidades(&unidades)?;
    Some(Cadastro {
        descricao,
        grupo,
        destinos,
    })
}

// Reutiliza o catálogo sintético de unidades já persistido, sem criar outra
// tabela ou duplicar o parser de formulário. Escopo = unidade observada.
pub(crate) fn catalogo(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> rusqlite::Result<Option<Vec<iesei::grupos_envio::Membro>>> {
    if instalacao.url_base() != ORIGEM {
        return Ok(None);
    }
    let Some(controle) = iesei::banco_cassettes::ler(banco, instalacao, cenario)
        .map_err(|_| rusqlite::Error::InvalidQuery)?
    else {
        return Ok(None);
    };
    iesei::grupos_envio::unidades(
        banco,
        iesei::grupos_envio::Escopo {
            instalacao,
            cenario,
            unidade: controle.unidade.as_str(),
        },
    )
}

pub(crate) fn autocompletar(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    use crate::processo_envio::{decodificar_formulario, pares};
    if instalacao.url_base() != ORIGEM {
        return Resposta::nova(Estado::AcessoNegado);
    }
    if alvo.split_once('?').map_or(alvo, |(c, _)| c) != "/sei/controlador_ajax.php"
        || parametro_unico(alvo, "acao_ajax") != Some("unidade_auto_completar_outras")
        || parametro_unico(alvo, "infra_hash") != Some(INFRA_HASH)
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    if metodo != "POST" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some(campos) = pares(corpo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let [("palavras_pesquisa", valor)] = campos.as_slice() else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let Some(termo) = decodificar_formulario(valor).filter(|s| !s.trim().is_empty()) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let Ok(Some(oferecidos)) = catalogo(banco, instalacao, cenario) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let termo = termo.to_lowercase();
    let mut xml = String::from("<itens>");
    for membro in oferecidos {
        if membro.nome.to_lowercase().contains(&termo) {
            write!(
                xml,
                "<item id='{}' descricao='{}'/>",
                escapar(&membro.id),
                escapar(&membro.nome)
            )
            .expect("String");
        }
    }
    xml.push_str("</itens>");
    Resposta {
        estado: Estado::Ok,
        tipo_conteudo: "application/xml; charset=utf-8",
        corpo: xml,
        localizacao: None,
        corpo_binario: None,
    }
}

// O catálogo independente valida quaisquer novos destinos enviados no formulário.
fn confirmar_post(
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    tipo: Tipo,
    acao: &str,
    numero: &str,
) -> Resposta {
    use iesei::bloco_destino_sintetico::Confirmacao;
    if instalacao.url_base() != ORIGEM {
        return Resposta::nova(Estado::AcessoNegado);
    }
    let Some(pedido) = pedido_post(corpo, tipo, numero) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let grupo_existente = cadastro_observado(banco, instalacao, cenario, tipo, numero)
        .ok()
        .flatten()
        .is_some_and(|c| c.grupo == pedido.grupo);
    if !grupo_existente && !grupo_permitido(banco, instalacao, cenario, &pedido.grupo) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let catalogo = if tipo == Tipo::Interno {
        Vec::new()
    } else {
        let Ok(oferecidos) = catalogo(banco, instalacao, cenario) else {
            return Resposta::nova(Estado::DadosInsuficientes);
        };
        oferecidos
            .unwrap_or_default()
            .into_iter()
            .map(|m| bloco_destino_sintetico::Destino {
                id: m.id,
                nome: m.nome,
            })
            .collect()
    };
    match bloco_destino_sintetico::alterar_tipado(
        banco, instalacao, cenario, tipo, numero, &pedido, &catalogo,
    ) {
        Ok(Confirmacao::Acrescentado) => Resposta::redirecionar(format!(
            "controlador.php?acao={}&acao_origem={acao}&infra_hash={INFRA_HASH}",
            tipo.acao()
        )),
        Ok(
            Confirmacao::FormularioObsoleto
            | Confirmacao::DestinoInvalido
            | Confirmacao::EstadoNaoGerado,
        ) => Resposta::nova(Estado::RequisicaoInvalida),
        Ok(Confirmacao::CadastroIndisponivel) | Err(_) => {
            Resposta::nova(Estado::DadosInsuficientes)
        }
    }
}
