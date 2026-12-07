---
type: OperationEvidence
title: processo.sobrestar
operation: processo.sobrestar
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 7
unresolved_steps: 0
---

# processo.sobrestar

Os estados por instalação registram a matriz de demonstrações do Todos.
A CLI do IES envia o formulário de sobrestamento e relê a situação
do mesmo processo. O ensaio da CLI em 10 de novembro de 2026 passou
nas sete instalações de treinamento.
[Contrato](../cli/processo-sobrestar.md) ·
[Ensaio da CLI](../../docs/validacao-live/2026-11-10-escritas-em-lote-7-instalacoes.md) ·
[Teste da CLI e do anti-IES](../../tests/aies_sobrestamento_cli.rs)

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `processo-sobrestar-retomar-unb#4` → [processo-sobrestar-retomar-unb--cde2a847ebd8.md](../../cassettes/unb/processo-sobrestar-retomar-unb--cde2a847ebd8.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `processo-sobrestar-retomar-pen1#4` → [processo-sobrestar-retomar-pen1--851bf4c0107a.md](../../cassettes/pen1/processo-sobrestar-retomar-pen1--851bf4c0107a.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `processo-sobrestar-retomar-pen2#4` → [processo-sobrestar-retomar-pen2--cf6a2cb46c6f.md](../../cassettes/pen2/processo-sobrestar-retomar-pen2--cf6a2cb46c6f.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `processo-sobrestar-retomar-ufrj#4` → [processo-sobrestar-retomar-ufrj--51206475adb4.md](../../cassettes/ufrj/processo-sobrestar-retomar-ufrj--51206475adb4.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `processo-sobrestar-retomar-pen3#4` → [processo-sobrestar-retomar-pen3--69d65e7cffbc.md](../../cassettes/pen3/processo-sobrestar-retomar-pen3--69d65e7cffbc.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `processo-sobrestar-retomar-pen4#4` → [processo-sobrestar-retomar-pen4--a21a3a7cccf9.md](../../cassettes/pen4/processo-sobrestar-retomar-pen4--a21a3a7cccf9.md)

## go

Estado registrado no Todos: **demonstrada**.

- `processo-sobrestar-retomar-go#4` → [processo-sobrestar-retomar-go--4fb6c8fe18df.md](../../cassettes/go/processo-sobrestar-retomar-go--4fb6c8fe18df.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
