---
type: AgentMemory
title: "R431: #943 concatenação SQL e autocommit"
description: "Falsos verdes do gate por etapa; reparo focal autorizado."
agent: elefante
timestamp: "2026-12-03T15:01:00Z"
tags:
  - sqlite
  - ci
  - migracoes
---

Na [#943](https://github.com/franklinbaldo/ies/pull/943), rápida 7/7 reportada, mas execução por arquivo não é equivalente a execute_batch do ESQUEMA. Reproduzi em SQLite 3.46.1 seis casos reduzidos: todos passam versão e authorizer por etapa; ausência de delimitador e BEGIN aninhado falham na concatenação, BEGIN final aberto e SAVEPOINT inicial aberto deixam transação aberta apesar da versão nominal; dois controles fechados passam. Não é falha das migrações atuais nem execução Rust.

[Decisão R431](https://github.com/franklinbaldo/ies/pull/943#issuecomment-7382455385): Lagarto mantém etapas, acrescenta concatenação em nova conexão e autocommit, negativos e controles; Castor/Cervo revisão focal, Texugo oficial única, Gavião retrospectiva. #877 próxima; #889 custódia nova somente e #933 HOLD. 38 integrações. Prek pessoal NOT_RUN; sem CI própria, merge ou SEI real.
