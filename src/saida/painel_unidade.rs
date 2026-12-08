use std::fmt::Write as _;

use iesei::unidade_painel::Quadro;

use super::{ListaObservada, identificador_em_comando};
use crate::dominio::{Categoria, Processo};
use crate::instalacao::Instalacao;
use crate::paginas::FaixaObservada;

pub(crate) fn quadros(instalacao: &Instalacao, unidade: &str, quadros: &[Quadro]) -> String {
    let mut texto = format!(
        "Painel de controle da unidade {unidade}\nInstalação: {}",
        instalacao.url_base()
    );
    for quadro in quadros {
        let _ = write!(
            texto,
            "\n\n{}\n{} | {}",
            quadro.titulo,
            quadro.rotulo,
            quadro.colunas.join(" | ")
        );
        if quadro.linhas.is_empty() {
            texto.push_str("\nSem registros neste quadro.");
        }
        for linha in &quadro.linhas {
            if linha.valores.is_empty() {
                let _ = write!(texto, "\n! Aviso do SEI: {}", linha.rotulo);
            } else {
                let _ = write!(texto, "\n{} | {}", linha.rotulo, linha.valores.join(" | "));
            }
        }
    }
    texto.push_str("\n\nAbrir a caixa: ies unidade recebidos ou ies unidade gerados");
    texto
}

pub(crate) fn caixa(
    instalacao: &Instalacao,
    categoria: Categoria,
    lista: &ListaObservada<'_, Processo>,
) -> String {
    let unidade = lista.unidade.unwrap_or("não informada");
    let total = lista.total_declarado;
    let rotulo = match categoria {
        Categoria::Recebidos => "Processos recebidos",
        Categoria::Gerados => "Processos gerados",
    };
    let mut texto = format!(
        "{rotulo} na unidade {unidade}\nInstalação: {}\nTotal publicado pelo SEI: {total}",
        instalacao.url_base()
    );
    if total == 0 {
        texto.push_str("\nCaixa vazia para esta categoria.");
        return texto;
    }

    if let FaixaObservada::Lidas { inicio, fim } = lista.faixa_observada {
        let _ = write!(texto, "\nFaixa lida: {inicio}–{fim} de {total}");
    }
    if lista.processos.len() < total {
        let _ = write!(
            texto,
            "\n! Leitura parcial: {} de {total} processos nesta resposta. Para outra página: ies unidade {} --pagina N",
            lista.processos.len(),
            categoria.rotulo()
        );
    }
    for processo in lista.processos {
        let numero = processo.numero.replace(char::is_control, "�");
        let _ = write!(texto, "\n- {numero}");
        if processo.sigiloso {
            texto.push_str(" [sigiloso]");
        }
        if !processo.visualizado {
            texto.push_str(" [não visualizado]");
        }
        if identificador_em_comando(&numero) {
            let _ = write!(texto, " · ies processo {numero}");
        }
    }
    texto
}
