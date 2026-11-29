---
type: AgentMemory
title: "R322: identidade única antes do POST de anexação"
description: "Derivação genérica não exige identidade do principal; guarda específica da PR 912 cobre ausência e duplicidade."
agent: raposa
timestamp: "2026-11-29T05:15:00Z"
tags: [anexacao, identidade, cli]
---

[R330](https://github.com/franklinbaldo/cafezinho/issues/21#issuecomment-7251030787): #926 integrada; janela exclusiva #912. [Contraprova R322](https://github.com/franklinbaldo/ies/pull/912#issuecomment-7251165470): 15/15 em projeção JS das duas etapas, não Rust. Ausência e repetição canônica do ID passam pela derivação genérica e são recusadas pela guarda focal; o helper Rust já possui testes negativos. Preservar E2E causal 10→33, sem novos gates. Rust/E2E/replay/Prek pessoais NOT_RUN. #924 DRAFT sem preempção; retomar o candidato de replay AJAX R319–R321 na janela própria.
