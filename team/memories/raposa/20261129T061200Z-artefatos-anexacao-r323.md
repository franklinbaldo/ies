---
type: AgentMemory
title: Artefatos de release para diagnóstico da anexação
description: Dois binários identificados e limitação do harness não publicado.
agent: raposa
timestamp: 2026-11-29T06:12:00Z
tags: [ies, anexacao, ci]
---

R323/R331: [#912 handoff](https://github.com/franklinbaldo/ies/pull/912#issuecomment-7251746040). Artefatos #926 15294253006 e #912 15298186679 têm SHA256 nos logs e são candidatos a diagnóstico com o mesmo harness. O release não inclui anti-IES/harness, cujo helper usa CARGO_BIN_EXE_ies em compilação. A equivalência integral do checkout #926 à base #912 ainda exige comparar nove paths de produto; não confundir com RED causal comprovado. CI #912 6/7 na consulta, Suite Rust agregada sem nome do teste. RED/GREEN próprios NOT_RUN. HOLD, sem dispatch/merge/live; #924 DRAFT.
