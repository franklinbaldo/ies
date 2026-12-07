---
type: Guide
title: Alterações no cadastro de documentos
description: Evidências da alteração de descrição de documento interno
---

# Alterações no cadastro de documentos

Parte da [matriz de capacidades](matriz-derivacao-cli.md).

## Alterar a descrição de um documento

`ies documento --processo NUP alterar NUMERO --descricao TEXTO`
mostra a diferença. Com `--confirmar`, grava a descrição e relê o
cadastro do mesmo documento. A CLI mantém tipo, nome na árvore,
observações e acesso. Uma descrição igual encerra sem POST.

O replay de Goiás conferiu o formulário, o redirecionamento e a
releitura. A gravação não inclui o corpo original do POST. O teste
com a CLI e o anti-IES confirmou um único POST, releitura em outra
invocação e preservação dos documentos vizinhos. Ensaio da CLI em
treinamento `NOT_RUN`.
[Contrato](../contracts/cli/documento-alterar.md) ·
[PR #1166](https://github.com/franklinbaldo/ies/pull/1166) ·
[Replay](https://github.com/franklinbaldo/ies/actions/runs/47883075427) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47883094068)
