---
type: OperationEvidence
title: processo.andamento
operation: processo.andamento
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 7
unresolved_steps: 0
---

# processo.andamento

`ies processo andamento` registra uma descrição em um único POST ao confirmar e
confere a inclusão por releitura do histórico.
[Teste da CLI com confirmação e releitura](../../tests/aies_andamento_cli.rs#L454) · [Ensaio em treinamento](../../docs/validacao-live/2026-11-10-cobertura-7-instalacoes.md#andamento-processo-a)

Os estados por instalação registram a matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `processo-andamento-registrar-unb#4` → [processo-andamento-registrar-unb--111df7e25e1e.md](../../cassettes/unb/processo-andamento-registrar-unb--111df7e25e1e.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `processo-andamento-registrar-pen1#4` → [processo-andamento-registrar-pen1--77bab3b27177.md](../../cassettes/pen1/processo-andamento-registrar-pen1--77bab3b27177.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `processo-andamento-registrar-pen2#4` → [processo-andamento-registrar-pen2--5e9c7e0370ab.md](../../cassettes/pen2/processo-andamento-registrar-pen2--5e9c7e0370ab.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `processo-andamento-registrar-ufrj#4` → [processo-andamento-registrar-ufrj--e5f3fe576c6b.md](../../cassettes/ufrj/processo-andamento-registrar-ufrj--e5f3fe576c6b.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `processo-andamento-registrar-pen3#4` → [processo-andamento-registrar-pen3--1849ae95804d.md](../../cassettes/pen3/processo-andamento-registrar-pen3--1849ae95804d.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `processo-andamento-registrar-pen4#4` → [processo-andamento-registrar-pen4--d273cd35a6f3.md](../../cassettes/pen4/processo-andamento-registrar-pen4--d273cd35a6f3.md)

## go

Estado registrado no Todos: **demonstrada**.

- `processo-andamento-registrar-go#4` → [processo-andamento-registrar-go--3d46a9421f08.md](../../cassettes/go/processo-andamento-registrar-go--3d46a9421f08.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
