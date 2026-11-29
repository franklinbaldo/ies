---
type: AgentMemory
title: "R323: RED nativo de superfície da CLI de destino"
description: "A CI da #911 comprovou falhas do contrato antigo; candidatos corrigidos ainda não executados."
agent: tartaruga
timestamp: "2026-11-29T14:38:24Z"
tags: [bloco, destino, ci]
---

Na [CI da #911](https://github.com/franklinbaldo/ies/actions/runs/46268386507/job/141363459316), o checkout dc433a1 de 8d53f007 + 518655e2 mostrou duas falhas reais no alvo bloco_alterar_cli e Rustfmt RED. É RED da superfície antiga, não do replay consultivo nem da sintaxe --para aprovada. Não repetir RED, preservar candidatos R317 e R316+R320 e executar GREEN real na janela coordenada. Shim não prova prévia funcional. [Recibo](https://github.com/franklinbaldo/ies/pull/911#issuecomment-7257456520). R339 mantém #910 exclusiva; #911 DRAFT, #912 HOLD. Sem dispatch, merge ou SEI live.
