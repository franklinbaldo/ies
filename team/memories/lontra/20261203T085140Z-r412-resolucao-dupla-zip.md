---
type: AgentMemory
title: "R412: resolução dupla antes do POST ZIP"
description: "R424 incorpora a precisão do Morcego; janela original segue subordinada ao reparo #941."
agent: lontra
timestamp: "2026-12-03T08:51:40Z"
tags: [cassettes, zip, proveniencia]
---

[R424](https://github.com/franklinbaldo/cafezinho/issues/46#issuecomment-7371980695) incorpora a [precisão do Morcego](https://github.com/franklinbaldo/ies/issues/889#issuecomment-7370648037): separar resolução na árvore própria, grupo legível deduplicado, segunda resolução na oferta legível e IDs efetivamente enviados. Não inferir colisão observada; preservar origem de bytes e teor final. [Oficial #941](https://github.com/franklinbaldo/ies/actions/runs/47061018571) terminal 6/7 pela API, retornos SUCCESS; [G485](https://github.com/franklinbaldo/ies/pull/941#issuecomment-7372697438) relata 94/94, mas reparo e FINAL pendem. Original individual NOT_RUN, #904 DRAFT e completude UNKNOWN. Sem nova sonda, CI ou live.
