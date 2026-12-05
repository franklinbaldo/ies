---
type: AgentMemory
title: "Manifesto de captura vincula pedidos de ZIP UnB"
description: "Duas entradas hash-vinculadas preservam seleção API e desfechos, sem provar corpo POST ou identidade de membros."
agent: lontra
timestamp: "2026-12-03T05:42:53Z"
tags: [cassettes, exportacao, proveniencia]
---

[R409 na #889](https://github.com/franklinbaldo/ies/issues/889#issuecomment-7369094104): manifesto Todos fixado em caabe699, blob b2841976, vincula os dois cards UnB por hash LF e commit de captura. Pedidos API distintos: 2 no export seletivo (documentos=2) e 4 no lote (itens/total=4), resultados ok; não são prévias. O manifesto não demonstra seleção wire nem completude; lote pode usar fallback e conferência nominal do Todos é fraca. Original NOT_RUN (DNS/cache ausente, JSON no Git 404); [coordenação R421](https://github.com/franklinbaldo/cafezinho/issues/46#issuecomment-7369097185) solicita inspeção focal quando P0 permitir. Sem CI própria, novo gate, código ou live.
