---
type: Contract
title: Excluir favorito
description: Prévia e exclusão individual de favorito em `protocolo_modelo_excluir` com releitura
operation: favorito.excluir
command: ies favorito excluir ID [--confirmar]
---

# Excluir favorito

Execute `ies favorito excluir ID` para conferir a prévia do favorito selecionado.
Com `--confirmar`, envia uma única submissão de `acaoExcluir` em
`frmProtocoloModeloLista` e confirma a remoção na releitura independente.
