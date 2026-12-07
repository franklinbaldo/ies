---
type: OperationEvidence
title: unidade.painel
operation: unidade.painel
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: false
ies_implemented: true
upstream_steps: 7
unresolved_steps: 0
---

# unidade.painel

`ies unidade painel` lê os quadros publicados para a unidade ativa. A bancada verifica
os quadros e o escopo da unidade, e o replay passou nas sete instalações.
[Teste da leitura do painel](../../tests/aies_comentarios_cli/unidade_painel.rs#L6) · [Replay do painel](https://github.com/franklinbaldo/ies/actions/runs/47877550142)

Os estados por instalação registram a matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `unidade-painel-controle-unb#1` → [unidade-painel-controle-unb--3008a3943807.md](../../cassettes/unb/unidade-painel-controle-unb--3008a3943807.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `unidade-painel-controle-pen1#1` → [unidade-painel-controle-pen1--5a4b1d4eb87d.md](../../cassettes/pen1/unidade-painel-controle-pen1--5a4b1d4eb87d.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `unidade-painel-controle-pen2#1` → [unidade-painel-controle-pen2--093f089b33ce.md](../../cassettes/pen2/unidade-painel-controle-pen2--093f089b33ce.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `unidade-painel-controle-ufrj#1` → [unidade-painel-controle-ufrj--e2c2142516e0.md](../../cassettes/ufrj/unidade-painel-controle-ufrj--e2c2142516e0.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `unidade-painel-controle-pen3#1` → [unidade-painel-controle-pen3--057576108a41.md](../../cassettes/pen3/unidade-painel-controle-pen3--057576108a41.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `unidade-painel-controle-pen4#1` → [unidade-painel-controle-pen4--2f8828067704.md](../../cassettes/pen4/unidade-painel-controle-pen4--2f8828067704.md)

## go

Estado registrado no Todos: **demonstrada**.

- `unidade-painel-controle-go#1` → [unidade-painel-controle-go--501a577214db.md](../../cassettes/go/unidade-painel-controle-go--501a577214db.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
