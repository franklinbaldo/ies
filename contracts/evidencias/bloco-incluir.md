---
type: OperationEvidence
title: bloco.incluir
operation: bloco.incluir
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 18
unresolved_steps: 0
---

# bloco.incluir

Os estados por instalação registram a matriz de demonstrações do Todos.
O teste da CLI inclui um documento em um bloco de assinatura e relê a
associação.
[Referência da operação](../cli/bloco-incluir.md) · [Evidência do IES](../../tests/aies_documento_cli/testes_bloco_incluir.rs)

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-unb#9` → [bloco-ciclo-unb--5b7bceedf419.md](../../cassettes/unb/bloco-ciclo-unb--5b7bceedf419.md)
- `bloco-devolver-unb#5` → [bloco-devolver-unb--f91bc4cdddf0.md](../../cassettes/unb/bloco-devolver-unb--f91bc4cdddf0.md)
- `bloco-disponibilizar-unb#6` → [bloco-disponibilizar-unb--e5e244620c3c.md](../../cassettes/unb/bloco-disponibilizar-unb--e5e244620c3c.md)
- `bloco-incluir-anotar-retirar-unb#3` → [bloco-incluir-anotar-retirar-unb--c3232a87e814.md](../../cassettes/unb/bloco-incluir-anotar-retirar-unb--c3232a87e814.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-pen1#9` → [bloco-ciclo-pen1--64e3be726ee5.md](../../cassettes/pen1/bloco-ciclo-pen1--64e3be726ee5.md)
- `bloco-disponibilizar-pen1#6` → [bloco-disponibilizar-pen1--11ecf08ab7ae.md](../../cassettes/pen1/bloco-disponibilizar-pen1--11ecf08ab7ae.md)
- `bloco-interno-processos-pen1#4` → [bloco-interno-processos-pen1--69795bb274d6.md](../../cassettes/pen1/bloco-interno-processos-pen1--69795bb274d6.md)
- `bloco-reuniao-ciclo-pen1#9` → [bloco-reuniao-ciclo-pen1--6f7d8329b52c.md](../../cassettes/pen1/bloco-reuniao-ciclo-pen1--6f7d8329b52c.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-pen2#9` → [bloco-ciclo-pen2--1b3b82ded33b.md](../../cassettes/pen2/bloco-ciclo-pen2--1b3b82ded33b.md)
- `bloco-disponibilizar-pen2#6` → [bloco-disponibilizar-pen2--8ee62988ae5c.md](../../cassettes/pen2/bloco-disponibilizar-pen2--8ee62988ae5c.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-ufrj#9` → [bloco-ciclo-ufrj--9119d6015d02.md](../../cassettes/ufrj/bloco-ciclo-ufrj--9119d6015d02.md)
- `bloco-devolver-ufrj#5` → [bloco-devolver-ufrj--5ec0a808f72d.md](../../cassettes/ufrj/bloco-devolver-ufrj--5ec0a808f72d.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-pen3#9` → [bloco-ciclo-pen3--de556c70c2ad.md](../../cassettes/pen3/bloco-ciclo-pen3--de556c70c2ad.md)
- `bloco-disponibilizar-pen3#6` → [bloco-disponibilizar-pen3--aec2a85f490e.md](../../cassettes/pen3/bloco-disponibilizar-pen3--aec2a85f490e.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-pen4#9` → [bloco-ciclo-pen4--76a9c903dca6.md](../../cassettes/pen4/bloco-ciclo-pen4--76a9c903dca6.md)
- `bloco-disponibilizar-pen4#6` → [bloco-disponibilizar-pen4--47ae19db9102.md](../../cassettes/pen4/bloco-disponibilizar-pen4--47ae19db9102.md)

## go

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-go#9` → [bloco-ciclo-go--9c382ec43dd0.md](../../cassettes/go/bloco-ciclo-go--9c382ec43dd0.md)
- `bloco-devolver-go#5` → [bloco-devolver-go--87741a72a8c9.md](../../cassettes/go/bloco-devolver-go--87741a72a8c9.md), [bloco-devolver-go--d0951370f2d8.md](../../cassettes/go/bloco-devolver-go--d0951370f2d8.md) (revisões não desambiguadas)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
