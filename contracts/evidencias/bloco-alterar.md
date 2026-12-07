---
type: OperationEvidence
title: bloco.alterar
operation: bloco.alterar
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 17
unresolved_steps: 0
---

# bloco.alterar

Os estados por instalação registram a matriz de demonstrações do Todos.
A CLI acrescenta um destino ao bloco na bancada e confere a alteração no
mesmo bloco.
[Referência da operação](../cli/blocos.md) · [Evidência do IES](../../tests/bloco_destino_https/composicao_integral.rs)

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `bloco-alterar-unb#4,6` → [bloco-alterar-unb--d36a8c8725eb.md](../../cassettes/unb/bloco-alterar-unb--d36a8c8725eb.md)
- `bloco-devolver-unb#4` → [bloco-devolver-unb--f91bc4cdddf0.md](../../cassettes/unb/bloco-devolver-unb--f91bc4cdddf0.md)
- `bloco-disponibilizar-unb#4` → [bloco-disponibilizar-unb--e5e244620c3c.md](../../cassettes/unb/bloco-disponibilizar-unb--e5e244620c3c.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `bloco-disponibilizar-pen1#4` → [bloco-disponibilizar-pen1--11ecf08ab7ae.md](../../cassettes/pen1/bloco-disponibilizar-pen1--11ecf08ab7ae.md)
- `bloco-interno-ciclo-pen1#6` → [bloco-interno-ciclo-pen1--f0fb8e5dfd6c.md](../../cassettes/pen1/bloco-interno-ciclo-pen1--f0fb8e5dfd6c.md)
- `bloco-reuniao-ciclo-pen1#7` → [bloco-reuniao-ciclo-pen1--6f7d8329b52c.md](../../cassettes/pen1/bloco-reuniao-ciclo-pen1--6f7d8329b52c.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `bloco-disponibilizar-pen2#4` → [bloco-disponibilizar-pen2--8ee62988ae5c.md](../../cassettes/pen2/bloco-disponibilizar-pen2--8ee62988ae5c.md)
- `bloco-interno-ciclo-pen2#6` → [bloco-interno-ciclo-pen2--a44edf5a5493.md](../../cassettes/pen2/bloco-interno-ciclo-pen2--a44edf5a5493.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `bloco-devolver-ufrj#4` → [bloco-devolver-ufrj--5ec0a808f72d.md](../../cassettes/ufrj/bloco-devolver-ufrj--5ec0a808f72d.md)
- `bloco-interno-ciclo-ufrj#6` → [bloco-interno-ciclo-ufrj--293749f1b903.md](../../cassettes/ufrj/bloco-interno-ciclo-ufrj--293749f1b903.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `bloco-disponibilizar-pen3#4` → [bloco-disponibilizar-pen3--aec2a85f490e.md](../../cassettes/pen3/bloco-disponibilizar-pen3--aec2a85f490e.md)
- `bloco-interno-ciclo-pen3#6` → [bloco-interno-ciclo-pen3--35fb560c9561.md](../../cassettes/pen3/bloco-interno-ciclo-pen3--35fb560c9561.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `bloco-disponibilizar-pen4#4` → [bloco-disponibilizar-pen4--47ae19db9102.md](../../cassettes/pen4/bloco-disponibilizar-pen4--47ae19db9102.md)
- `bloco-interno-ciclo-pen4#6` → [bloco-interno-ciclo-pen4--b3e60b30fe27.md](../../cassettes/pen4/bloco-interno-ciclo-pen4--b3e60b30fe27.md)

## go

Estado registrado no Todos: **demonstrada**.

- `bloco-devolver-go#4` → [bloco-devolver-go--87741a72a8c9.md](../../cassettes/go/bloco-devolver-go--87741a72a8c9.md), [bloco-devolver-go--d0951370f2d8.md](../../cassettes/go/bloco-devolver-go--d0951370f2d8.md) (revisões não desambiguadas)
- `bloco-interno-ciclo-go#6` → [bloco-interno-ciclo-go--db0d47ba2ff4.md](../../cassettes/go/bloco-interno-ciclo-go--db0d47ba2ff4.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
