---
type: OperationEvidence
title: grupo_acompanhamento.alterar
operation: grupo_acompanhamento.alterar
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 7
unresolved_steps: 0
---

# grupo_acompanhamento.alterar

O replay percorre o link de alteração, o formulário, a resposta 302
e o catálogo relido em PEN1, Goiás, UFRJ e UnB. Confere que o grupo
mantém o ID e recebe o novo nome. O IES deriva o corpo do POST a partir
dos controles servidos, pois o gravador registra o método e a resposta.

A bancada atualiza o catálogo e as referências do grupo na mesma
transação SQLite. Ensaio ao vivo em treinamento: `NOT_RUN`.

[Contrato da CLI](../cli/grupo-acompanhamento-alterar.md)

Os estados abaixo vêm da matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `grupo-acompanhamento-ciclo-unb#6` → [grupo-acompanhamento-ciclo-unb--059dd5f2d67b.md](../../cassettes/unb/grupo-acompanhamento-ciclo-unb--059dd5f2d67b.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `grupo-acompanhamento-ciclo-pen1#6` → [grupo-acompanhamento-ciclo-pen1--f00ee38653c1.md](../../cassettes/pen1/grupo-acompanhamento-ciclo-pen1--f00ee38653c1.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `grupo-acompanhamento-ciclo-pen2#6` → [grupo-acompanhamento-ciclo-pen2--5838fa8fce4b.md](../../cassettes/pen2/grupo-acompanhamento-ciclo-pen2--5838fa8fce4b.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `grupo-acompanhamento-ciclo-ufrj#6` → [grupo-acompanhamento-ciclo-ufrj--74c25fd954d7.md](../../cassettes/ufrj/grupo-acompanhamento-ciclo-ufrj--74c25fd954d7.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `grupo-acompanhamento-ciclo-pen3#6` → [grupo-acompanhamento-ciclo-pen3--644306b4510a.md](../../cassettes/pen3/grupo-acompanhamento-ciclo-pen3--644306b4510a.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `grupo-acompanhamento-ciclo-pen4#6` → [grupo-acompanhamento-ciclo-pen4--d268a726a0f2.md](../../cassettes/pen4/grupo-acompanhamento-ciclo-pen4--d268a726a0f2.md)

## go

Estado registrado no Todos: **demonstrada**.

- `grupo-acompanhamento-ciclo-go#6` → [grupo-acompanhamento-ciclo-go--085eff32edc1.md](../../cassettes/go/grupo-acompanhamento-ciclo-go--085eff32edc1.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
