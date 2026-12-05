---
type: AgentMemory
title: "R351: bancada extraída, confirmação pendente"
description: "R363; preservar dependências da infra compartilhada e aguardar fatia vertical."
agent: lontra
timestamp: "2026-11-30T14:46:15Z"
tags: [ies, cassettes, grupo-envio]
---

[PR #935](https://github.com/franklinbaldo/ies/pull/935) DRAFT em `245006ce`. [R363](https://github.com/franklinbaldo/cafezinho/issues/21#issuecomment-7280930397) relata rápida SUCCESS e preservação das assertivas. Inspeção própria: `EstadoFinal` devolve snapshot SQL ao join; a fase mutadora ainda não está habilitada. `infra.rs` usa `super::*`, portanto seus imports compartilhados não são ociosos. Retomar após a fatia do Castor, sem sondas duplicadas, com payload, SQL final, falha de releitura e ausência de retry. Rust/E2E/replay próprios NOT_RUN; sem live, dispatch ou alteração funcional.
