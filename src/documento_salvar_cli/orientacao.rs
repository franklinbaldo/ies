//! Orientação de recuperação sem repetir uma escrita de efeito incerto.
use super::ErroSalvarNoSei;

pub(super) fn erro(falha: ErroSalvarNoSei) -> anyhow::Error {
    let contexto = match &falha {
        ErroSalvarNoSei::EdicaoNaoComprovada => Some(
            "EdicaoNaoComprovada: efeito incerto; não repita --confirmar. Use `ies documento listar-versoes DOC` e `ies documento DOC --sem-cache --saida DIR`, na mesma unidade. Crie um DIR novo e preserve as cópias locais. Compare a versão atual com a edição local; se houver versão posterior à tentativa, leia também a versão tentada com `ies documento DOC --versao N --sem-cache --saida DIR` (N é a versão editada).",
        ),
        ErroSalvarNoSei::ReleituraFalhou(_) => Some(
            "ReleituraFalhou: efeito incerto; não repita --confirmar. Use `ies documento listar-versoes DOC` e `ies documento DOC --sem-cache --saida DIR`, na mesma unidade. Crie um DIR novo e preserve as cópias locais. Compare a versão atual com a edição local; se houver versão posterior à tentativa, leia também a versão tentada com `ies documento DOC --versao N --sem-cache --saida DIR` (N é a versão editada).",
        ),
        ErroSalvarNoSei::ReleituraDoEditorFalhou(_) => Some(
            "ReleituraDoEditorFalhou: efeito incerto; não repita --confirmar. Use `ies documento listar-versoes DOC` e `ies documento DOC --sem-cache --saida DIR`, na mesma unidade. Crie um DIR novo e preserve as cópias locais. Compare a versão atual com a edição local; se houver versão posterior à tentativa, leia também a versão tentada com `ies documento DOC --versao N --sem-cache --saida DIR` (N é a versão editada).",
        ),
        ErroSalvarNoSei::SecoesVizinhasNaoComprovadas { .. } => Some(
            "SecoesVizinhasNaoComprovadas: seção principal persistida; vizinhas não comprovadas. Antes de decidir, não repita --confirmar. Use `ies documento listar-versoes DOC` e `ies documento DOC --sem-cache --saida DIR`, na mesma unidade. Crie um DIR novo, preserve as cópias locais e confira as seções vizinhas no SEI. Compare a versão atual com a edição local; se houver versão posterior à tentativa, leia também a versão tentada com `ies documento DOC --versao N --sem-cache --saida DIR` (N é a versão editada).",
        ),
        _ => None,
    };
    let erro = anyhow::Error::new(falha);
    match contexto {
        Some(contexto) => erro.context(contexto),
        None => erro,
    }
}

#[cfg(test)]
mod tests {
    use super::super::nativo::ErroEditorNativo;
    use super::*;
    use crate::transporte::FalhaTransporte;

    #[test]
    fn orienta_sem_perder_nome_tipado_e_distingue_prova_parcial() {
        let casos = [
            (
                ErroSalvarNoSei::EdicaoNaoComprovada,
                "EdicaoNaoComprovada:",
                "efeito incerto",
            ),
            (
                ErroSalvarNoSei::ReleituraFalhou(FalhaTransporte::Rede),
                "ReleituraFalhou:",
                "efeito incerto",
            ),
            (
                ErroSalvarNoSei::ReleituraDoEditorFalhou(ErroEditorNativo::Tela(
                    FalhaTransporte::Rede,
                )),
                "ReleituraDoEditorFalhou:",
                "efeito incerto",
            ),
            (
                ErroSalvarNoSei::SecoesVizinhasNaoComprovadas {
                    versao_principal: 3,
                },
                "SecoesVizinhasNaoComprovadas:",
                "seção principal persistida",
            ),
        ];
        for (falha, prefixo, fato) in casos {
            let erro = erro(falha);
            let texto = format!("{erro:?}");
            assert!(texto.starts_with(prefixo));
            assert!(texto.contains(fato));
            assert!(texto.to_lowercase().contains("não repita --confirmar"));
            assert!(texto.contains("ies documento listar-versoes DOC"));
            assert!(texto.contains("ies documento DOC --sem-cache --saida DIR"));
            assert!(texto.contains("ies documento DOC --versao N --sem-cache --saida DIR"));
            assert!(texto.contains("N é a versão editada"));
            assert!(texto.contains("mesma unidade"));
            assert!(texto.contains("DIR novo"));
            assert!(texto.contains("preserve as cópias locais"));
            assert!(erro.downcast_ref::<ErroSalvarNoSei>().is_some());
            if prefixo.starts_with("Releitura") {
                assert!(erro.chain().any(|causa| {
                    causa.downcast_ref::<FalhaTransporte>() == Some(&FalhaTransporte::Rede)
                }));
            }
        }
        let anterior = erro(ErroSalvarNoSei::VersaoAlterada);
        assert_eq!(format!("{anterior:?}"), "VersaoAlterada");
        let pre_post = erro(ErroSalvarNoSei::EditorNaoServido(FalhaTransporte::Rede));
        let texto = format!("{pre_post:?}");
        assert!(texto.starts_with("EditorNaoServido"));
        assert!(!texto.contains("não repita --confirmar"));
        assert!(!texto.contains("listar-versoes"));
        assert!(pre_post.chain().any(|causa| {
            causa.downcast_ref::<FalhaTransporte>() == Some(&FalhaTransporte::Rede)
        }));
    }
}
