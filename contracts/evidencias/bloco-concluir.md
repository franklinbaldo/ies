---
type: OperationEvidence
title: bloco.concluir
operation: bloco.concluir
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 8
unresolved_steps: 0
---

# bloco.concluir

Os estados por instalação registram a matriz de demonstrações do Todos.
A bancada confirma a conclusão do bloco gerado e confere a lista relida.
[Referência da operação](../cli/bloco-concluir.md) · [Evidência do IES](../../tests/aies_bloco_cli/cadeia.rs)

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `bloco-concluir-unb#4` → [bloco-concluir-unb--2b056fc99dad.md](../../cassettes/unb/bloco-concluir-unb--2b056fc99dad.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `bloco-interno-ciclo-pen1#8` → [bloco-interno-ciclo-pen1--f0fb8e5dfd6c.md](../../cassettes/pen1/bloco-interno-ciclo-pen1--f0fb8e5dfd6c.md)
- `bloco-reuniao-ciclo-pen1#14` → [bloco-reuniao-ciclo-pen1--6f7d8329b52c.md](../../cassettes/pen1/bloco-reuniao-ciclo-pen1--6f7d8329b52c.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `bloco-interno-ciclo-pen2#8` → [bloco-interno-ciclo-pen2--a44edf5a5493.md](../../cassettes/pen2/bloco-interno-ciclo-pen2--a44edf5a5493.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `bloco-interno-ciclo-ufrj#8` → [bloco-interno-ciclo-ufrj--293749f1b903.md](../../cassettes/ufrj/bloco-interno-ciclo-ufrj--293749f1b903.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `bloco-interno-ciclo-pen3#8` → [bloco-interno-ciclo-pen3--35fb560c9561.md](../../cassettes/pen3/bloco-interno-ciclo-pen3--35fb560c9561.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `bloco-interno-ciclo-pen4#8` → [bloco-interno-ciclo-pen4--b3e60b30fe27.md](../../cassettes/pen4/bloco-interno-ciclo-pen4--b3e60b30fe27.md)

## go

Estado registrado no Todos: **demonstrada**.

- `bloco-interno-ciclo-go#8` → [bloco-interno-ciclo-go--db0d47ba2ff4.md](../../cassettes/go/bloco-interno-ciclo-go--db0d47ba2ff4.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
