---
type: OperationEvidence
title: processo.ponto_de_controle
operation: processo.ponto_de_controle
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 8
unresolved_steps: 0
---

# processo.ponto_de_controle

`ies processo ponto-de-controle` seleciona uma opção ofertada ou retira o ponto atual.
A bancada confirma a seleção relida e o novo registro no histórico.
[Teste da alteração e retirada do ponto](../../tests/aies_comentarios_cli/pontos_de_controle.rs#L139) · [Replay da UFRJ](https://github.com/franklinbaldo/ies/actions/runs/47861385007)

Os estados por instalação registram a matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **na**.

Motivo registrado: a unidade de teste não tem pontos de controle cadastrados: medido em 2026-10-21, a barra do processo não publica andamento_situacao_gerenciar (unb), e ler e pôr o ponto são recusados como não suportados (processo-ponto-de-controle-ausente-unb); o ciclo está demonstrado na UFRJ

- `processo-ponto-de-controle-ausente-unb#4` → [processo-ponto-de-controle-ausente-unb--9edd2a5bbe3b.md](../../cassettes/unb/processo-ponto-de-controle-ausente-unb--9edd2a5bbe3b.md)

## pen1

Estado registrado no Todos: **na**.

Motivo registrado: a unidade de teste não tem pontos de controle cadastrados: medido em 2026-10-21, a barra do processo não publica andamento_situacao_gerenciar (pen1), e ler e pôr o ponto são recusados como não suportados (processo-ponto-de-controle-ausente-pen1); o ciclo está demonstrado na UFRJ

- `processo-ponto-de-controle-ausente-pen1#4` → [processo-ponto-de-controle-ausente-pen1--220939b4aaa2.md](../../cassettes/pen1/processo-ponto-de-controle-ausente-pen1--220939b4aaa2.md)

## pen2

Estado registrado no Todos: **na**.

Motivo registrado: a unidade de teste não tem pontos de controle cadastrados: medido em 2026-10-21, a barra do processo não publica andamento_situacao_gerenciar (pen2), e ler e pôr o ponto são recusados como não suportados (processo-ponto-de-controle-ausente-pen2); o ciclo está demonstrado na UFRJ

- `processo-ponto-de-controle-ausente-pen2#4` → [processo-ponto-de-controle-ausente-pen2--9b33ef7994ac.md](../../cassettes/pen2/processo-ponto-de-controle-ausente-pen2--9b33ef7994ac.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `processo-ponto-de-controle-ufrj#6,9` → [processo-ponto-de-controle-ufrj--5fb44c4e6a8b.md](../../cassettes/ufrj/processo-ponto-de-controle-ufrj--5fb44c4e6a8b.md)

## pen3

Estado registrado no Todos: **na**.

Motivo registrado: a unidade de teste não tem pontos de controle cadastrados: medido em 2026-10-21, a barra do processo não publica andamento_situacao_gerenciar (pen3), e ler e pôr o ponto são recusados como não suportados (processo-ponto-de-controle-ausente-pen3); o ciclo está demonstrado na UFRJ

- `processo-ponto-de-controle-ausente-pen3#4` → [processo-ponto-de-controle-ausente-pen3--3198dc4f8c79.md](../../cassettes/pen3/processo-ponto-de-controle-ausente-pen3--3198dc4f8c79.md)

## pen4

Estado registrado no Todos: **na**.

Motivo registrado: a unidade de teste não tem pontos de controle cadastrados: medido em 2026-10-21, a barra do processo não publica andamento_situacao_gerenciar (pen4), e ler e pôr o ponto são recusados como não suportados (processo-ponto-de-controle-ausente-pen4); o ciclo está demonstrado na UFRJ

- `processo-ponto-de-controle-ausente-pen4#4` → [processo-ponto-de-controle-ausente-pen4--05fc88978590.md](../../cassettes/pen4/processo-ponto-de-controle-ausente-pen4--05fc88978590.md)

## go

Estado registrado no Todos: **na**.

Motivo registrado: a unidade de teste não tem pontos de controle cadastrados: medido em 2026-10-21, a barra do processo não publica andamento_situacao_gerenciar (go), e ler e pôr o ponto são recusados como não suportados (processo-ponto-de-controle-ausente-go); o ciclo está demonstrado na UFRJ

- `processo-ponto-de-controle-ausente-go#4` → [processo-ponto-de-controle-ausente-go--7bf174f41f2e.md](../../cassettes/go/processo-ponto-de-controle-ausente-go--7bf174f41f2e.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
