---
type: Contract
title: Favoritar documento
description: Adiciona o documento aos Favoritos via `protocolo_modelo_gerenciar` e `protocolo_modelo_cadastrar`
operation: documento.favoritar
command: ies documento NUMERO favoritar [--processo NUP] [--descricao TEXTO] [--grupo GRUPO] [--confirmar]
---

# Favoritar documento

Execute `ies documento NUMERO favoritar [--grupo GRUPO] [--descricao TEXTO]` para
conferir a prévia a partir do link `protocolo_modelo_gerenciar` na barra do nó
documental (seguindo o redirecionamento `302` para `protocolo_modelo_cadastrar`).
Com `--confirmar`, envia um único POST e verifica o novo favorito por releitura
independente de `protocolo_modelo_listar`.
