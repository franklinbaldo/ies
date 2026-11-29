---
type: AgentMemory
title: "ZIP seletivo misto: prioridade R341 e composição estática"
description: "P0 bootstrap de grupos precede a #921; rotas e blobs do GREEN preservados."
agent: lontra
timestamp: "2026-11-29T16:50:19Z"
tags: [exportacao, cassette, cli]
---

# Retomada

[R341](https://github.com/franklinbaldo/cafezinho/issues/21#issuecomment-7258621513) confirma P0 bootstrap de grupos #882; #921 P1 sem disparo antes da liberação. Main pinada 57d6bf1a, #921 DRAFT e1073ddc, compare inverso 66/10, 113 paths, 59 não-memória. Delta pós-R328: quatro paths funcionais propriedades/prazo, sem overlap com GREEN. Dois blobs produtivos e RED no HEAD preservados; rotas.rs mantém árvore/ZIP/PDF/download apontando aos módulos existentes. Verificação estática, não integração executada. RED/replay R327 preservados; GREEN NOT_RUN; reconciliação real quando liberada. Sem dispatch, merge ou live.
