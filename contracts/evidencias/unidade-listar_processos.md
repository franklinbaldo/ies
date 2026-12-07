---
type: OperationEvidence
title: unidade.listar_processos
operation: unidade.listar_processos
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: false
ies_implemented: true
upstream_steps: 8
unresolved_steps: 0
---

# unidade.listar_processos

`ies unidade listar-processos` consulta a visão detalhada e permite solicitar uma
página. O ensaio registra a troca de visão e a paginação nas instalações em que o
Controle ofereceu esses caminhos.
[Ensaio de listagem e paginação](../../docs/validacao-live/2026-11-04-unidade-paginacao.md) · [Contrato da visão detalhada](../cli/unidade-listar-processos-visao-detalhada.md)

Os estados por instalação registram a matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `unidade-processos-paginado-unb#1` → [unidade-processos-paginado-unb--e02dbcfde8c4.md](../../cassettes/unb/unidade-processos-paginado-unb--e02dbcfde8c4.md)
- `unidade-processos-paginado-unb-painel#1` → [unidade-processos-paginado-unb-painel--6e3522d710bb.md](../../cassettes/unb/unidade-processos-paginado-unb-painel--6e3522d710bb.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `unidade-processos-paginado-pen1#1` → [unidade-processos-paginado-pen1--11033ecce8d5.md](../../cassettes/pen1/unidade-processos-paginado-pen1--11033ecce8d5.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `unidade-processos-paginado-pen2#1` → [unidade-processos-paginado-pen2--2e5309581805.md](../../cassettes/pen2/unidade-processos-paginado-pen2--2e5309581805.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `unidade-processos-paginado-ufrj#1` → [unidade-processos-paginado-ufrj--1931211421b4.md](../../cassettes/ufrj/unidade-processos-paginado-ufrj--1931211421b4.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `unidade-processos-paginado-pen3#1` → [unidade-processos-paginado-pen3--85d8066a3934.md](../../cassettes/pen3/unidade-processos-paginado-pen3--85d8066a3934.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `unidade-processos-paginado-pen4#1` → [unidade-processos-paginado-pen4--cbedd235c299.md](../../cassettes/pen4/unidade-processos-paginado-pen4--cbedd235c299.md)

## go

Estado registrado no Todos: **demonstrada**.

- `unidade-processos-paginado-go#1` → [unidade-processos-paginado-go--ca25324d2aac.md](../../cassettes/go/unidade-processos-paginado-go--ca25324d2aac.md)

## Replay do IES

O [replay de conformidade do acervo](../../docs/validacao-replay/2026-11-04-unidade-listar-processos-acervo.md)
(04/11/2026) passou as 757 respostas de `procedimento_controlar` das 495
cassettes pelos leitores de produção do IES, offline. É veredito do IES,
não do Todos; não substitui o ensaio live.

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
