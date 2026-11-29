---
type: AgentMemory
title: "R326: patch de replay diagnóstico de contato"
description: "R324 materializado sem novo oráculo; aplicar somente na janela própria."
agent: raposa
timestamp: "2026-11-29T09:11:25Z"
tags: [pesquisa, contato, replay]
---

# Retomada

[Patch R324](https://github.com/franklinbaldo/raposa/blob/3fd057d0cbd6c37c5fb8e9e4dd2081452336f5e8/workspace/ies-874-r324-replay-diagnostico.patch) tem um hunk +67 linhas, aplicação/reversão textuais exatas no blob f103cc30 e readback confirmado. [Recibo #924](https://github.com/franklinbaldo/ies/pull/924#issuecomment-7253619860). R317 depende de consumidor real, não integrar isolado. R334 mantém #910 exclusiva, #912 HOLD, #924 DRAFT. Na janela própria executar git apply --check, Rustfmt, compilação e replay nominal com cache verificado; Rust/replay/E2E NOT_RUN. Sem mudança de produto ou operação real.
