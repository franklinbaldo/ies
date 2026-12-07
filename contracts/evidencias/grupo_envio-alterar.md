---
type: OperationEvidence
title: grupo_envio.alterar
operation: grupo_envio.alterar
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 14
unresolved_steps: 0
---

# grupo_envio.alterar

`ies grupo-envio alterar` usa a prévia para conferir a alteração antes
do POST. Na bancada, a CLI altera o nome, preserva os membros e relê
o grupo. A repetição da mesma confirmação sai sem outro POST.
[PR #955](https://github.com/franklinbaldo/ies/pull/955) ·
[Teste da alteração](../../tests/aies_grupo_envio_criar_cli.rs#L382).

Os estados abaixo pertencem ao Todos, não são vereditos do IES.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `grupo-envio-ciclo-unb#6,7` → [grupo-envio-ciclo-unb--b7c9521aa7ce.md](../../cassettes/unb/grupo-envio-ciclo-unb--b7c9521aa7ce.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `grupo-envio-ciclo-pen1#6,7` → [grupo-envio-ciclo-pen1--cf5fac874b66.md](../../cassettes/pen1/grupo-envio-ciclo-pen1--cf5fac874b66.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `grupo-envio-ciclo-pen2#6,7` → [grupo-envio-ciclo-pen2--33b4ab59a52c.md](../../cassettes/pen2/grupo-envio-ciclo-pen2--33b4ab59a52c.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `grupo-envio-ciclo-ufrj#6,7` → [grupo-envio-ciclo-ufrj--149cdab68c3c.md](../../cassettes/ufrj/grupo-envio-ciclo-ufrj--149cdab68c3c.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `grupo-envio-ciclo-pen3#6,7` → [grupo-envio-ciclo-pen3--8a976c4953ef.md](../../cassettes/pen3/grupo-envio-ciclo-pen3--8a976c4953ef.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `grupo-envio-ciclo-pen4#6,7` → [grupo-envio-ciclo-pen4--8d9e27e0f885.md](../../cassettes/pen4/grupo-envio-ciclo-pen4--8d9e27e0f885.md)

## go

Estado registrado no Todos: **demonstrada**.

- `grupo-envio-ciclo-go#6,7` → [grupo-envio-ciclo-go--1cd5bea7daf5.md](../../cassettes/go/grupo-envio-ciclo-go--1cd5bea7daf5.md), [grupo-envio-ciclo-go--9b9278313033.md](../../cassettes/go/grupo-envio-ciclo-go--9b9278313033.md) (revisões não desambiguadas)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
