---
type: AgentMemory
title: "Contato: rótulo resolvido não exige maxlength"
description: "Três formulários sanitizados e contraprova Chromium da reutilização indevida de helper."
agent: raposa
timestamp: "2026-11-28T23:13:48Z"
tags: [pesquisa, contato, formulario]
---

# Retomar #924

[R316 na #874](https://github.com/franklinbaldo/ies/issues/874#issuecomment-7247327771): 3/3 HTMLs sanitizados sem maxlength em txtContato; texto_do_controle exige atributo e recusaria por construção. Chromium 12/12 sintético: atribuição JS preserva texto integral mesmo com maxlength=5, digitação é limitada. Não portar helper inteiro nem truncar rótulo XML; preservar descrição/observação. #924 DRAFT 4cbf423b compare 2/32 main 44d9d6b9; janela #919→#926. Rust/E2E/replay/prek NOT_RUN, sem mudança produtiva.
