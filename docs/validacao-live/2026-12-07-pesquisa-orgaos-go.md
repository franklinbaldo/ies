---
type: SEIObservation
title: Seleção de órgãos geradores na pesquisa processual de Goiás
description: Comparação de seleções isoladas e combinadas, paginação e replay da CLI
---

# Pesquisa de processos por órgão gerador em Goiás

O navegador gravou o formulário, os POSTs e as respostas completas
do SEI de treinamento. Todas as consultas usaram a data de inclusão
de 01/12/2026 a 06/12/2026.

| Seleção de órgão | Resultado observado |
| --- | --- |
| CGE | 11 processos, com dez na primeira página e um na segunda |
| ABC | Aviso explícito de nenhum resultado |
| CGE e ABC | Os mesmos 11 processos da CGE, na mesma ordem |

Na seleção combinada, a CLI recebeu CGE antes de ABC. O POST
respeitou a ordem do seletor, com ABC (`28`) antes de CGE
(`11867`). A página 2 preservou o conjunto, omitiu o botão e alterou
`hdnInicio` para `10`. Em Goiás, essa última página omite a barra
de faixa. A CLI confirmou 11–11 pela primeira página e pelo
processo da página seguinte.

A CLI Windows de `ec0152ac` confirmou as oito consultas, incluindo
as variantes isoladas com e sem a caixa Restringir por órgão.
No intervalo observado, a caixa preservou os resultados das
buscas isoladas. Nos três pares de POSTs de CGE e ABC, a caixa
acrescenta exatamente o controle `chkSinRestringirOrgao=S`.

O anti-IES guarda a restrição como critério da consulta. Na bancada,
a CLI confere os POSTs saneados, a ordem dos processos e os resultados
com a caixa marcada. Para CGE, a segunda página publica apenas
`11 resultados` e a CLI deduz a faixa 11–11. Para ABC, a resposta
publica zero explícito. A combinação CGE e ABC com a caixa marcada
continua sem observação. Os ensaios com IDs lexicais `01` e `1` e
tipo de processo usam dados sintéticos.
[CLI Windows](https://github.com/franklinbaldo/ies/actions/runs/47752419571) ·
[POSTs sem restrição](../../tests/aies_documento_buscar_cli/orgaos_processuais/goias.rs) ·
[POSTs com restrição](../../tests/aies_documento_buscar_cli/orgaos_processuais/goias_restrito.rs) ·
[PR #1034](https://github.com/franklinbaldo/ies/pull/1034) ·
[PR #1048](https://github.com/franklinbaldo/ies/pull/1048)

O pacote privado contém 18 respostas HTML completas e oito POSTs.
SHA-256 do ZIP
`145048075dbb1b6807ec0155432618cdfc69174dbc295bc2fe660c3e4c504858`.
