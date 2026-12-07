---
type: OperationEvidence
title: documento.criar_relacionada
operation: documento.criar_relacionada
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 2
unresolved_steps: 0
---

# documento.criar_relacionada

Os estados por instalação registram a matriz de demonstrações do Todos.
O IES cria um documento relacionado pela oferta do documento publicado e
confere a nova linha da árvore. O replay da UnB e os testes da CLI e de
persistência SQLite passaram. O corpo original do POST e o ensaio da CLI
em treinamento seguem `NOT_RUN`.
[Contrato da CLI](../cli/documento-criar-relacionada.md) ·
[Replay da UnB](https://github.com/franklinbaldo/ies/actions/runs/47911481671) ·
[Testes da CLI e SQLite](https://github.com/franklinbaldo/ies/actions/runs/47911575320)

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `documento-publicacao-relacionada-unb#7` → [documento-publicacao-relacionada-unb--d5d4ce4596d1.md](../../cassettes/unb/documento-publicacao-relacionada-unb--d5d4ce4596d1.md)

## pen1

Estado registrado no Todos: **na**.

Motivo registrado: sem veículo de publicação cadastrado: não há documento publicado de onde gerar a relacionada (documento-publicacao-relacionada no PEN1, 2026-10-20)

Nenhum passo de prova publicado nesta célula.


## pen2

Estado registrado no Todos: **na**.

Motivo registrado: sem veículo de publicação cadastrado: não há documento publicado de onde gerar a relacionada (documento-publicacao-relacionada no PEN2, 2026-10-20)

Nenhum passo de prova publicado nesta célula.


## ufrj

Estado registrado no Todos: **demonstrada**.

- `documento-publicacao-relacionada-ufrj#7` → [documento-publicacao-relacionada-ufrj--3679271ff804.md](../../cassettes/ufrj/documento-publicacao-relacionada-ufrj--3679271ff804.md)

## pen3

Estado registrado no Todos: **na**.

Motivo registrado: sem veículo de publicação cadastrado: não há documento publicado de onde gerar a relacionada

Nenhum passo de prova publicado nesta célula.


## pen4

Estado registrado no Todos: **na**.

Motivo registrado: sem veículo de publicação cadastrado: não há documento publicado de onde gerar a relacionada (documento-publicacao-relacionada no PEN4, 2026-10-20)

Nenhum passo de prova publicado nesta célula.


## go

Estado registrado no Todos: **na**.

Motivo registrado: sem veículo de publicação cadastrado: não há documento publicado de onde gerar a relacionada

Nenhum passo de prova publicado nesta célula.


## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
