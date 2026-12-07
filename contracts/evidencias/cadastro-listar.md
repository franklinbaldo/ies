---
type: OperationEvidence
title: cadastro.listar
operation: cadastro.listar
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: false
ies_implemented: true
upstream_steps: 42
unresolved_steps: 0
---

# cadastro.listar

Os estados por instalação registram a matriz de demonstrações do Todos.
A CLI lê o catálogo de tipos de processo. A bancada verifica a saída e o
replay de Goiás confere o preenchimento da lista.
[Referência da operação](../cli/cadastro-listar-tipos-processo.md) · [Evidência do IES](../../tests/aies_processo_criar_cli/catalogo.rs)

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `cadastro-listas-unb#1,2,3,4,5,6` → [cadastro-listas-unb--c14b3e2a5529.md](../../cassettes/unb/cadastro-listas-unb--c14b3e2a5529.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `cadastro-listas-pen1#1,2,3,4,5,6` → [cadastro-listas-pen1--2076c78c9067.md](../../cassettes/pen1/cadastro-listas-pen1--2076c78c9067.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `cadastro-listas-pen2#1,2,3,4,5,6` → [cadastro-listas-pen2--7ce32354e10c.md](../../cassettes/pen2/cadastro-listas-pen2--7ce32354e10c.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `cadastro-listas-ufrj#1,2,3,4,5,6` → [cadastro-listas-ufrj--d9711bdddb18.md](../../cassettes/ufrj/cadastro-listas-ufrj--d9711bdddb18.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `cadastro-listas-pen3#1,2,3,4,5,6` → [cadastro-listas-pen3--89778fb22143.md](../../cassettes/pen3/cadastro-listas-pen3--89778fb22143.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `cadastro-listas-pen4#1,2,3,4,5,6` → [cadastro-listas-pen4--f1e31a2a439a.md](../../cassettes/pen4/cadastro-listas-pen4--f1e31a2a439a.md)

## go

Estado registrado no Todos: **demonstrada**.

- `cadastro-listas-go#1,2,3,4,5,6` → [cadastro-listas-go--beb707305040.md](../../cassettes/go/cadastro-listas-go--beb707305040.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
