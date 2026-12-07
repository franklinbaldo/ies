---
type: OperationEvidence
title: processo.alterar
operation: processo.alterar
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 31
unresolved_steps: 0
---

# processo.alterar

`ies processo alterar` confirma alterações por releitura do cadastro. No PEN3, a CLI
incluiu e retirou assunto de um cadastro público em duas operações confirmadas.
[Captura dos POSTs e ensaio da CLI no PEN3](../../docs/validacao-live/2026-12-06-pen3-assuntos-post.md)

Os estados por instalação registram a matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `processo-alterar-unb#4,6,8,10,12` → [processo-alterar-unb--01a51d712e73.md](../../cassettes/unb/processo-alterar-unb--01a51d712e73.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `processo-alterar-tipo-pen1#4` → [processo-alterar-tipo-pen1--ffba49819352.md](../../cassettes/pen1/processo-alterar-tipo-pen1--ffba49819352.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `processo-alterar-pen2#4,6,8,10,12` → [processo-alterar-pen2--16139f404f98.md](../../cassettes/pen2/processo-alterar-pen2--16139f404f98.md), [processo-alterar-pen2--938a6ca81bb3.md](../../cassettes/pen2/processo-alterar-pen2--938a6ca81bb3.md) (revisões não desambiguadas)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `processo-alterar-ufrj#4,6,8,10,12` → [processo-alterar-ufrj--36af27722d41.md](../../cassettes/ufrj/processo-alterar-ufrj--36af27722d41.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `processo-alterar-pen3#4,6,8,10,12` → [processo-alterar-pen3--437de1be92fd.md](../../cassettes/pen3/processo-alterar-pen3--437de1be92fd.md), [processo-alterar-pen3--7900a5e47463.md](../../cassettes/pen3/processo-alterar-pen3--7900a5e47463.md) (revisões não desambiguadas)

## pen4

Estado registrado no Todos: **demonstrada**.

- `processo-alterar-pen4#4,6,8,10,12` → [processo-alterar-pen4--879d313f1513.md](../../cassettes/pen4/processo-alterar-pen4--879d313f1513.md)

## go

Estado registrado no Todos: **demonstrada**.

- `processo-alterar-go#4,6,8,10,12` → [processo-alterar-go--f97c433b5e31.md](../../cassettes/go/processo-alterar-go--f97c433b5e31.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
