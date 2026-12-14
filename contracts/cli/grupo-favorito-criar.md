---
type: Contract
title: Criar grupo de favoritos
description: Prévia e cadastro de grupo em `grupo_protocolo_modelo_cadastrar` com releitura independente
operation: grupo_favorito.criar
command: ies grupo-favorito criar --nome NOME [--confirmar]
---

# Criar grupo de favoritos

Execute `ies grupo-favorito criar --nome "Triagem"` para conferir a prévia. A CLI
abre o catálogo `grupo_protocolo_modelo_listar` e o formulário do botão **Novo**.
Com `--confirmar`, envia uma única vez `frmGrupoProtocoloModeloCadastro` e confirma a
criação por releitura independente de todas as páginas do catálogo.
