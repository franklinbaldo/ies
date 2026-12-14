//! Leitura Web de atribuições da unidade (`procedimento_atribuicao_listar`).
use super::{
    ErroLista, ListaUsuario, OfertaUsuario, ProcessoAtribuido, UsuarioAtribuido,
    extrair_ofertas_controle, ler_pagina, paginar,
};
use crate::colheita_do_controle::Colheita;
use crate::configuracao;
use crate::formulario_web::{
    ErroSubmissaoFormulario, RespostaDoEnvio, TelaServida, enviar_submissao_via,
};
use crate::indice_local::{self, IndiceLocal};
use crate::instalacao::Instalacao;
use crate::legenda::Faixa;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::relogin_cli::{self, FalhaDaLeitura, NotaDoRelogin};
use crate::sessao_login::{ControleDoRelogin, Relogado};
use crate::tela_html::HtmlServido;
use crate::transporte::{
    FalhaTransporte,
    contagem::ContagemDeRequisicoes,
    envio_post::{TelaDoControle, ler_tela_contada},
    sessao::ReferenciasDaSessao,
};
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use crate::{controle_reconhecido, relogin_cli::somar};
use serde::Serialize;
use std::collections::HashSet;

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
enum ErroLeitura {
    Transporte(#[from] FalhaTransporte),
    Controle(#[from] crate::erro_web::ErroCaixa),
    Lista(#[from] ErroLista),
    Submissao(#[from] ErroSubmissaoFormulario),
    CodificacaoNaoReconhecida,
    PaginacaoRedirecionada,
    UnidadeDiferenteDaSolicitada,
    UsuarioNaoEncontrado,
    UsuarioAmbiguo,
}

impl ErroLeitura {
    fn sessao_encerrada(&self) -> bool {
        matches!(self, Self::Transporte(erro) if erro.sessao_encerrada())
            || matches!(
                self,
                Self::Submissao(erro) if erro.sessao_encerrada()
            )
    }
}

#[derive(Serialize)]
struct ResumoUsuario {
    #[serde(flatten)]
    usuario: UsuarioAtribuido,
    total_declarado: usize,
    total_observado: usize,
}

struct LeituraAtribuicoes {
    unidade: String,
    usuario: Option<UsuarioAtribuido>,
    usuarios: Option<Vec<ResumoUsuario>>,
    total_declarado: usize,
    total_observado: usize,
    faixa_observada: Option<Faixa>,
    atribuicoes: Vec<ProcessoAtribuido>,
    requisicoes: u8,
}

fn escolher_oferta<'a>(
    ofertas: &'a [OfertaUsuario],
    pedido: &str,
) -> Result<&'a OfertaUsuario, ErroLeitura> {
    let limpo = pedido.split_whitespace().collect::<Vec<_>>().join(" ");
    let por_id: Vec<_> = ofertas.iter().filter(|o| o.usuario.id == limpo).collect();
    match por_id.as_slice() {
        [unico] => return Ok(*unico),
        [] => {}
        _ => return Err(ErroLeitura::UsuarioAmbiguo),
    }
    let por_sigla: Vec<_> = ofertas
        .iter()
        .filter(|o| o.usuario.sigla.eq_ignore_ascii_case(&limpo))
        .collect();
    match por_sigla.as_slice() {
        [unico] => return Ok(*unico),
        [] => {}
        _ => return Err(ErroLeitura::UsuarioAmbiguo),
    }
    let por_nome: Vec<_> = ofertas
        .iter()
        .filter(|o| !o.usuario.nome.is_empty() && o.usuario.nome.eq_ignore_ascii_case(&limpo))
        .collect();
    match por_nome.as_slice() {
        [unico] => Ok(*unico),
        [] => Err(ErroLeitura::UsuarioNaoEncontrado),
        _ => Err(ErroLeitura::UsuarioAmbiguo),
    }
}

fn postar_pagina(
    instalacao: &Instalacao,
    tela: &TelaDoControle,
    unidade: &str,
    cookie: &crate::transporte::sessao::CookieDaSessao,
    pagina_destino: usize,
    contagem: &mut ContagemDeRequisicoes,
) -> Result<HtmlServido, ErroLeitura> {
    let codificacao =
        codificacao_da_tela(&tela.mime).ok_or(ErroLeitura::CodificacaoNaoReconhecida)?;
    let servida = TelaServida {
        url: &tela.url,
        html: &tela.html,
        codificacao,
    };
    let submissao = paginar(instalacao, &servida, unidade, pagina_destino)?;
    let resposta = enviar_submissao_via(submissao, cookie, |post, c| {
        contagem.registrar();
        EnvioHttps.post(post, c)
    })?;
    match resposta {
        RespostaDoEnvio::Html(html) => Ok(html),
        RespostaDoEnvio::Redirecionamento(_) => Err(ErroLeitura::PaginacaoRedirecionada),
    }
}

fn restaurar_primeira_pagina(
    instalacao: &Instalacao,
    tela: &TelaDoControle,
    unidade: &str,
    cookie: &crate::transporte::sessao::CookieDaSessao,
    contagem: &mut ContagemDeRequisicoes,
) {
    let Ok(codificacao) =
        codificacao_da_tela(&tela.mime).ok_or(ErroLeitura::CodificacaoNaoReconhecida)
    else {
        return;
    };
    let servida = TelaServida {
        url: &tela.url,
        html: &tela.html,
        codificacao,
    };
    let Ok(submissao) = crate::formulario_web::derivar_submissao(
        &super::PAGINAR,
        instalacao,
        &servida,
        Some(unidade),
        &[(super::PAGINA_OCULTA, "0")],
    ) else {
        return;
    };
    let _ = enviar_submissao_via(submissao, cookie, |post, c| {
        contagem.registrar();
        EnvioHttps.post(post, c)
    });
}

fn ler_usuario_completo(
    sessao: &ReferenciasDaSessao,
    instalacao: &Instalacao,
    unidade: &str,
    oferta: &OfertaUsuario,
    pagina: Option<u32>,
    todas: bool,
    contagem: &mut ContagemDeRequisicoes,
) -> Result<ListaUsuario, ErroLeitura> {
    let tela1 = ler_tela_contada(sessao, &oferta.url, contagem)?;
    let pag1 = ler_pagina(&tela1.html, unidade, &oferta.usuario, 1)?;
    if todas {
        let mut processos = pag1.processos;
        let mut vistos: HashSet<String> =
            processos.iter().map(|p| p.id.as_str().to_owned()).collect();
        let total_declarado = pag1.total_declarado;
        let mut pagina_atual = 1usize;
        let mut tela_corrente = tela1;
        while processos.len() < total_declarado {
            let destino = pagina_atual + 1;
            let html_nova = postar_pagina(
                instalacao,
                &tela_corrente,
                unidade,
                sessao.cookie(),
                destino,
                contagem,
            )?;
            let lida = ler_pagina(&html_nova, unidade, &pag1.usuario, destino)?;
            if lida.total_declarado != total_declarado {
                return Err(ErroLista::ContagemDivergente.into());
            }
            for item in lida.processos {
                if !vistos.insert(item.id.as_str().to_owned()) {
                    return Err(ErroLista::ProcessoRepetido.into());
                }
                processos.push(item);
            }
            tela_corrente.html = html_nova;
            pagina_atual = destino;
        }
        if pagina_atual > 1 {
            restaurar_primeira_pagina(
                instalacao,
                &tela_corrente,
                unidade,
                sessao.cookie(),
                contagem,
            );
        }
        let obs = processos.len();
        return Ok(ListaUsuario {
            usuario: pag1.usuario,
            total_declarado,
            total_observado: obs,
            faixa_observada: (obs > 0).then_some(Faixa {
                inicio: 1,
                fim: obs,
            }),
            processos,
        });
    }
    let pagina_alvo = pagina.unwrap_or(1) as usize;
    if pagina_alvo == 1 {
        return Ok(pag1);
    }
    let html_alvo = postar_pagina(
        instalacao,
        &tela1,
        unidade,
        sessao.cookie(),
        pagina_alvo,
        contagem,
    )?;
    ler_pagina(&html_alvo, unidade, &pag1.usuario, pagina_alvo).map_err(ErroLeitura::from)
}

fn ler_web(
    arquivos: &configuracao::ArquivosDeAcesso,
    indice: &IndiceLocal,
    unidade_esperada: Option<&str>,
    usuario: Option<&str>,
    pagina: Option<u32>,
    todas: bool,
    controle_login: Option<&ControleDoRelogin>,
) -> Result<LeituraAtribuicoes, ErroLeitura> {
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let instalacao =
        Instalacao::interpretar(sessao.origem()).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    let colheita = Colheita::das_referencias(indice, &sessao);
    let mut contagem = ContagemDeRequisicoes::default();
    let controle = relogin_cli::tela_do_controle_via(&sessao, controle_login, || {
        ler_tela_contada(&sessao, sessao.url_do_controle(), &mut contagem)
    })?;
    let unidade = controle_reconhecido::unidade_do_controle(&controle.html)?;
    if unidade_esperada.is_some_and(|esp| esp != unidade) {
        return Err(ErroLeitura::UnidadeDiferenteDaSolicitada);
    }
    colheita.colher(&controle.html, Some(&controle.mime));
    let mut ofertas = extrair_ofertas_controle(&instalacao, &controle.url, &controle.html);

    if let Some(pedido) = usuario {
        let escolhida = escolher_oferta(&ofertas, pedido)?;
        let lida = ler_usuario_completo(
            &sessao,
            &instalacao,
            &unidade,
            escolhida,
            pagina,
            todas,
            &mut contagem,
        )?;
        return Ok(LeituraAtribuicoes {
            unidade,
            usuario: Some(lida.usuario),
            usuarios: None,
            total_declarado: lida.total_declarado,
            total_observado: lida.total_observado,
            faixa_observada: lida.faixa_observada,
            atribuicoes: lida.processos,
            requisicoes: contagem.total_u8(),
        });
    }

    ofertas.sort_by(|a, b| {
        a.usuario
            .sigla
            .cmp(&b.usuario.sigla)
            .then_with(|| a.usuario.id.cmp(&b.usuario.id))
    });
    let mut usuarios = Vec::with_capacity(ofertas.len());
    let mut atribuicoes = Vec::new();
    let mut total_declarado = 0usize;
    let mut total_observado = 0usize;
    for oferta in &ofertas {
        let lida = ler_usuario_completo(
            &sessao,
            &instalacao,
            &unidade,
            oferta,
            None,
            false,
            &mut contagem,
        )?;
        total_declarado += lida.total_declarado;
        total_observado += lida.total_observado;
        usuarios.push(ResumoUsuario {
            usuario: lida.usuario,
            total_declarado: lida.total_declarado,
            total_observado: lida.total_observado,
        });
        atribuicoes.extend(lida.processos);
    }
    Ok(LeituraAtribuicoes {
        unidade,
        usuario: None,
        usuarios: Some(usuarios),
        total_declarado,
        total_observado,
        faixa_observada: None,
        atribuicoes,
        requisicoes: contagem.total_u8(),
    })
}

pub(crate) fn executar(
    unidade: Option<&str>,
    json_mode: bool,
    usuario: Option<&str>,
    pagina: Option<u32>,
    todas: bool,
) -> anyhow::Result<()> {
    let arquivos = configuracao::arquivos_de_acesso()?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let (leitura, nota): (LeituraAtribuicoes, Option<NotaDoRelogin>) =
        relogin_cli::ler_reusando_controle(
            &arquivos,
            &indice,
            unidade,
            ErroLeitura::sessao_encerrada,
            || ler_web(&arquivos, &indice, unidade, usuario, pagina, todas, None),
            |relogado| match relogado {
                Relogado::LoginRealizado { controle, .. } => Some(ler_web(
                    &arquivos,
                    &indice,
                    unidade,
                    usuario,
                    pagina,
                    todas,
                    Some(&controle),
                )),
                Relogado::GeracaoJaTrocada => None,
            },
        )
        .map_err(|falha| match falha {
            FalhaDaLeitura::Relogin(erro) => anyhow::Error::new(erro),
            FalhaDaLeitura::Leitura { erro, nota } => {
                let err = anyhow::Error::new(erro);
                match nota {
                    Some(n) => err.context(relogin_cli::LeituraRefeitaAposRelogin(n)),
                    None => err,
                }
            }
        })?;
    let requisicoes = somar(leitura.requisicoes, nota.as_ref());
    if json_mode {
        #[derive(Serialize)]
        struct Saida<'a> {
            unidade: &'a str,
            origem: &'static str,
            requisicoes: u8,
            #[serde(skip_serializing_if = "Option::is_none")]
            usuario: Option<&'a UsuarioAtribuido>,
            #[serde(skip_serializing_if = "Option::is_none")]
            usuarios: Option<&'a Vec<ResumoUsuario>>,
            total_declarado: usize,
            total_observado: usize,
            #[serde(skip_serializing_if = "Option::is_none")]
            faixa_observada: Option<&'a Faixa>,
            atribuicoes: &'a [ProcessoAtribuido],
        }
        let mut valor = serde_json::to_value(Saida {
            unidade: &leitura.unidade,
            origem: "web",
            requisicoes,
            usuario: leitura.usuario.as_ref(),
            usuarios: leitura.usuarios.as_ref(),
            total_declarado: leitura.total_declarado,
            total_observado: leitura.total_observado,
            faixa_observada: leitura.faixa_observada.as_ref(),
            atribuicoes: &leitura.atribuicoes,
        })?;
        relogin_cli::anotar(&mut valor, nota.as_ref());
        indice_local::anexar_avisos(&mut valor, &indice);
        println!("{}", serde_json::to_string_pretty(&valor)?);
    } else {
        relogin_cli::avisar(false, nota.as_ref());
        indice_local::avisar_no_texto(&indice);
        println!(
            "IES: atribuições em {} — {} processo(s) ({} declarados); {requisicoes} requisição(ões).",
            leitura.unidade, leitura.total_observado, leitura.total_declarado
        );
        for item in &leitura.atribuicoes {
            println!(
                "{} | {} | {} | {}",
                item.numero.as_str(),
                item.usuario_sigla,
                item.id.as_str(),
                item.tipo
            );
        }
    }
    Ok(())
}
