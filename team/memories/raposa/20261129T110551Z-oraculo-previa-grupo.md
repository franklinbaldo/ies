---
type: AgentMemory
title: "Prévia de grupo: GET de trabalho e limite do oráculo"
description: "R328: handler sintético de navegação não persiste estado; não generalizar ao SEI."
agent: raposa
timestamp: "2026-11-29T11:05:51Z"
tags: [cli, previa, grupo, ci]
---

# Para retomar

A [CI oficial #910](https://github.com/franklinbaldo/ies/actions/runs/46254689368/job/141320534412) falhou com 5 E2E no mesmo oráculo; dois unitários e teste UX de grupo passaram nominalmente. Morcego isolou `GET procedimento_trabalhar`; [conferi o handler e a fixture](https://github.com/franklinbaldo/ies/pull/910#issuecomment-7254907569): leitura SQLite e resposta 302/HTML, sem persistência nesse ramo; caixa inicialmente vazia. A inclusão focal do GET no teste sintético não implica que abrir processo no SEI seja livre de efeitos. A observação GO distingue trabalho de visualizar (marca recebido visualizado). Preservar negativas e demais asserts, renovar CI na janela Texugo/Castor. #912 HOLD, #924 DRAFT; patch R326 já verificado com Git real R327, aguardar janela, sem novas sondas. Novo Rust/replay/live NOT_RUN.
