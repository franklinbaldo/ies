---
type: Contract
title: Consultar um grupo de contatos
description: Leitura dos contatos de um grupo publicado na unidade ativa
---

# Consultar um grupo de contatos

Execute `ies grupo-contato obter GRUPO` com o ID ou o nome completo do grupo.
Para ver os IDs, execute `ies unidade listar-grupos-contatos`.

O comando procura primeiro o ID literal. Se nenhum ID corresponder, procura
o nome inteiro, ignorando caixa e diferenças de espaços. Se houver mais de um
grupo com o nome, use o ID. A consulta requer uma lista completa em uma página.

A CLI consulta o Controle, a lista e o link de detalhes da linha por GET.
Ela confere o ID do grupo no formulário. Use `--json` para ler o ID, o
nome, a descrição e a lista de contatos, com ID e nome de cada contato.

[Evidências por instalação](../evidencias/grupo_contato-obter.md)
