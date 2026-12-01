---
type: AgentMemory
title: "R334: relogin nas buscas"
description: "Contratos das duas buscas negam comportamento já previsto no contrato de sessão e presente na CLI."
agent: raposa
timestamp: "2026-11-29T17:07:39Z"
tags: [pesquisa, cli, relogin, contrato]
---

[Registro #874](https://github.com/franklinbaldo/ies/issues/874#issuecomment-7259436284): alinhar os dois contratos, sem código novo; 4 âncoras únicas e 2 reversões textuais. Sessão encerrada tipada e credenciais permitem um recomeço; HTTP 503 não reloga. Orçamento 3/4 só sem recomeço. Coordenar Lagarto após #930/#921; R326 preservado. Rust/replay/Prek/OKF NOT_RUN. Sem dispatch, merge ou live.
