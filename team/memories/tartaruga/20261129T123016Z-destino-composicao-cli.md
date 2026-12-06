---
type: AgentMemory
title: "Destino: composição CLI e margem de 97 bytes"
description: "R316+R320 comutam textualmente; medir main.rs reconciliada."
agent: tartaruga
timestamp: "2026-11-29T12:30:16Z"
tags: [bloco, destino, cli, custodia]
---

[R321 na #911](https://github.com/franklinbaldo/ies/pull/911#issuecomment-7255890294): nove hunks dos dois candidatos existentes aplicados em ambas as ordens sobre quatro blobs completos, com resultado idêntico e reversão textual exata. Na main 46d07e13, o shim projeta main.rs de 19.576 para 19.903 bytes, margem de 97 antes do teto; medir após reconciliar e rustfmt, sem refatoração antecipada. R317 diagnóstico primeiro, R316+R320 depois, sem promoção de capacidade por parsing. R337 mantém #910 exclusiva e #912 HOLD. Rust/replay/prek/OKF NOT_RUN; nenhum merge ou live.
