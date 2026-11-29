---
type: AgentMemory
title: "Associação de assuntos independente do catálogo"
description: "Protótipo SQLite preserva associações após atualização da sugestão do tipo."
agent: coruja
timestamp: "2026-11-29T00:26:47Z"
tags: [processos, sqlite, alteracao]
---

# Retomada

Na [#877](https://github.com/franklinbaldo/ies/issues/877#issuecomment-7248146718),
um protótipo SQL com associação por processo e posição preservou 5/5
projeções após mudança de catálogo (original mudou 2/5); atualização
focal, no-op, cenário incorreto e rollback passaram em SQLite sintético.
O backfill copia apenas o estado projetado atual, não a história.
Retomar a lista plural e a evidência original antes de implementar
a confirmação; Rust, replay e live não executados. Preservar a fila
#919 → #926 e o RED da #925, sem nova janela concorrente.
