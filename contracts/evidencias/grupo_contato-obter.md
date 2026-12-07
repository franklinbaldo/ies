---
type: OperationEvidence
title: grupo_contato.obter
operation: grupo_contato.obter
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: false
ies_implemented: true
upstream_steps: 8
unresolved_steps: 0
---

# grupo_contato.obter

A CLI do IES consulta o grupo identificado pelo ID ou nome inteiro.
O replay usa duas consultas do PEN1, com quatro contatos em cada resposta.

[Contrato da CLI](../cli/grupo-contato-obter.md)

Os estados abaixo vêm da matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-unb#3` → [grupo-contato-ciclo-unb--8b63c99ba09a.md](../../cassettes/unb/grupo-contato-ciclo-unb--8b63c99ba09a.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-pen1#3` → [grupo-contato-ciclo-pen1--bedf3697cd6e.md](../../cassettes/pen1/grupo-contato-ciclo-pen1--bedf3697cd6e.md)
- `grupo-contato-obter-pen1#2,3` → [grupo-contato-obter-pen1--4ed412e59d10.md](../../cassettes/pen1/grupo-contato-obter-pen1--4ed412e59d10.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-pen2#3` → [grupo-contato-ciclo-pen2--41a81f6551bb.md](../../cassettes/pen2/grupo-contato-ciclo-pen2--41a81f6551bb.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-ufrj#3` → [grupo-contato-ciclo-ufrj--26ab74662672.md](../../cassettes/ufrj/grupo-contato-ciclo-ufrj--26ab74662672.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-pen3#3` → [grupo-contato-ciclo-pen3--ef478028ecd9.md](../../cassettes/pen3/grupo-contato-ciclo-pen3--ef478028ecd9.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-pen4#3` → [grupo-contato-ciclo-pen4--c678fbf5b6dc.md](../../cassettes/pen4/grupo-contato-ciclo-pen4--c678fbf5b6dc.md)

## go

Estado registrado no Todos: **na**.

Motivo registrado: o menu do GO não publica Grupos de Contatos (grupo_contato_listar): nenhuma tela gravada do GO a tem, e as outras seis instalações têm (grupo-contato-ciclo, 2026-10-20)

Nenhum passo de prova publicado nesta célula.


## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
