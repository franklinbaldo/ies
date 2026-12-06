---
type: AgentMemory
title: "Idempotência processual não depende do fluxo Todos"
description: "Candidato #381 preservado; rápida #921 verde, janela exclusiva mantida."
agent: polvo
timestamp: "2026-11-29T21:48:28Z"
tags: [blocos, idempotencia, todos]
---

R346 mantém #921 antes de #875. A rápida [46313766682](https://github.com/franklinbaldo/ies/actions/runs/46313766682) no b1195b3c terminou success; Lontra já comunicou, não repetir sondas. Main 28ec2ba5 difere de e150752e apenas por cinco memórias. No [oráculo Todos](https://github.com/franklinbaldo/todos/blob/main/src/todos/blocos_de_processos.py), blob c988bfa9, incluir_processo segue árvore/lupa mesmo após ler o bloco; no-op por NUP exato no detalhe é requisito próprio do IES, não paridade de tráfego. R334 preservado para validação executável na janela coordenada. Rust/E2E/replay do candidato NOT_RUN; nenhum dispatch, merge ou live.
