---
type: OperationEvidence
title: documento.listar_publicacoes
operation: documento.listar_publicacoes
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: false
ies_implemented: true
upstream_steps: 3
unresolved_steps: 0
---

# documento.listar_publicacoes

Os estados por instalação registram a matriz de demonstrações do Todos.
A CLI lê as publicações ofertadas na barra do documento. O replay confere a
leitura da lista.
[Referência da operação](../cli/documento-listar-publicacoes.md) · [Evidência do IES](https://github.com/franklinbaldo/ies/actions/runs/47825240697)

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `documento-publicacao-unb#7` → [documento-publicacao-unb--5ea56c71de51.md](../../cassettes/unb/documento-publicacao-unb--5ea56c71de51.md)

## pen1

Estado registrado no Todos: **na**.

Motivo registrado: sem veículo de publicação cadastrado: a barra do Despacho assinado não oferece agendar (documento-publicacao no PEN1, 2026-10-20, documento 0012255), então não há publicação a cancelar nem a listar

Nenhum passo de prova publicado nesta célula.


## pen2

Estado registrado no Todos: **na**.

Motivo registrado: sem veículo de publicação cadastrado: a barra do Despacho assinado não oferece agendar (documento-publicacao no PEN2, 2026-10-20, documento 0002102), então não há publicação a cancelar nem a listar

Nenhum passo de prova publicado nesta célula.


## ufrj

Estado registrado no Todos: **demonstrada**.

- `documento-listar-publicacoes-ufrj#1` → [documento-listar-publicacoes-ufrj--766527cd2023.md](../../cassettes/ufrj/documento-listar-publicacoes-ufrj--766527cd2023.md)
- `documento-publicacao-ufrj#7` → [documento-publicacao-ufrj--587bb805b65e.md](../../cassettes/ufrj/documento-publicacao-ufrj--587bb805b65e.md)

## pen3

Estado registrado no Todos: **na**.

Motivo registrado: sem veículo de publicação cadastrado: a barra do Despacho assinado não oferece agendar (documento-publicacao no PEN3, 2026-10-20, documento 0001045), então não há publicação a cancelar nem a listar

Nenhum passo de prova publicado nesta célula.


## pen4

Estado registrado no Todos: **na**.

Motivo registrado: sem veículo de publicação cadastrado: a barra do Despacho assinado não oferece agendar (documento-publicacao no PEN4, 2026-10-20, documento 0000875), então não há publicação a cancelar nem a listar

Nenhum passo de prova publicado nesta célula.


## go

Estado registrado no Todos: **na**.

Motivo registrado: sem veículo de publicação cadastrado: a barra do Despacho assinado não oferece agendar (documento-publicacao, 2026-10-20), então não há publicação a cancelar nem a listar

Nenhum passo de prova publicado nesta célula.


## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
