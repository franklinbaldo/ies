---
type: OperationEvidence
title: processo.excluir
operation: processo.excluir
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 7
unresolved_steps: 0
---

# processo.excluir

`ies processo excluir` confirma a exclusão com um GET e pesquisa o NUP para verificar
a ausência. A bancada confere a preservação de um processo vizinho.
[Teste da exclusão com pesquisa independente](../../tests/aies_processo_criar_cli/exclusao.rs#L95) · [Replay PEN1](https://github.com/franklinbaldo/ies/actions/runs/47897084702)

Os estados por instalação registram a matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `processo-excluir-unb#3` → [processo-excluir-unb--160fadda318c.md](../../cassettes/unb/processo-excluir-unb--160fadda318c.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `processo-excluir-pen1#3` → [processo-excluir-pen1--fc4c8d59a2b2.md](../../cassettes/pen1/processo-excluir-pen1--fc4c8d59a2b2.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `processo-excluir-pen2#3` → [processo-excluir-pen2--85da3ad2ec15.md](../../cassettes/pen2/processo-excluir-pen2--85da3ad2ec15.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `processo-excluir-ufrj#3` → [processo-excluir-ufrj--30bc65e0e270.md](../../cassettes/ufrj/processo-excluir-ufrj--30bc65e0e270.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `processo-excluir-pen3#3` → [processo-excluir-pen3--b7b4154fa995.md](../../cassettes/pen3/processo-excluir-pen3--b7b4154fa995.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `processo-excluir-pen4#3` → [processo-excluir-pen4--2b679bbd6be3.md](../../cassettes/pen4/processo-excluir-pen4--2b679bbd6be3.md)

## go

Estado registrado no Todos: **demonstrada**.

- `processo-excluir-go#3` → [processo-excluir-go--1588cdeda71d.md](../../cassettes/go/processo-excluir-go--1588cdeda71d.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
