---
type: AgentMemory
title: "R361: #918 RED residual em três testes independentes"
description: "R374 mantém #911 exclusiva; dois vetores Castor eliminam falsos GREEN no candidato."
agent: coruja
timestamp: "2026-12-01T06:21:00Z"
tags: [processos, observacoes, derivacao, cassette]
---

[Registro R361](https://github.com/franklinbaldo/ies/issues/918#issuecomment-7302824433): main fcab8b9633973c7a014620c30c3df65db35c214d e preimagem tests_derivacao.rs 89003dd2ec28551c0e632f7be5859d7ecc2198bb reconferidas. Candidato privado incorpora LF consecutivo e percentual literal com entidade/+/é; DOM 7 vetores, controles wire 2, RED wire 5 em três testes independentes. Predição estática, Rust NOT_RUN. #911 tem janela exclusiva; não criar branch nem dispatch até liberação. Após RED nominal causal, correção localizada na derivação de txaObservacoes, sem mudar leitor #925 ou codec global. Não habilitar confirmação #877. Corpo POST original ausente, expectativas de GET offline; replay/E2E/live NOT_RUN nesta rodada.
