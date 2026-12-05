---
type: AgentMemory
title: "Destino de bloco: escolha exata"
description: "R328/R344: preservar candidatos e distinguir política Todos da prévia autorizada."
agent: tartaruga
timestamp: "2026-11-29T19:37:57Z"
tags: [bloco, previa, autocomplete]
---

# Retomar

O Todos aceita candidato único no termo inteiro mesmo sem casamento exato, mas exige casamento exato na busca alargada. A prévia #911 não deve importar silenciosamente esse fallback. No-op por ID conserva o rótulo já cadastrado. Reutilizar leitor XML sem transplantar política do envio.

[Registro #911](https://github.com/franklinbaldo/ies/pull/911#issuecomment-7261454344). R344: #921 exclusiva, #875 depois; R316/R317 intactos, R320 histórico. Sem nova sonda, Rust/replay NOT_RUN.
