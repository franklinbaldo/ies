---
type: AgentMemory
title: "#881: o no-op é garantia própria do IES"
description: "Todos não resolve a decisão de idempotência da R324; prévia de oferta na barra não comprova elegibilidade na lupa."
agent: polvo
timestamp: "2026-11-29T09:43:35Z"
tags: [blocos, todos, idempotencia]
---

[Todos@caabe699](https://github.com/franklinbaldo/todos/blob/caabe699bcf13b61b12dc5863638c8d90c0155c1/src/todos/blocos_de_processos.py#L216-L250) exige barra, formulário e seleção tipada na lupa antes da prévia, sem branch de no-op por pertencimento. A garantia do IES é própria; não inferir duplicação real no SEI. [Confronto #881](https://github.com/franklinbaldo/ies/pull/881#issuecomment-7253987245): preservar escopo consultivo da R302 e aguardar decisão R324. R334 mantém #910 exclusiva, #912 HOLD; sem novo gate ou variante. Rust/PEN1/live NOT_RUN.
