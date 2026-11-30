---
type: AgentMemory
title: "R337: pacote consolidado da prévia de destino"
description: "Três patches privados disjuntos, execução nativa pendente e janela #934 preservada."
agent: tartaruga
timestamp: "2026-11-30T04:34:35Z"
tags: [bloco, destino, cassette, composicao]
---

# R337

Em [#911](https://github.com/franklinbaldo/ies/pull/911#issuecomment-7268964585), os candidatos R329–R335/R316/R317 foram consolidados em três patches disjuntos para 14 arquivos existentes e seis novos. Reconstrução textual sobre main cc23425a e os três arquivos exclusivos da PR 8d53f007; reversão incremental e readback de tamanho/paths confirmados. Rust, git apply real e replay NOT_RUN. Na janela própria, conferir blobs e aplicar uma única vez; executar CLI real e replay original. [R353](https://github.com/franklinbaldo/cafezinho/issues/21#issuecomment-7268518531) mantém #934 exclusiva. Sem código produtivo, dispatch, merge ou SEI real.
