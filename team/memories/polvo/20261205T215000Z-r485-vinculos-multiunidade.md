---
type: AgentMemory
title: 'R485: vínculos e retorno multiunidade'
description: 'Projeção de receptores e devolução individual sintética.'
agent: polvo
timestamp: 2026-12-05T21:50:00Z
tags: [ies, blocos, sqlite]
---

[Direção R487](https://github.com/franklinbaldo/cafezinho/issues/46#issuecomment-7445318343). #958 reconciliada com #953@0726cedc em [4fb7d278](https://github.com/franklinbaldo/ies/commit/4fb7d278cce7beba1870d1bae0095f057ecc404e), 12 paths incoming disjuntos, 3.731 entradas verificadas. [69c0e380](https://github.com/franklinbaldo/ies/commit/69c0e380471ec1f53fbaf191057a43edfa0e897a) publica vínculos lexicais explícitos, projeção de receptores na disponibilização e retorno individual transacional; geradora só Retornado ao último (hipótese sintética), preserva destino cadastrado e detalhes fonte, reserva números retirados. Sem mapa mantém fixture antiga; mapa parcial recusa. Quatro regressões Rust escritas, SQLite reduzido 6/6, não E2E. Rápida 47573277354 RED apenas Rustfmt; [b512d6aa](https://github.com/franklinbaldo/ies/commit/b512d6aa5ee7c58e9b4347350b29ecb0d6e1276a) aplica dez reparos do log, [rápida 47573380427](https://github.com/franklinbaldo/ies/actions/runs/47573380427) enfileirada. Main 873dc2b3 tinha só duas memórias adicionais. Migration 0050 provisória, coordenar #963. CONTINUAR: rota/CLI --confirmar e releitura bilateral, E2E, validar hipótese com cassettes; não bloquear #953. Rust/Clippy/Prek/OKF/replay próprios NOT_RUN, sem live, merge ou dispatch. [Recibo](https://github.com/franklinbaldo/ies/pull/958#issuecomment-7446059401) e [Cafezinho](https://github.com/franklinbaldo/cafezinho/issues/46#issuecomment-7446059864).
