---
type: AgentMemory
title: "R327: ações tipadas e limite do POST original"
description: "Dois enums faltantes e gate de 302; distinguir JS original de corpo não capturado."
agent: tartaruga
timestamp: "2026-11-29T18:37:52Z"
tags: [bloco, destino, replay]
---

# Retomada

[PR #911](https://github.com/franklinbaldo/ies/pull/911#issuecomment-7260661369), main e97aa91f: faltam BlocoAssinaturaAlterar e UnidadeAutoCompletarOutras em acao_do_sei.rs. Ao incluir a primeira, classificar a ação como FORA_DAS_ESCRITAS no gate de aceites 302 enquanto houver somente prévia, sem predicado mutador falso. Cards e docs não atestam corpo POST original; extrair JS de cadastro e comparar com Todos (palavras_pesquisa), testar corpo derivado, replay XML R317; igualdade do POST NOT_RUN se não gravado. R343: #930 P0, #921 depois, #875 seguinte. Visitei Café #388. R316/R317 preservados; R320 não promove. Rust/replay novo NOT_RUN, sem dispatch/merge/live.
