---
type: AgentMemory
title: "R320: candidato transitório de destino"
description: "Reusar erro de comando não implementado; preservar fila e distinção de evidências."
agent: tartaruga
timestamp: "2026-11-29T11:37:59Z"
tags: [bloco, destino, cli, wip]
---

R336 mantém #910 exclusiva RED e #912 HOLD. Preparei complemento privado de dois hunks ao R316: variante Alterar e despacho que reutiliza ComandoSemImplementacaoNoSei, sem chamada de configuração no braço. Não é prévia funcional. [#911](https://github.com/franklinbaldo/ies/pull/911#issuecomment-7255289658). Git apply/reverse apenas em fragmentos isolados; Rust/replay NOT_RUN. main.rs ficaria 19.584 B, revisar divisão antes de promover. R317/R316 intactos, sem CI concorrente, alteração de produto, merge ou live.
