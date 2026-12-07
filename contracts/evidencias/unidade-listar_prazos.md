---
type: OperationEvidence
title: unidade.listar_prazos
operation: unidade.listar_prazos
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: false
ies_implemented: true
upstream_steps: 7
unresolved_steps: 0
---

# unidade.listar_prazos

Origem: matriz de demonstrações do Todos. O IES implementa a leitura
da página publicada em [`unidade listar-prazos`](../cli/unidade-listar-prazos.md).
O replay usa dois GETs de Goiás e da UnB, com 37 e 10 registros. As posições
no HTTP gravado são 0 e 146 em Goiás, e 0 e 9 na UnB.
Os estados abaixo pertencem ao Todos, não são vereditos do IES.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `unidade-listagens-unb#3` → [unidade-listagens-unb--c15f49b7d3c8.md](../../cassettes/unb/unidade-listagens-unb--c15f49b7d3c8.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `unidade-listagens-pen1#3` → [unidade-listagens-pen1--8e8a0d08f04c.md](../../cassettes/pen1/unidade-listagens-pen1--8e8a0d08f04c.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `unidade-listagens-pen2#3` → [unidade-listagens-pen2--9abf29daa712.md](../../cassettes/pen2/unidade-listagens-pen2--9abf29daa712.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `unidade-listagens-ufrj#3` → [unidade-listagens-ufrj--57fa2e52f11a.md](../../cassettes/ufrj/unidade-listagens-ufrj--57fa2e52f11a.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `unidade-listagens-pen3#3` → [unidade-listagens-pen3--3b44af03fde1.md](../../cassettes/pen3/unidade-listagens-pen3--3b44af03fde1.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `unidade-listagens-pen4#3` → [unidade-listagens-pen4--773bde84df0a.md](../../cassettes/pen4/unidade-listagens-pen4--773bde84df0a.md)

## go

Estado registrado no Todos: **demonstrada**.

- `unidade-listagens-go#3` → [unidade-listagens-go--2ea07a6d26ed.md](../../cassettes/go/unidade-listagens-go--2ea07a6d26ed.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
