---
type: OperationEvidence
title: processo.comentar
operation: processo.comentar
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 7
unresolved_steps: 0
---

# processo.comentar

`ies processo comentar` envia um POST confirmado por releitura da lista. O ensaio de
05/12 cobriu o primeiro comentário e a inclusão em lista existente em seis
instalações. UnB ficou `NOT_RUN` nessa rodada.
[Ensaio de criação de comentário](../../docs/validacao-live/2026-12-05-promocao-escritas-6-instalacoes.md#resultados-por-instalação-alcançável) · [Teste da CLI com releitura](../../tests/aies_comentarios_cli.rs#L541)

Os estados por instalação registram a matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `comentarios-ciclo-unb#5` → [comentarios-ciclo-unb--c7d0c8a53b5e.md](../../cassettes/unb/comentarios-ciclo-unb--c7d0c8a53b5e.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `comentarios-ciclo-pen1#5` → [comentarios-ciclo-pen1--64e37f041d62.md](../../cassettes/pen1/comentarios-ciclo-pen1--64e37f041d62.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `comentarios-ciclo-pen2#5` → [comentarios-ciclo-pen2--23ae97b720e8.md](../../cassettes/pen2/comentarios-ciclo-pen2--23ae97b720e8.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `comentarios-ciclo-ufrj#5` → [comentarios-ciclo-ufrj--6a443c99186b.md](../../cassettes/ufrj/comentarios-ciclo-ufrj--6a443c99186b.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `comentarios-ciclo-pen3#5` → [comentarios-ciclo-pen3--a3febc3da646.md](../../cassettes/pen3/comentarios-ciclo-pen3--a3febc3da646.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `comentarios-ciclo-pen4#5` → [comentarios-ciclo-pen4--a76f4c52f70e.md](../../cassettes/pen4/comentarios-ciclo-pen4--a76f4c52f70e.md)

## go

Estado registrado no Todos: **demonstrada**.

- `comentarios-ciclo-go#5` → [comentarios-ciclo-go--76c984b41a29.md](../../cassettes/go/comentarios-ciclo-go--76c984b41a29.md), [comentarios-ciclo-go--8bf61843326d.md](../../cassettes/go/comentarios-ciclo-go--8bf61843326d.md) (revisões não desambiguadas)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
