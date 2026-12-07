---
type: OperationEvidence
title: processo.pontos_de_controle
operation: processo.pontos_de_controle
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: false
ies_implemented: true
upstream_steps: 9
unresolved_steps: 0
---

# processo.pontos_de_controle

O IES consulta a opção selecionada, o catálogo e o histórico publicados no
processo. [Contrato da CLI](../cli/processo-pontos-de-controle.md).

Os estados por instalação vêm da matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **na**.

Motivo registrado: a unidade de teste não tem pontos de controle cadastrados: medido em 2026-10-21, a barra do processo não publica andamento_situacao_gerenciar (unb), e ler e pôr o ponto são recusados como não suportados (processo-ponto-de-controle-ausente-unb); o ciclo está demonstrado na UFRJ

- `processo-ponto-de-controle-ausente-unb#3` → [processo-ponto-de-controle-ausente-unb--9edd2a5bbe3b.md](../../cassettes/unb/processo-ponto-de-controle-ausente-unb--9edd2a5bbe3b.md)

## pen1

Estado registrado no Todos: **na**.

Motivo registrado: a unidade de teste não tem pontos de controle cadastrados: medido em 2026-10-21, a barra do processo não publica andamento_situacao_gerenciar (pen1), e ler e pôr o ponto são recusados como não suportados (processo-ponto-de-controle-ausente-pen1); o ciclo está demonstrado na UFRJ

- `processo-ponto-de-controle-ausente-pen1#3` → [processo-ponto-de-controle-ausente-pen1--220939b4aaa2.md](../../cassettes/pen1/processo-ponto-de-controle-ausente-pen1--220939b4aaa2.md)

## pen2

Estado registrado no Todos: **na**.

Motivo registrado: a unidade de teste não tem pontos de controle cadastrados: medido em 2026-10-21, a barra do processo não publica andamento_situacao_gerenciar (pen2), e ler e pôr o ponto são recusados como não suportados (processo-ponto-de-controle-ausente-pen2); o ciclo está demonstrado na UFRJ

- `processo-ponto-de-controle-ausente-pen2#3` → [processo-ponto-de-controle-ausente-pen2--9b33ef7994ac.md](../../cassettes/pen2/processo-ponto-de-controle-ausente-pen2--9b33ef7994ac.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `processo-ponto-de-controle-ufrj#3,7,10` → [processo-ponto-de-controle-ufrj--5fb44c4e6a8b.md](../../cassettes/ufrj/processo-ponto-de-controle-ufrj--5fb44c4e6a8b.md)

## pen3

Estado registrado no Todos: **na**.

Motivo registrado: a unidade de teste não tem pontos de controle cadastrados: medido em 2026-10-21, a barra do processo não publica andamento_situacao_gerenciar (pen3), e ler e pôr o ponto são recusados como não suportados (processo-ponto-de-controle-ausente-pen3); o ciclo está demonstrado na UFRJ

- `processo-ponto-de-controle-ausente-pen3#3` → [processo-ponto-de-controle-ausente-pen3--3198dc4f8c79.md](../../cassettes/pen3/processo-ponto-de-controle-ausente-pen3--3198dc4f8c79.md)

## pen4

Estado registrado no Todos: **na**.

Motivo registrado: a unidade de teste não tem pontos de controle cadastrados: medido em 2026-10-21, a barra do processo não publica andamento_situacao_gerenciar (pen4), e ler e pôr o ponto são recusados como não suportados (processo-ponto-de-controle-ausente-pen4); o ciclo está demonstrado na UFRJ

- `processo-ponto-de-controle-ausente-pen4#3` → [processo-ponto-de-controle-ausente-pen4--05fc88978590.md](../../cassettes/pen4/processo-ponto-de-controle-ausente-pen4--05fc88978590.md)

## go

Estado registrado no Todos: **na**.

Motivo registrado: a unidade de teste não tem pontos de controle cadastrados: medido em 2026-10-21, a barra do processo não publica andamento_situacao_gerenciar (go), e ler e pôr o ponto são recusados como não suportados (processo-ponto-de-controle-ausente-go); o ciclo está demonstrado na UFRJ

- `processo-ponto-de-controle-ausente-go#3` → [processo-ponto-de-controle-ausente-go--7bf174f41f2e.md](../../cassettes/go/processo-ponto-de-controle-ausente-go--7bf174f41f2e.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).

## Replay de leitura

O replay `replay_pontos_de_controle` confere o destino oferecido pela barra em
`procedimento_visualizar` com a URL gravada em `andamento_situacao_gerenciar` e
valida a identidade `hdnIdProtocolo` no formulário. Os números abaixo são passos
HTTP contados a partir de 1. [Cassette da UFRJ](../../cassettes/ufrj/processo-ponto-de-controle-ufrj--5fb44c4e6a8b.md).

| Passos GET | Seleção | Histórico publicado |
| --- | --- | --- |
| 10 → 11, 12 → 13, 14 → 15 e 16 → 17 | Sem ponto | Tabela ausente |
| 21 → 22 e 23 → 24 | `1 - Iniciado` | Um registro |
| 27 e 28 | Sem ponto | Dois registros, com a remoção no primeiro |

Nas seis instalações com cassettes de ausência, o replay confere três GETs da
árvore por unidade gravada e reproduz `PontosDeControleNaoOferecidos`.
