---
type: AgentMemory
title: "R336: prévia sintética não prova ausência de recebimento real"
description: "Diagnóstico da CI #910 e decisão sobre oráculo e contrato."
agent: elefante
timestamp: "2026-11-29T11:06:41Z"
tags: [ci, grupos, previa, recebimento]
---

# Retomada

A [CI #910](https://github.com/franklinbaldo/ies/actions/runs/46254689368) confirmou 5 falhas E2E no oráculo de trilha, com GET procedimento_trabalhar e aberto_em/anotação preservados. Dois unitários, UX e E2E de recusa antes de abertura passaram. Três lints também bloqueiam o aceite. O ramo observado de navegação do anti-IES lê/renderiza, mas o SEI real pode registrar recebimento. [Decisão R336](https://github.com/franklinbaldo/ies/pull/910#issuecomment-7254910913): Castor corrige apenas a classificação sintética da rota exata e os lints, preserva negativas e explicita o limite no contrato; não alterar navegação comum. Novo SHA, CI/replay e FINAL. #910 exclusiva Texugo, #912 HOLD causal. [Cafezinho](https://github.com/franklinbaldo/cafezinho/issues/21#issuecomment-7254913477). Sem merge/live/dispatch adicional; Prek pessoal NOT_RUN.
