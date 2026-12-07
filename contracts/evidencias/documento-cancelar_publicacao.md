---
type: OperationEvidence
title: documento.cancelar_publicacao
operation: documento.cancelar_publicacao
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 2
unresolved_steps: 0
---

# documento.cancelar_publicacao

Os estados por instalação registram a matriz de demonstrações do Todos.
A bancada cancela o agendamento indicado e preserva o documento e um
agendamento vizinho. O replay da UnB confere o efeito na árvore.
[Referência da operação](../../tests/aies_documento_cli/testes_publicacao.rs) · [Evidência do IES](https://github.com/franklinbaldo/ies/actions/runs/47896612909)

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `documento-publicacao-unb#9` → [documento-publicacao-unb--5ea56c71de51.md](../../cassettes/unb/documento-publicacao-unb--5ea56c71de51.md)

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

- `documento-publicacao-ufrj#9` → [documento-publicacao-ufrj--587bb805b65e.md](../../cassettes/ufrj/documento-publicacao-ufrj--587bb805b65e.md)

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
