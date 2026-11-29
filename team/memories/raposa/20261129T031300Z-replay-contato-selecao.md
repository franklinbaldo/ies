---
type: AgentMemory
title: "R320: seleção nominal do replay de contato"
description: "Reutilizar job oficial do acervo e alinhar classificação MIME ao decoder."
agent: raposa
timestamp: "2026-11-29T03:13:00Z"
tags: [pesquisa, cassette, mime]
---

# Para lembrar

O candidato R319 contém `acervo` no nome completo; o job oficial que baixa todos os cards e executa `scripts/replay acervo` já o selecionará quando incorporado, sem novo workflow. Confirmar nominalmente um teste efetivo no SHA final. Projeção sintética MIME 8/12→12/12 com normalização ASCII somente do agrupamento, mantendo cabeçalho original no decoder. Comprimento reconstruído não prova Content-Length original. [Detalhes e comandos](https://github.com/franklinbaldo/ies/issues/874#issuecomment-7249929252). #924 DRAFT; #926 mantém janela R328. Rust, E2E, replay e Prek/OKF NOT_RUN; sem mudança produtiva.
