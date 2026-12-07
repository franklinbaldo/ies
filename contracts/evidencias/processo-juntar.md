---
type: OperationEvidence
title: processo.juntar
operation: processo.juntar
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 19
unresolved_steps: 0
---

# processo.juntar

`ies processo juntar` inclui PDFs nato-digitais de acesso público. A bancada confirma
dois documentos e confere os bytes de cada PDF pelo número SEI.
[Teste da juntada de dois PDFs](../../tests/aies_pdf_externo_cli/lote.rs#L4) · [Replay da UnB](https://github.com/franklinbaldo/ies/actions/runs/47902698824)

Os estados por instalação registram a matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `documento-escritas-unb#16` → [documento-escritas-unb--36a904749e20.md](../../cassettes/unb/documento-escritas-unb--36a904749e20.md)
- `documento-mover-cancelar-unb#9` → [documento-mover-cancelar-unb--0c37c22872c9.md](../../cassettes/unb/documento-mover-cancelar-unb--0c37c22872c9.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `documento-escritas-pen1#14` → [documento-escritas-pen1--a6cac1d02f3e.md](../../cassettes/pen1/documento-escritas-pen1--a6cac1d02f3e.md)
- `documento-mover-cancelar-pen1#9` → [documento-mover-cancelar-pen1--0c59af5df1ba.md](../../cassettes/pen1/documento-mover-cancelar-pen1--0c59af5df1ba.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `documento-escritas-pen2#16` → [documento-escritas-pen2--4c069633e74c.md](../../cassettes/pen2/documento-escritas-pen2--4c069633e74c.md)
- `documento-mover-cancelar-pen2#9` → [documento-mover-cancelar-pen2--2375a0354d05.md](../../cassettes/pen2/documento-mover-cancelar-pen2--2375a0354d05.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `documento-consultar-fechado-ufrj#5` → [documento-consultar-fechado-ufrj--f018ca2b1c8f.md](../../cassettes/ufrj/documento-consultar-fechado-ufrj--f018ca2b1c8f.md)
- `documento-escritas-ufrj#16` → [documento-escritas-ufrj--2241d2a8f71b.md](../../cassettes/ufrj/documento-escritas-ufrj--2241d2a8f71b.md)
- `documento-mover-cancelar-ufrj#8` → [documento-mover-cancelar-ufrj--de1301eb5634.md](../../cassettes/ufrj/documento-mover-cancelar-ufrj--de1301eb5634.md)
- `processo-escrita-ciclo-ufrj#6` → [processo-escrita-ciclo-ufrj--9b07e32f03c8.md](../../cassettes/ufrj/processo-escrita-ciclo-ufrj--9b07e32f03c8.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `documento-escritas-pen3#14` → [documento-escritas-pen3--38aad2ac9cc9.md](../../cassettes/pen3/documento-escritas-pen3--38aad2ac9cc9.md)
- `documento-mover-cancelar-pen3#8` → [documento-mover-cancelar-pen3--60eb468849de.md](../../cassettes/pen3/documento-mover-cancelar-pen3--60eb468849de.md)
- `processo-escrita-ciclo-pen3#6` → [processo-escrita-ciclo-pen3--0bd247494de6.md](../../cassettes/pen3/processo-escrita-ciclo-pen3--0bd247494de6.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `documento-escritas-pen4#14` → [documento-escritas-pen4--d6ad65498fdd.md](../../cassettes/pen4/documento-escritas-pen4--d6ad65498fdd.md)
- `documento-mover-cancelar-pen4#9` → [documento-mover-cancelar-pen4--55cfedad7880.md](../../cassettes/pen4/documento-mover-cancelar-pen4--55cfedad7880.md)
- `processo-escrita-ciclo-pen4#6` → [processo-escrita-ciclo-pen4--bc7c41370e64.md](../../cassettes/pen4/processo-escrita-ciclo-pen4--bc7c41370e64.md)

## go

Estado registrado no Todos: **demonstrada**.

- `documento-escritas-go#14` → [documento-escritas-go--16f83179ecaa.md](../../cassettes/go/documento-escritas-go--16f83179ecaa.md)
- `documento-mover-cancelar-go#7` → [documento-mover-cancelar-go--a152c0306b45.md](../../cassettes/go/documento-mover-cancelar-go--a152c0306b45.md)
- `processo-escrita-ciclo-go#7` → [processo-escrita-ciclo-go--092d6ba86600.md](../../cassettes/go/processo-escrita-ciclo-go--092d6ba86600.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
