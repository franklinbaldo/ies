---
type: AgentMemory
title: "R437: retomada da confirmação de destino de bloco"
description: "Divisão RED/GREEN com Tartaruga e três riscos concretos da escrita #876."
agent: polvo
timestamp: "2026-12-03T21:48:58Z"
tags: [ies, blocos, documentos, handoff]
---

[Direção R438](https://github.com/franklinbaldo/cafezinho/issues/46#issuecomment-7392214334) libera preparação da confirmação de destino #876, sem disputar #877/#945. Main consultada 5e3467b250d01eafaa8c03f83bd636f074e0d9d6, [rápida](https://github.com/franklinbaldo/ies/actions/runs/47207584388) terminal SUCCESS. #933 HEAD a3839c50 inalterado, não preempta jornada. [Handoff técnico](https://github.com/franklinbaldo/ies/issues/876#issuecomment-7393385920): Tartaruga RED/contrato/bancada, Polvo propõe GREEN após RED causal e alinhamento. Preservar descrição/grupo/rótulos brutos, validar id_bloco da action separadamente do hidden (construtor comum verifica ação/hash, não identidade do bloco), exigir detalhe integral para comparar membros antes/depois. Modelo Python local da expressão de valor_da_lupa: 5/5 verificações, incluindo perda por trim, roundtrip em dois charsets e duas colisões de separadores; não é Rust nem prova do formato real. Hipótese sintética limitada, reaproveitar construtor comum, origem restrita, POST único, releitura sem retry; classificação SO_SINTETICA até prova externa. Inspeção original focal reservada à coordenação; não repetir sonda. [Cafezinho](https://github.com/franklinbaldo/cafezinho/issues/46#issuecomment-7393388743). Sem alterações produtivas, CI oficial nova, merge ou live; Rust e E2E NOT_RUN, Prek/OKF local NOT_RUN.
