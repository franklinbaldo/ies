//! Argumentos e apresentação da duplicação seletiva de processo.
use super::Documento;
use super::confirmacao::ProcessoDuplicado;
use crate::indice_local::IndiceLocal;

#[derive(Debug, clap::Args)]
pub(crate) struct ArgsDuplicar {
    #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
    pub(super) numero: crate::processo::NumeroProcesso,
    /// Número SEI do documento a copiar (repetível para vários documentos).
    #[arg(
        long = "documento",
        required = true,
        value_name = "NUMERO",
        value_parser = clap::builder::NonEmptyStringValueParser::new()
    )]
    pub(super) documentos: Vec<String>,
    /// Interessado único a associar ao processo duplicado (opcional).
    #[arg(
        long = "interessado",
        value_name = "NOME",
        value_parser = crate::pesquisa_web::filtros::texto_da_cli
    )]
    pub(super) interessado: Option<String>,
    /// Copiar relacionamentos do processo de origem para a cópia.
    #[arg(long = "com-relacionados")]
    pub(super) com_relacionados: bool,
    #[arg(long)]
    pub(super) confirmar: bool,
}

pub(super) struct OpcoesDaSaida<'a> {
    pub(super) interessado: Option<&'a (String, String)>,
    pub(super) com_relacionados: bool,
    pub(super) requisicoes: u8,
}

pub(super) fn imprimir(
    json: bool,
    nup: &str,
    id: &str,
    escolhidos: &[&Documento],
    novo: Option<&ProcessoDuplicado>,
    opcoes: &OpcoesDaSaida<'_>,
    indice: &IndiceLocal,
) {
    let primeiro = escolhidos[0];
    if json {
        let itens_origem: Vec<_> = escolhidos
            .iter()
            .map(|doc| {
                serde_json::json!({
                    "documento": doc.numero,
                    "id_documento": doc.id,
                    "nome": doc.nome,
                })
            })
            .collect();
        let mut valor = serde_json::json!({
            "nup": nup,
            "id_procedimento": id,
            "documento": primeiro.numero,
            "id_documento": primeiro.id,
            "nome": primeiro.nome,
            "documentos": itens_origem,
            "confirmado": novo.is_some(),
            "origem": "web",
            "requisicoes": opcoes.requisicoes,
        });
        if let Some((id_int, nome_int)) = opcoes.interessado {
            valor["interessado"] = serde_json::json!({
                "id": id_int,
                "nome": nome_int,
            });
        }
        if opcoes.com_relacionados {
            valor["com_relacionados"] = serde_json::json!(true);
        }
        if let Some(novo) = novo {
            valor["novo_nup"] = serde_json::json!(novo.nup);
            valor["novo_id_procedimento"] = serde_json::json!(novo.id);
            valor["novo_documento"] = serde_json::json!(novo.numero_da_copia);
            valor["novo_id_documento"] = serde_json::json!(novo.id_da_copia);
            valor["novos_documentos"] = serde_json::json!(
                novo.documentos
                    .iter()
                    .map(|doc| {
                        serde_json::json!({
                            "documento": doc.numero,
                            "id_documento": doc.id,
                            "nome": doc.nome,
                        })
                    })
                    .collect::<Vec<_>>()
            );
        }
        crate::indice_local::anexar_avisos(&mut valor, indice);
        println!("{valor}");
    } else if let Some(novo) = novo {
        let lista = novo
            .documentos
            .iter()
            .map(|d| d.numero.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        if novo.documentos.len() == 1 {
            println!("Processo {} criado com o documento {lista}.", novo.nup);
        } else {
            println!("Processo {} criado com os documentos {lista}.", novo.nup);
        }
    } else if escolhidos.len() == 1 {
        println!(
            "Prévia: duplicar {} com {} ({}). Nenhuma duplicação enviada.",
            nup, primeiro.numero, primeiro.nome
        );
    } else {
        let lista = escolhidos
            .iter()
            .map(|doc| format!("{} ({})", doc.numero, doc.nome))
            .collect::<Vec<_>>()
            .join(", ");
        println!("Prévia: duplicar {nup} com [{lista}]. Nenhuma duplicação enviada.");
    }
}
