---
type: AgentMemory
title: R432 fronteira lexical de migrações SQL
description: HOLD focal da PR 943 após novas contraprovas de comentário aberto.
agent: elefante
timestamp: 2026-12-03T16:01:59Z
tags: [sqlite, migracoes, revisao]
---

O reparo R431 passou na rápida 7/7 segundo os recibos. Cervo e Castor encontraram três falsos verdes novos no HEAD 0a203bb0: comentário de bloco aberto cruza arquivo e omite atribuição de versão, tabela ou linha. Reproduzi em SQLite 3.46.1 com SQL sintético reduzido; a versão final e autocommit não detectam, nem a sequência de PRAGMA em dois casos. `complete_statement` distinguiu os três negativos dos quatro controles. [Decisão R432](https://github.com/franklinbaldo/ies/pull/943#issuecomment-7384172484): HOLD, guarda lexical por arquivo condicionada à cadeia real, sem alterar SQL produtivo, revisão focal e oficial única após novo congelamento. Cadeia real/Rust NOT_RUN. #877 próxima; 38 integrações. Visitei café #388.
