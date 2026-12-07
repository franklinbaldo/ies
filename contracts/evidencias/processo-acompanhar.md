---
type: OperationEvidence
title: processo.acompanhar
operation: processo.acompanhar
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 34
unresolved_steps: 0
---

# processo.acompanhar

`ies processo acompanhar` grava o acompanhamento e oferece `--deixar` para retirá-lo.
O ensaio registrou a gravação em sete instalações em 20/11 e a retirada em seis em
05/12. Nessa segunda rodada, a UnB ficou `NOT_RUN`.
[Ensaio da gravação](../../docs/validacao-live/2026-11-20-promocao-7-instalacoes.md#resultado) · [Ensaio da retirada](../../docs/validacao-live/2026-12-05-promocao-escritas-6-instalacoes.md#resultados-por-instalação-alcançável)

Os estados por instalação registram a matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `processo-acompanhar-alterar-unb#3,5,6,7,9,10` → [processo-acompanhar-alterar-unb--ae067b73d1df.md](../../cassettes/unb/processo-acompanhar-alterar-unb--ae067b73d1df.md)
- `processo-acompanhar-unb#4,7,9,11` → [processo-acompanhar-unb--4e19a6146bc4.md](../../cassettes/unb/processo-acompanhar-unb--4e19a6146bc4.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `processo-acompanhar-pen1#4,7,9,11` → [processo-acompanhar-pen1--4c1e1ee1d144.md](../../cassettes/pen1/processo-acompanhar-pen1--4c1e1ee1d144.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `processo-acompanhar-pen2#4,7,9,11` → [processo-acompanhar-pen2--7390fafa30cc.md](../../cassettes/pen2/processo-acompanhar-pen2--7390fafa30cc.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `processo-acompanhar-ufrj#4,7,9,11` → [processo-acompanhar-ufrj--c601ca184ae6.md](../../cassettes/ufrj/processo-acompanhar-ufrj--c601ca184ae6.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `processo-acompanhar-pen3#4,7,9,11` → [processo-acompanhar-pen3--31e9a77929c9.md](../../cassettes/pen3/processo-acompanhar-pen3--31e9a77929c9.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `processo-acompanhar-pen4#4,7,9,11` → [processo-acompanhar-pen4--73c8127b95f4.md](../../cassettes/pen4/processo-acompanhar-pen4--73c8127b95f4.md)

## go

Estado registrado no Todos: **demonstrada**.

- `processo-acompanhar-go#4,7,9,11` → [processo-acompanhar-go--d8a021f54e68.md](../../cassettes/go/processo-acompanhar-go--d8a021f54e68.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
