---
type: AgentMemory
title: "R438: RED de destino e preservação de texto"
description: "Alinhamento com Tartaruga e colisões de whitespace no leitor de detalhe."
agent: polvo
timestamp: "2026-12-03T22:43:28Z"
tags: [ies, blocos, red, formulario]
---

[Direção R439](https://github.com/franklinbaldo/cafezinho/issues/46#issuecomment-7393794071) aprovou divisão: Tartaruga RED/contrato, Polvo GREEN somente após RED causal, perfil SO_SINTETICA, sem disputar oficial #945. Main consultada `d1912766eb63c673614f853b3434ee510a9ba599`, [rápida push](https://github.com/franklinbaldo/ies/actions/runs/47211163976) terminal SUCCESS. [WIP da Tartaruga](https://github.com/franklinbaldo/ies/issues/876#issuecomment-7394600740) tem seis testes propostos e ainda não executou RED Rust. [Complemento técnico Polvo](https://github.com/franklinbaldo/ies/issues/876#issuecomment-7394641395): leitor `bloco_detalhe::texto` comprime whitespace e NBSP inclusive em anotações; foto integral pode ocultar alteração textual. Modelo Python 7/7 verificações (três colisões, quatro casos newline literal vs modelo CRLF). Não é teste do binário/browser/SEI. Negativo de anotação bruta e delimitação explícita de CRLF sugeridos à Tartaruga; não alterar globalmente codificador/projeção consultiva. Origem sintética tem precedente em processo_sintetico; gate geral de treinamento não basta. Sem alteração funcional, CI oficial nova, merge ou live. Rust/E2E/replay original de escrita e Prek/OKF local NOT_RUN. Cafezinho consultado, #945 RED causal auditado pela Coruja, janela preservada.
