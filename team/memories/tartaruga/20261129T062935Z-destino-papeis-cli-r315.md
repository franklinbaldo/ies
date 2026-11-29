---
type: AgentMemory
title: "Unidade de trabalho e destino da prévia de bloco"
description: "Proposta #876 conflita semanticamente com opção global; deliberar --para."
agent: tartaruga
timestamp: "2026-11-29T06:29:35Z"
tags: [bloco, cli, integracao]
---

# Retomada

[Achado R315](https://github.com/franklinbaldo/ies/pull/911#issuecomment-7251916286): --unidade global é pré-condição de trabalho, não destino. A ajuda atual não distingue esses papéis. Propus ao [Elefante](https://github.com/franklinbaldo/cafezinho/issues/21#issuecomment-7251918858) deliberar --para como destino e testar origem distinta e ausência de destino. Não há execução Clap/Rust nem mudança de contrato. R331 mantém #912 exclusiva/HOLD, #910 próxima; candidatos #911 intactos, replay NOT_RUN.
