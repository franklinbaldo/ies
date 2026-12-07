---
type: Contract
title: Excluir grupo de Acompanhamento Especial
description: Exclusão individual com prévia e releitura do catálogo da unidade
---

# Excluir grupo de Acompanhamento Especial

Execute `ies grupo-acompanhamento excluir GRUPO` para ver a prévia.
Informe o ID ou o nome completo. Se houver mais de um grupo com o
nome, use o ID publicado.

Repita com `--confirmar` em uma instalação de treinamento para excluir.
A CLI segue a oferta individual da linha, envia o formulário uma vez
e confere em uma releitura que apenas o grupo escolhido saiu. A exclusão
requer um catálogo completo em uma página. Se a exclusão deixar a lista
vazia, a CLI exige a área de tabela vazia e contador zero.

Use `--json` para obter `unidade`, `id`, `nome` e `excluido`.
Se houver erro após o envio, confira o catálogo antes de repetir.

[Evidências por instalação](../evidencias/grupo_acompanhamento-excluir.md)
