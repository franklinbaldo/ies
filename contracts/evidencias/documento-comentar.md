---
type: OperationEvidence
title: documento.comentar
operation: documento.comentar
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 7
unresolved_steps: 0
---

# documento.comentar

Os estados por instalação registram a matriz de demonstrações do Todos.
A bancada cadastra o comentário por um POST e confirma o ID e o texto na
lista. O replay de Goiás confere o ciclo gravado.
[Referência da operação](../cli/documento-comentar.md) · [Evidência do IES](https://github.com/franklinbaldo/ies/actions/runs/47864812942)

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `comentarios-ciclo-unb#6` → [comentarios-ciclo-unb--c7d0c8a53b5e.md](../../cassettes/unb/comentarios-ciclo-unb--c7d0c8a53b5e.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `comentarios-ciclo-pen1#6` → [comentarios-ciclo-pen1--64e37f041d62.md](../../cassettes/pen1/comentarios-ciclo-pen1--64e37f041d62.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `comentarios-ciclo-pen2#6` → [comentarios-ciclo-pen2--23ae97b720e8.md](../../cassettes/pen2/comentarios-ciclo-pen2--23ae97b720e8.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `comentarios-ciclo-ufrj#6` → [comentarios-ciclo-ufrj--6a443c99186b.md](../../cassettes/ufrj/comentarios-ciclo-ufrj--6a443c99186b.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `comentarios-ciclo-pen3#6` → [comentarios-ciclo-pen3--a3febc3da646.md](../../cassettes/pen3/comentarios-ciclo-pen3--a3febc3da646.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `comentarios-ciclo-pen4#6` → [comentarios-ciclo-pen4--a76f4c52f70e.md](../../cassettes/pen4/comentarios-ciclo-pen4--a76f4c52f70e.md)

## go

Estado registrado no Todos: **demonstrada**.

- `comentarios-ciclo-go#6` → [comentarios-ciclo-go--76c984b41a29.md](../../cassettes/go/comentarios-ciclo-go--76c984b41a29.md), [comentarios-ciclo-go--8bf61843326d.md](../../cassettes/go/comentarios-ciclo-go--8bf61843326d.md) (revisões não desambiguadas)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
