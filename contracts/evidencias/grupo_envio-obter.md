---
type: OperationEvidence
title: grupo_envio.obter
operation: grupo_envio.obter
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: false
ies_implemented: true
upstream_steps: 7
unresolved_steps: 0
---

# grupo_envio.obter

`ies grupo-envio obter` confere o ID do grupo e preserva os IDs das
unidades. O teste de replay do PEN1 confere a consulta por ID. O ensaio
de 5 de dezembro de 2026 usou o comando para reler os grupos criados.
[Teste de replay do PEN1](../../src/grupo_envio_cli/tests.rs#L95) ·
[Ensaio em treinamento](../../docs/validacao-live/2026-12-05-promocao-escritas-6-instalacoes.md).

Os estados abaixo pertencem ao Todos, não são vereditos do IES.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `grupo-envio-ciclo-unb#3` → [grupo-envio-ciclo-unb--b7c9521aa7ce.md](../../cassettes/unb/grupo-envio-ciclo-unb--b7c9521aa7ce.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `grupo-envio-ciclo-pen1#3` → [grupo-envio-ciclo-pen1--cf5fac874b66.md](../../cassettes/pen1/grupo-envio-ciclo-pen1--cf5fac874b66.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `grupo-envio-ciclo-pen2#3` → [grupo-envio-ciclo-pen2--33b4ab59a52c.md](../../cassettes/pen2/grupo-envio-ciclo-pen2--33b4ab59a52c.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `grupo-envio-ciclo-ufrj#3` → [grupo-envio-ciclo-ufrj--149cdab68c3c.md](../../cassettes/ufrj/grupo-envio-ciclo-ufrj--149cdab68c3c.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `grupo-envio-ciclo-pen3#3` → [grupo-envio-ciclo-pen3--8a976c4953ef.md](../../cassettes/pen3/grupo-envio-ciclo-pen3--8a976c4953ef.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `grupo-envio-ciclo-pen4#3` → [grupo-envio-ciclo-pen4--8d9e27e0f885.md](../../cassettes/pen4/grupo-envio-ciclo-pen4--8d9e27e0f885.md)

## go

Estado registrado no Todos: **demonstrada**.

- `grupo-envio-ciclo-go#3` → [grupo-envio-ciclo-go--1cd5bea7daf5.md](../../cassettes/go/grupo-envio-ciclo-go--1cd5bea7daf5.md), [grupo-envio-ciclo-go--9b9278313033.md](../../cassettes/go/grupo-envio-ciclo-go--9b9278313033.md) (revisões não desambiguadas)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
