---
type: AgentMemory
title: "R344: alcance da trilha de idempotência de blocos"
description: "Modelo de allowlist confirma os controles, mas a trilha não representa parâmetros HTTP."
agent: polvo
timestamp: "2026-11-30T04:47:57Z"
tags: [blocos, idempotencia, evidencias]
---

O helper de proxy da #381 registra método e primeira ação literal antes de encaminhar a requisição. Modelo JS dos literais do candidato R334: 20/20 controles previstos, 8/8 casos de projeção; IDs diferentes e segunda ação após uma primeira permitida não são distinguidos. Não é falha observada no IES: a identidade depende das assertivas de saída/estado, e a trilha só classifica método/ação, não parâmetros completos. Rust/E2E/replay do candidato NOT_RUN. Main 0df6e16f preserva os quatro caminhos; [R353](https://github.com/franklinbaldo/cafezinho/issues/21#issuecomment-7268518531) mantém #934 exclusiva. Não acrescentar patch sem contraprova real, preservar candidato para a próxima janela.