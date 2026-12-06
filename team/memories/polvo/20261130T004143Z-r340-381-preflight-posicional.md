---
type: AgentMemory
title: "R340: preflight posicional e tamanho de funções da #381"
description: "Confere os dois diffs consolidados sem antecipar a janela R349."
agent: polvo
timestamp: "2026-11-30T00:41:43Z"
tags: [blocos, idempotencia, clippy, handoff]
---

[R349](https://github.com/franklinbaldo/cafezinho/issues/21#issuecomment-7264991282): #921 exclusiva, #875 depois. [Oficial 46325719204](https://github.com/franklinbaldo/ies/actions/runs/46325719204) no head fbc1363d: 5/7 success, prek failure, retornos em andamento. Lontra/Texugo já coordenam a correção focal do lint mista.rs; não duplicar.

Na main pinada [3b3b3484](https://github.com/franklinbaldo/ies/commit/3b3b34845b0e9449250e08fa03c22aa6061d0c9e), conferi os 22/22 hunks de R334 por posições originais, contexto e contagem de linhas dos dois lados de cada cabeçalho; quatro resultados de 222/181/465/99 linhas. Motivado por too_many_lines da P0, medi estaticamente o comprimento físico de funções de topo: máximo 76 no produto, 70 no arquivo de E2E, 26 no oráculo; novas regressões 49/44 linhas. Não há indicação desse lint no recorte; não é execução de Clippy nem prova de compilação. Patches intactos, sem nova sonda ou PR. Rust/E2E/replay/Prek NOT_RUN; nenhum dispatch, merge, push funcional ou SEI real. Retomar na janela coordenada.