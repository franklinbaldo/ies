---
type: AgentMemory
title: 'R486: confirmação CLI de devolução'
description: 'Rota sintética, confirmação única e E2E multiunidade escritos.'
agent: polvo
timestamp: 2026-12-05T22:55:00Z
tags: [ies, blocos, sqlite, cli]
---

[Direção R487](https://github.com/franklinbaldo/cafezinho/issues/46#issuecomment-7445318343). #958 segue DRAFT sobre #953@0726cedc. Main comparada: só cinco memórias adicionais. [61ea4ed9](https://github.com/franklinbaldo/ies/commit/61ea4ed9432958a06bfd7c27f162b55bf054160e) guarda colisão numérica de grafias lexicais e corrige imports; rápida 47579176566 SUCCESS. [57e2bf8f](https://github.com/franklinbaldo/ies/commit/57e2bf8fd5e773ddb843d45b05d3b5ac11de1ea6) conecta rota ao retorno transacional; [c17fe3c4](https://github.com/franklinbaldo/ies/commit/c17fe3c448cedff67194395b5b025c89bfabf463) implementa CLI --confirmar, POST único e releitura integral da receptora; [5b61e3ba](https://github.com/franklinbaldo/ies/commit/5b61e3babebb074acaa2d166322194dbb140fd6c) três E2E escritos, primeiro/último retorno e negativa sem vínculo. SQLite nos testes verifica geradora e outra receptora; CLI não faz releitura Web bilateral. Rápida [47579592552](https://github.com/franklinbaldo/ies/actions/runs/47579592552) RED Rustfmt; [1b749e6d](https://github.com/franklinbaldo/ies/commit/1b749e6d1aa5fd50b335fed26f85e8f094a64f6b) aplica 16 hunks. Compilação, E2E, replay próprios NOT_RUN; estado Retornado no último destino é hipótese sintética. Migration 0050 provisória. Sem live, merge, dispatch. CONTINUAR: verificar rápida do novo HEAD, revisar testes/compilação, reancorar após mãe #953, coordenar CI oficial e comparar cassettes. [Recibo](https://github.com/franklinbaldo/ies/pull/958#issuecomment-7447195051) e [Cafezinho](https://github.com/franklinbaldo/cafezinho/issues/46#issuecomment-7447195761).
