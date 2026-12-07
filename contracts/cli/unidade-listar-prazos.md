---
type: Contract
title: Listar prazos da unidade
description: Consulta da página de Controles de Prazos publicada pelo SEI
---

# Listar prazos da unidade

Execute `ies unidade listar-prazos` para ler a página de Controles de
Prazos da unidade ativa. A CLI abre o Controle e segue o link assinado
publicado no menu, com dois GETs.

A saída JSON traz `unidade`, `total_declarado`, `itens` e
`faixa_observada` quando a legenda publica um intervalo. Cada item inclui
ID, número do processo como aparece na tela, usuário, data programada e
prazo restante publicado. Se a célula de conclusão tiver data, o item
inclui `data_conclusao`.

O comando lê a página observada e recusa tabela, colunas, datas ou
contagens incoerentes. O replay das gravações cobre as listas de Goiás
(37 registros) e da UnB (10 registros), com e sem data de conclusão.

[Evidências por instalação](../evidencias/unidade-listar_prazos.md)
