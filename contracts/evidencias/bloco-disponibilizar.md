---
type: OperationEvidence
title: bloco.disponibilizar
operation: bloco.disponibilizar
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 13
unresolved_steps: 0
---

# bloco.disponibilizar

Os estados por instalação registram a matriz de demonstrações do Todos.
O teste de ponta a ponta disponibiliza o bloco e confere a passagem entre
unidades no mesmo SQLite.
[Referência da operação](../cli/bloco-disponibilizar.md) · [Evidência do IES](../../tests/aies_bloco_cli/cadeia.rs)

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `bloco-devolver-unb#6` → [bloco-devolver-unb--f91bc4cdddf0.md](../../cassettes/unb/bloco-devolver-unb--f91bc4cdddf0.md)
- `bloco-disponibilizar-unb#8,11` → [bloco-disponibilizar-unb--e5e244620c3c.md](../../cassettes/unb/bloco-disponibilizar-unb--e5e244620c3c.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `bloco-disponibilizar-pen1#8,11` → [bloco-disponibilizar-pen1--11ecf08ab7ae.md](../../cassettes/pen1/bloco-disponibilizar-pen1--11ecf08ab7ae.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `bloco-disponibilizar-pen2#8,11` → [bloco-disponibilizar-pen2--8ee62988ae5c.md](../../cassettes/pen2/bloco-disponibilizar-pen2--8ee62988ae5c.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `bloco-devolver-ufrj#6` → [bloco-devolver-ufrj--5ec0a808f72d.md](../../cassettes/ufrj/bloco-devolver-ufrj--5ec0a808f72d.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `bloco-disponibilizar-pen3#8,11` → [bloco-disponibilizar-pen3--aec2a85f490e.md](../../cassettes/pen3/bloco-disponibilizar-pen3--aec2a85f490e.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `bloco-disponibilizar-pen4#8,11` → [bloco-disponibilizar-pen4--47ae19db9102.md](../../cassettes/pen4/bloco-disponibilizar-pen4--47ae19db9102.md)

## go

Estado registrado no Todos: **demonstrada**.

- `bloco-devolver-go#6` → [bloco-devolver-go--87741a72a8c9.md](../../cassettes/go/bloco-devolver-go--87741a72a8c9.md), [bloco-devolver-go--d0951370f2d8.md](../../cassettes/go/bloco-devolver-go--d0951370f2d8.md) (revisões não desambiguadas)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
