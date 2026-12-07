---
type: OperationEvidence
title: unidade.listar_sobrestados
operation: unidade.listar_sobrestados
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: false
ies_implemented: true
upstream_steps: 7
unresolved_steps: 0
---

# unidade.listar_sobrestados

O IES lê o Controle e a lista observada no comando `ies unidade sobrestados`. Os estados por instalação vêm da matriz de demonstrações do Todos. [Contrato do comando](../cli/unidade-sobrestados.md).

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `unidade-listagens-unb#5` → [unidade-listagens-unb--c15f49b7d3c8.md](../../cassettes/unb/unidade-listagens-unb--c15f49b7d3c8.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `unidade-listagens-pen1#5` → [unidade-listagens-pen1--8e8a0d08f04c.md](../../cassettes/pen1/unidade-listagens-pen1--8e8a0d08f04c.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `unidade-listagens-pen2#5` → [unidade-listagens-pen2--9abf29daa712.md](../../cassettes/pen2/unidade-listagens-pen2--9abf29daa712.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `unidade-listagens-ufrj#5` → [unidade-listagens-ufrj--57fa2e52f11a.md](../../cassettes/ufrj/unidade-listagens-ufrj--57fa2e52f11a.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `unidade-listagens-pen3#5` → [unidade-listagens-pen3--3b44af03fde1.md](../../cassettes/pen3/unidade-listagens-pen3--3b44af03fde1.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `unidade-listagens-pen4#5` → [unidade-listagens-pen4--773bde84df0a.md](../../cassettes/pen4/unidade-listagens-pen4--773bde84df0a.md)

## go

Estado registrado no Todos: **demonstrada**.

- `unidade-listagens-go#5` → [unidade-listagens-go--2ea07a6d26ed.md](../../cassettes/go/unidade-listagens-go--2ea07a6d26ed.md)

## Respostas de leitura

Os sete roteiros contêm um GET 200 de `procedimento_sobrestado_listar` em ISO-8859-1. O link publicado no Controle resolve para o endereço observado. A lista registra 1 linha no PEN1, 3 no PEN2, 2 na UFRJ, 1 no PEN3 e 7 em Goiás. A UnB e o PEN4 publicam `Nenhum registro encontrado.` na área da tabela. Todas as células de vinculação estão vazias. As listas observadas usam uma única página.

O replay `unidade_sobrestados::acervo::replay_listar_sobrestados_original` confere os roteiros offline pelo mesmo fluxo de leitura da CLI. Ensaio novo no SEI de treinamento `NOT_RUN`.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
