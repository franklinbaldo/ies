---
type: OperationEvidence
title: grupo_email.obter
operation: grupo_email.obter
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: false
ies_implemented: true
upstream_steps: 11
unresolved_steps: 0
---

# grupo_email.obter

A CLI do IES consulta o grupo indicado pelo ID ou pelo nome completo.
O replay usa o Controle, a lista e a consulta das gravações de PEN1
(dois endereços) e UFRJ (um endereço).

[Contrato da CLI](../cli/grupo-email-obter.md)

Os estados abaixo vêm da matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `grupo-email-ciclo-unb#3` → [grupo-email-ciclo-unb--42ac34b507cc.md](../../cassettes/unb/grupo-email-ciclo-unb--42ac34b507cc.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `grupo-email-ciclo-pen1#3` → [grupo-email-ciclo-pen1--d9445da57c01.md](../../cassettes/pen1/grupo-email-ciclo-pen1--d9445da57c01.md)
- `grupo-email-obter-pen1#2,3` → [grupo-email-obter-pen1--1cac91db77f7.md](../../cassettes/pen1/grupo-email-obter-pen1--1cac91db77f7.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `grupo-email-ciclo-pen2#3` → [grupo-email-ciclo-pen2--cf5d7805e812.md](../../cassettes/pen2/grupo-email-ciclo-pen2--cf5d7805e812.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `grupo-email-ciclo-ufrj#3` → [grupo-email-ciclo-ufrj--31fd12eefbae.md](../../cassettes/ufrj/grupo-email-ciclo-ufrj--31fd12eefbae.md)
- `grupo-email-obter-ufrj#2,3` → [grupo-email-obter-ufrj--b0f54cadb77d.md](../../cassettes/ufrj/grupo-email-obter-ufrj--b0f54cadb77d.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `grupo-email-ciclo-pen3#3` → [grupo-email-ciclo-pen3--d8c7dfa800fc.md](../../cassettes/pen3/grupo-email-ciclo-pen3--d8c7dfa800fc.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `grupo-email-ciclo-pen4#3` → [grupo-email-ciclo-pen4--3aaf3b017e99.md](../../cassettes/pen4/grupo-email-ciclo-pen4--3aaf3b017e99.md)

## go

Estado registrado no Todos: **demonstrada**.

- `grupo-email-ciclo-go#3` → [grupo-email-ciclo-go--4c17b6f4a7a8.md](../../cassettes/go/grupo-email-ciclo-go--4c17b6f4a7a8.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
