---
type: SEIObservation
title: Criação de processo com corpo do POST e releitura em Goiás
description: Sessão de treinamento com captura do formulário enviado, redirecionamento e releitura independente
---

# Criação de processo em Goiás

Em 2026-12-06, a sessão manual no SEI de treinamento de Goiás 5.0.3,
na unidade CGE/GETEC-18153, criou um processo sintético público do tipo
`Ação de Controle de Patrimônio`. A especificação distinguia a coleta
das outras criações. O formulário já oferecia um assunto e a sessão
deixou a lista de interessados vazia.

| Etapa | Resultado observado |
| --- | --- |
| Prévia | Formulário `frmProcedimentoCadastro`, nível público e ação `procedimento_gerar` |
| Envio | Um POST `application/x-www-form-urlencoded` de 724 bytes |
| Resposta | HTTP 302 para `procedimento_trabalhar` com a identidade do novo processo |
| Árvore | GET `procedimento_visualizar`, HTTP 200, com o NUP do mesmo processo |
| Cadastro | GET `procedimento_alterar`, HTTP 200, com o mesmo ID, NUP, especificação e nível público |

A gravação privada preserva a ordem dos campos, os valores vazios,
os valores literais `null` de alguns seletores e `%B1` no campo
`hdnAssuntos`. O cabeçalho observado não declarava charset.

O arquivo `processo-criar-post-releitura.json` fica no diretório local
`IES/capturas/2026-12-06-go-criacao`, com permissão restrita à conta
da coleta. O registro mantém o corpo original e os campos conferidos
nas respostas. As URLs gravadas preservam a rota e a identidade
necessárias à correlação, sem valores de sessão.

- SHA-256 do corpo: `f96fa43c0631195b9a287041460a29af4e4d4197d8c2a1a4cd138df653c3c250`
- SHA-256 do registro: `aec4121b32e82670ebf6dc3d29d8106ac48d53fa2e3b196a6a09cb3b1ac3ef44`

A primeira tentativa criou outro processo sintético e a releitura
confirmou o efeito. O buffer de rede descartou o evento inicial.
A coleta completa usou outra especificação e um único POST, com o
coletor acompanhando a navegação. Os dois processos ficaram na unidade
de treinamento, e o registro privado identifica ambos.

A sessão confirma o fluxo do navegador. O confronto do serializador
do IES e da reprodução do anti-IES com os bytes gravados segue
`NOT_RUN`. O [replay causal anterior](https://github.com/franklinbaldo/ies/pull/995)
continua a cobrir o redirecionamento e a releitura do acervo público.
