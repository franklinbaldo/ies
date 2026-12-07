---
type: OperationEvidence
title: grupo_contato.excluir
operation: grupo_contato.excluir
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 6
unresolved_steps: 0
---

# grupo_contato.excluir

O IES deriva a exclusão individual pelo ID e confirma a ausência no catálogo
da unidade na bancada sintética. Consulte o [contrato da CLI](../cli/grupo-contato-excluir.md).

Os estados por instalação vêm da matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-unb#9` → [grupo-contato-ciclo-unb--8b63c99ba09a.md](../../cassettes/unb/grupo-contato-ciclo-unb--8b63c99ba09a.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-pen1#9` → [grupo-contato-ciclo-pen1--bedf3697cd6e.md](../../cassettes/pen1/grupo-contato-ciclo-pen1--bedf3697cd6e.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-pen2#9` → [grupo-contato-ciclo-pen2--41a81f6551bb.md](../../cassettes/pen2/grupo-contato-ciclo-pen2--41a81f6551bb.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-ufrj#9` → [grupo-contato-ciclo-ufrj--26ab74662672.md](../../cassettes/ufrj/grupo-contato-ciclo-ufrj--26ab74662672.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-pen3#9` → [grupo-contato-ciclo-pen3--ef478028ecd9.md](../../cassettes/pen3/grupo-contato-ciclo-pen3--ef478028ecd9.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-pen4#9` → [grupo-contato-ciclo-pen4--c678fbf5b6dc.md](../../cassettes/pen4/grupo-contato-ciclo-pen4--c678fbf5b6dc.md)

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

## Replay dos seis ciclos

A lista oferece `acaoExcluir(id,desc)` na linha, com âncora do mesmo ID.
O script preenche `hdnInfraItemId` e submete `frmGrupoContatoLista` para
`grupo_contato_excluir`. O replay confere a URL exata e deriva os sete campos
ISO-8859-1. O corpo da requisição original está ausente do acervo.

Nos seis ciclos, a lista original está na interação 26. O POST registra o
302 na interação 27. As interações 28 e 29 mostram, respectivamente, o
retorno e a releitura pelo menu da unidade. Ambas preservam os demais grupos.

| Instalações | Grupos |
| --- | --- |
| UnB | 7 → 6 |
| PEN1 | 2 → 1 |
| UFRJ, PEN2, PEN3 e PEN4 | 1 → 0 |

A lista sem grupos tem a área de tabela vazia, os dois campos ocultos da
página e os comandos **Novo** e **Fechar** no contexto da unidade.
A exclusão do último grupo confere esse formato após o 302 e a releitura.
