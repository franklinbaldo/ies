---
type: OperationEvidence
title: grupo_contato.criar
operation: grupo_contato.criar
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 6
unresolved_steps: 0
---

# grupo_contato.criar

O IES resolve um contato existente pelo autocomplete e deriva o cadastro do
grupo. Consulte o [contrato da CLI](../cli/grupo-contato-criar.md).

Os estados por instalação vêm da matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-unb#2` → [grupo-contato-ciclo-unb--8b63c99ba09a.md](../../cassettes/unb/grupo-contato-ciclo-unb--8b63c99ba09a.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-pen1#2` → [grupo-contato-ciclo-pen1--bedf3697cd6e.md](../../cassettes/pen1/grupo-contato-ciclo-pen1--bedf3697cd6e.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-pen2#2` → [grupo-contato-ciclo-pen2--41a81f6551bb.md](../../cassettes/pen2/grupo-contato-ciclo-pen2--41a81f6551bb.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-ufrj#2` → [grupo-contato-ciclo-ufrj--26ab74662672.md](../../cassettes/ufrj/grupo-contato-ciclo-ufrj--26ab74662672.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-pen3#2` → [grupo-contato-ciclo-pen3--ef478028ecd9.md](../../cassettes/pen3/grupo-contato-ciclo-pen3--ef478028ecd9.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-pen4#2` → [grupo-contato-ciclo-pen4--c678fbf5b6dc.md](../../cassettes/pen4/grupo-contato-ciclo-pen4--c678fbf5b6dc.md)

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

O botão **Novo** oferece o GET de cadastro na interação 6.
`frmGrupoContatoCadastro` publica o nome com limite 50, a descrição com
limite 250 e a vinculação entre `selContatos` e `hdnContatos`.
Na interação 7, o autocomplete RI1225 responde com XML ISO-8859-1.
Selecionamos pelo nome e preservamos o ID lexical publicado.

O POST da interação 8 retorna 302 com o mesmo ID na consulta e na âncora.
A leitura pelo menu (9) publica o novo grupo, e a consulta GET (10) relê
o membro cujo ID consta no XML. Na UFRJ, o rótulo AJAX inclui a sigla
`(UFRJ)` ao final e a consulta do mesmo ID apresenta só o nome.

Os corpos das requisições AJAX e de cadastro estão ausentes do acervo.
O replay confere as URLs publicadas e deriva os corpos candidatos com
valores sintéticos. A confirmação executável usa o anti-IES.
