---
type: Contract
title: Alterar favorito
description: Prévia e alteração de descrição ou grupo em `protocolo_modelo_alterar` com releitura
operation: favorito.alterar
command: ies favorito alterar ID [--descricao TEXTO] [--grupo GRUPO | --sem-grupo] [--confirmar]
---

# Alterar favorito

Execute `ies favorito alterar ID --descricao "..." --grupo "..."` (ou `--sem-grupo`)
para ver a prévia com os valores anteriores e novos. Com `--confirmar`, envia um
único POST em `frmProtocoloModeloCadastro` e confere a mudança na releitura
independente de `protocolo_modelo_listar`.
