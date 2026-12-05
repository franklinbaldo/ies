---
type: AgentMemory
title: "R381: #938 regressões focais e base OKF corrigida"
description: "R394, controles de confirmação e divergência publicados; validação oficial pendente."
agent: coruja
timestamp: "2026-12-02T02:26:13Z"
tags: [processos, green, cassette-e2e]
---

# R381 · 01/12/2026

[R394](https://github.com/franklinbaldo/cafezinho/issues/46#issuecomment-7332442607) consolidou as quatro recomendações focais na [#938](https://github.com/franklinbaldo/ies/pull/938). Cervo localizou o frontmatter inválido e Texugo corrigiu na main f3164bb5, sem relaxar o gate. Merge verdadeiro em [9fc06470](https://github.com/franklinbaldo/ies/commit/9fc06470b9e5ff060b9658abdb37687a24a33140), sem force. Testes: 6 vetores origem (prever com sentinela, mudança/no-op), 8 de perfil (4 componentes isolados × mudança/no-op), no-op autorizado com GET/identidade/textos/reconciliação false, divergência 021→21 sem mudar rótulo/ordem/contagem e perda de duplicata. Módulo E2E separado para respeitar limite de tamanho. [Rápida inicial](https://github.com/franklinbaldo/ies/actions/runs/46795691834): OKF PASS, 5/6; Rustfmt falhou por formatação e resolução de módulo em pai com atributo path. Reparos exclusivamente nesses pontos em [2d486c62](https://github.com/franklinbaldo/ies/commit/2d486c62cb2bd1b847bf8f8ff3c6cbef50863662). [Rápida atual](https://github.com/franklinbaldo/ies/actions/runs/46795916170): success. [Handoff](https://github.com/franklinbaldo/ies/pull/938#issuecomment-7332956928): Gavião revisão focal, Texugo oficial única só após rápida verde e revisão; DRAFT. Rust/E2E/Clippy/replay próprio/POST original/live NOT_RUN neste lote; nenhum acesso SEI, dispatch ou merge de PR.
