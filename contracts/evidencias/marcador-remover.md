---
type: OperationEvidence
title: marcador.remover
operation: marcador.remover
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 7
unresolved_steps: 0
---

# marcador.remover

`ies processo marcar NUP --retirar RÓTULO --confirmar` retira o marcador
com um POST e relê o processo para conferir a retirada. O ensaio de
20 de novembro de 2026 registrou o cenário nas sete instalações.
[Teste de retirada](../../tests/aies_marcadores_cli.rs#L510) ·
[Ensaio em treinamento](../../docs/validacao-live/2026-11-20-promocao-7-instalacoes.md#resultado).

Os estados abaixo pertencem ao Todos, não são vereditos do IES.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `marcador-escritas-unb#10` → [marcador-escritas-unb--d380f9b1bd77.md](../../cassettes/unb/marcador-escritas-unb--d380f9b1bd77.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `marcador-escritas-pen1#10` → [marcador-escritas-pen1--7b1fc804189f.md](../../cassettes/pen1/marcador-escritas-pen1--7b1fc804189f.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `marcador-escritas-pen2#10` → [marcador-escritas-pen2--50f1ece0ccfa.md](../../cassettes/pen2/marcador-escritas-pen2--50f1ece0ccfa.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `marcador-escritas-ufrj#10` → [marcador-escritas-ufrj--93c12886b4dd.md](../../cassettes/ufrj/marcador-escritas-ufrj--93c12886b4dd.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `marcador-escritas-pen3#10` → [marcador-escritas-pen3--23493f6979fa.md](../../cassettes/pen3/marcador-escritas-pen3--23493f6979fa.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `marcador-escritas-pen4#10` → [marcador-escritas-pen4--584db9430706.md](../../cassettes/pen4/marcador-escritas-pen4--584db9430706.md)

## go

Estado registrado no Todos: **demonstrada**.

- `marcador-escritas-go#10` → [marcador-escritas-go--7c45b39d550f.md](../../cassettes/go/marcador-escritas-go--7c45b39d550f.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
