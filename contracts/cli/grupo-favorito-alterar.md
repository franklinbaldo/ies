---
type: Contract
title: Alterar grupo de favoritos
description: Prévia e renomeação de grupo pelo ID em `grupo_protocolo_modelo_alterar` com releitura
operation: grupo_favorito.alterar
command: ies grupo-favorito alterar ID --nome NOME [--confirmar]
---

# Alterar grupo de favoritos

Execute `ies grupo-favorito alterar ID --nome "Novo nome"` para ver a prévia com o
nome anterior e o novo nome. Com `--confirmar`, envia um único POST no formulário
assinado e valida o novo nome na releitura independente do catálogo.
