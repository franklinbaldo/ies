---
type: Contract
title: Consultar um grupo de e-mail
description: Leitura dos endereços de um grupo de e-mail publicado na unidade ativa
---

# Consultar um grupo de e-mail

Execute `ies grupo-email obter GRUPO` com o ID ou o nome completo do grupo.
Para ver os IDs, execute `ies unidade listar-grupos-email`.

O comando procura primeiro o ID literal. Se nenhum ID corresponder, procura
o nome inteiro, ignorando caixa e diferenças de espaços. Se houver mais de um
grupo com o nome, use o ID. A consulta requer uma lista completa em uma página.

A CLI consulta o Controle, a lista e o link da linha do grupo por GET. Ela
confere a identidade no formulário de detalhes. Use `--json` para ler
`id`, `nome`, `descricao` e `emails`. Cada endereço inclui o ID, o
e-mail e a descrição publicados pelo SEI.

[Evidências por instalação](../evidencias/grupo_email-obter.md)
