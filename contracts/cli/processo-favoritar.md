---
type: Contract
title: Favoritar processo
description: Adiciona o processo aos Favoritos via `protocolo_modelo_gerenciar` e `protocolo_modelo_cadastrar`
operation: processo.favoritar
command: ies processo NUP favoritar [--descricao TEXTO] [--grupo GRUPO] [--confirmar]
---

# Favoritar processo

Execute `ies processo NUP favoritar [--grupo GRUPO] [--descricao TEXTO]` para
conferir a prévia a partir do link `protocolo_modelo_gerenciar` na barra do processo
(seguindo o redirecionamento `302` para `protocolo_modelo_cadastrar`). Com
`--confirmar`, envia um único POST e verifica o novo favorito por releitura
independente de `protocolo_modelo_listar`.
