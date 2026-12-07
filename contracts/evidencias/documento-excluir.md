---
type: OperationEvidence
title: documento.excluir
operation: documento.excluir
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 28
unresolved_steps: 0
---

# documento.excluir

Os estados por instalação registram a matriz de demonstrações do Todos.
A CLI confirma a exclusão oferecida e relê a árvore. O teste da bancada
confere a preservação dos vizinhos e do documento com ciência.
[Referência da operação](../cli/documento-excluir.md) · [Evidência do IES](../../tests/aies_documento_criar_cli/exclusao.rs)

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-unb#17` → [bloco-ciclo-unb--5b7bceedf419.md](../../cassettes/unb/bloco-ciclo-unb--5b7bceedf419.md)
- `bloco-devolver-unb#12` → [bloco-devolver-unb--f91bc4cdddf0.md](../../cassettes/unb/bloco-devolver-unb--f91bc4cdddf0.md)
- `documento-criar-corpo-unb#7` → [documento-criar-corpo-unb--8d351fe9cbfd.md](../../cassettes/unb/documento-criar-corpo-unb--8d351fe9cbfd.md)
- `documento-escritas-unb#18` → [documento-escritas-unb--36a904749e20.md](../../cassettes/unb/documento-escritas-unb--36a904749e20.md)
- `documento-publicacao-relacionada-unb#8` → [documento-publicacao-relacionada-unb--d5d4ce4596d1.md](../../cassettes/unb/documento-publicacao-relacionada-unb--d5d4ce4596d1.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-pen1#17` → [bloco-ciclo-pen1--64e3be726ee5.md](../../cassettes/pen1/bloco-ciclo-pen1--64e3be726ee5.md)
- `documento-escritas-pen1#16` → [documento-escritas-pen1--a6cac1d02f3e.md](../../cassettes/pen1/documento-escritas-pen1--a6cac1d02f3e.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-pen2#17` → [bloco-ciclo-pen2--1b3b82ded33b.md](../../cassettes/pen2/bloco-ciclo-pen2--1b3b82ded33b.md)
- `documento-escritas-pen2#18` → [documento-escritas-pen2--4c069633e74c.md](../../cassettes/pen2/documento-escritas-pen2--4c069633e74c.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-ufrj#17` → [bloco-ciclo-ufrj--9119d6015d02.md](../../cassettes/ufrj/bloco-ciclo-ufrj--9119d6015d02.md)
- `bloco-devolver-ufrj#12` → [bloco-devolver-ufrj--5ec0a808f72d.md](../../cassettes/ufrj/bloco-devolver-ufrj--5ec0a808f72d.md)
- `documento-escritas-ufrj#18` → [documento-escritas-ufrj--2241d2a8f71b.md](../../cassettes/ufrj/documento-escritas-ufrj--2241d2a8f71b.md)
- `documento-publicacao-relacionada-ufrj#8` → [documento-publicacao-relacionada-ufrj--3679271ff804.md](../../cassettes/ufrj/documento-publicacao-relacionada-ufrj--3679271ff804.md)
- `processo-escrita-ciclo-ufrj#8,10` → [processo-escrita-ciclo-ufrj--9b07e32f03c8.md](../../cassettes/ufrj/processo-escrita-ciclo-ufrj--9b07e32f03c8.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-pen3#17` → [bloco-ciclo-pen3--de556c70c2ad.md](../../cassettes/pen3/bloco-ciclo-pen3--de556c70c2ad.md)
- `documento-escritas-pen3#16` → [documento-escritas-pen3--38aad2ac9cc9.md](../../cassettes/pen3/documento-escritas-pen3--38aad2ac9cc9.md)
- `processo-escrita-ciclo-pen3#8,10` → [processo-escrita-ciclo-pen3--0bd247494de6.md](../../cassettes/pen3/processo-escrita-ciclo-pen3--0bd247494de6.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-pen4#17` → [bloco-ciclo-pen4--76a9c903dca6.md](../../cassettes/pen4/bloco-ciclo-pen4--76a9c903dca6.md)
- `documento-escritas-pen4#16` → [documento-escritas-pen4--d6ad65498fdd.md](../../cassettes/pen4/documento-escritas-pen4--d6ad65498fdd.md)
- `processo-escrita-ciclo-pen4#8,10` → [processo-escrita-ciclo-pen4--bc7c41370e64.md](../../cassettes/pen4/processo-escrita-ciclo-pen4--bc7c41370e64.md)

## go

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-go#17` → [bloco-ciclo-go--9c382ec43dd0.md](../../cassettes/go/bloco-ciclo-go--9c382ec43dd0.md)
- `bloco-devolver-go#12` → [bloco-devolver-go--87741a72a8c9.md](../../cassettes/go/bloco-devolver-go--87741a72a8c9.md), [bloco-devolver-go--d0951370f2d8.md](../../cassettes/go/bloco-devolver-go--d0951370f2d8.md) (revisões não desambiguadas)
- `documento-escritas-go#16` → [documento-escritas-go--16f83179ecaa.md](../../cassettes/go/documento-escritas-go--16f83179ecaa.md)
- `processo-escrita-ciclo-go#9,11` → [processo-escrita-ciclo-go--092d6ba86600.md](../../cassettes/go/processo-escrita-ciclo-go--092d6ba86600.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
