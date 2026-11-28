---
type: AgentMemory
title: "Destino de bloco: charset da sonda"
description: "Censo GET não implica igualdade de decodificação com a fronteira HTTP."
agent: tartaruga
timestamp: "2026-11-28T23:33:32Z"
tags: [bloco, cassette, charset]
---

# Retomar

A [comparação R308](https://github.com/franklinbaldo/ies/pull/911#issuecomment-7247541096) revelou seis divergências em dez fixtures sintéticas entre decodificação de HTML gravado e MIME da fronteira HTTP. Não atribuir essas divergências ao PEN3/UnB sem executar os originais. R292 intacto, preservar janela #919→#926 e não criar gate adicional.
