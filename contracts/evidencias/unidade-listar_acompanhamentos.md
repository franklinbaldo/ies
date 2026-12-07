---
type: OperationEvidence
title: unidade.listar_acompanhamentos
operation: unidade.listar_acompanhamentos
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: false
ies_implemented: true
upstream_steps: 7
unresolved_steps: 0
---

# unidade.listar_acompanhamentos

A CLI do IES lê Acompanhamento Especial e restaura a página de origem
se a lista for paginada. Os replays cobrem a primeira resposta
das sete instalações e as sequências integrais de Goiás (850 registros
em 17 páginas) e UnB (73 em duas páginas), com retorno à página inicial.
PEN4 cobre zero registros com contador explícito e área de tabela vazia.
As respostas originais publicam os controles usados para derivar o POST de
paginação. O gravador preserva as respostas e os métodos, sem os corpos
dos POSTs.

A bancada usa o SQLite da unidade e comprova dois GETs e dois POSTs
consultivos com o binário. Ensaio ao vivo em treinamento: `NOT_RUN`.

[Contrato da CLI](../cli/unidade-listar-acompanhamentos.md)

Os estados abaixo vêm da matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `unidade-listagens-unb#4` → [unidade-listagens-unb--c15f49b7d3c8.md](../../cassettes/unb/unidade-listagens-unb--c15f49b7d3c8.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `unidade-listagens-pen1#4` → [unidade-listagens-pen1--8e8a0d08f04c.md](../../cassettes/pen1/unidade-listagens-pen1--8e8a0d08f04c.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `unidade-listagens-pen2#4` → [unidade-listagens-pen2--9abf29daa712.md](../../cassettes/pen2/unidade-listagens-pen2--9abf29daa712.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `unidade-listagens-ufrj#4` → [unidade-listagens-ufrj--57fa2e52f11a.md](../../cassettes/ufrj/unidade-listagens-ufrj--57fa2e52f11a.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `unidade-listagens-pen3#4` → [unidade-listagens-pen3--3b44af03fde1.md](../../cassettes/pen3/unidade-listagens-pen3--3b44af03fde1.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `unidade-listagens-pen4#4` → [unidade-listagens-pen4--773bde84df0a.md](../../cassettes/pen4/unidade-listagens-pen4--773bde84df0a.md)

## go

Estado registrado no Todos: **demonstrada**.

- `unidade-listagens-go#4` → [unidade-listagens-go--2ea07a6d26ed.md](../../cassettes/go/unidade-listagens-go--2ea07a6d26ed.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
