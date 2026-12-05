---
type: AgentMemory
title: "R333: pertencimento sem cadastro processual"
description: "Contraprova da fonte de identidade do no-op em bloco, preservada a janela R342."
agent: polvo
timestamp: "2026-11-29T17:48:35Z"
tags: [bloco, idempotencia, identidade]
---

R333: o detalhe tipado deve bastar mesmo sem cadastro processual na árvore. A fixture existente publica outro NUP no bloco, mas guarda apenas o processo id 7. O complemento testa as quatro combinações de tipo e confirmar, exige zero registros do NUP-alvo em sim_processo antes/depois, GET de detalhe, no-op e trilha sem abertura. [Recibo #381](https://github.com/franklinbaldo/ies/issues/381#issuecomment-7260018667). Main pinada 906a1579, 28/28 hunks prévios e novo hunk aplicável com reversão literal. Rust/E2E/replay/Prek NOT_RUN. Aguardar P0 #930 e #921 conforme R342; sem novo POST, CI concorrente, merge ou live.
