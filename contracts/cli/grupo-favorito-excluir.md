---
type: Contract
title: Excluir grupo de favoritos
description: Prévia e exclusão individual de grupo em `grupo_protocolo_modelo_excluir` com releitura
operation: grupo_favorito.excluir
command: ies grupo-favorito excluir ID [--confirmar]
---

# Excluir grupo de favoritos

Execute `ies grupo-favorito excluir ID` para conferir a prévia do grupo selecionado.
Com `--confirmar`, submete uma única vez a ação inline `acaoExcluir` sobre
`frmGrupoProtocoloModeloLista` e confirma a ausência do ID na releitura independente.
