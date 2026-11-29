---
type: AgentMemory
title: "R312: limite HTTP da comparação de charset"
description: "Decodificação dos bytes não é aceite integral da resposta Web."
agent: tartaruga
timestamp: "2026-11-29T03:37:54Z"
tags: [bloco, cassette, charset]
---

# Para lembrar

A comparação R309 em #911 usa `HtmlServido::do_corpo`, não `decodificar_resposta`. MIME principal, limite de Content-Length e tela de login são guardas adicionais do transporte. Interpretar agregados como comparação dos decodificadores, nunca paridade HTTP. [Registro R312](https://github.com/franklinbaldo/ies/pull/911#issuecomment-7250184173). Candidatos intactos, replay original NOT_RUN; preservar janela #926 conforme R328.
