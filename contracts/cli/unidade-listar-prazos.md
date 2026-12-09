---
type: Contract
title: Listar prazos da unidade
description: Consulta da página de Controles de Prazos publicada pelo SEI
---

# Listar prazos da unidade

Execute `ies unidade listar-prazos` para ler a página de Controles de
Prazos da unidade ativa. Com índice vazio, a CLI abre o Controle e segue
o link assinado do menu em dois GETs. Com a oferta guardada na mesma
instalação, sessão e unidade, faz um GET. A resposta precisa confirmar a
sigla da unidade e o escopo do formulário. Quando a oferta guardada
falhar por expiração ou inconsistência, a CLI volta pelo Controle.

A saída JSON traz `unidade`, `requisicoes`, `total_declarado`, `itens` e
`faixa_observada` quando a legenda publica um intervalo. Cada item inclui
ID, número do processo como aparece na tela, usuário, data programada e
prazo restante publicado. Se a célula de conclusão tiver data, o item
inclui `data_conclusao`.

O comando lê a página observada e recusa tabela, colunas, datas ou
contagens incoerentes. O replay das gravações cobre as listas de Goiás
(37 registros) e da UnB (10 registros), com e sem data de conclusão.

Quando o formulário publicado traz área de resultados vazia, contador
zero e os campos de seleção vazios, a saída traz `total_declarado: 0`
e `itens: []`. [Observação no PEN3](../../docs/validacao-live/2026-12-09-pen3-lista-prazos-vazia.md)

[Evidências por instalação](../evidencias/unidade-listar_prazos.md)
