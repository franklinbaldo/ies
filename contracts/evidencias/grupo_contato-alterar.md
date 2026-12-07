---
type: OperationEvidence
title: grupo_contato.alterar
operation: grupo_contato.alterar
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 6
unresolved_steps: 0
---

# grupo_contato.alterar

As demonstrações do Todos orientam a prévia e a confirmação do IES na bancada.
Os estados por instalação registram as demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-unb#6` → [grupo-contato-ciclo-unb--8b63c99ba09a.md](../../cassettes/unb/grupo-contato-ciclo-unb--8b63c99ba09a.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-pen1#6` → [grupo-contato-ciclo-pen1--bedf3697cd6e.md](../../cassettes/pen1/grupo-contato-ciclo-pen1--bedf3697cd6e.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-pen2#6` → [grupo-contato-ciclo-pen2--41a81f6551bb.md](../../cassettes/pen2/grupo-contato-ciclo-pen2--41a81f6551bb.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-ufrj#6` → [grupo-contato-ciclo-ufrj--26ab74662672.md](../../cassettes/ufrj/grupo-contato-ciclo-ufrj--26ab74662672.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-pen3#6` → [grupo-contato-ciclo-pen3--ef478028ecd9.md](../../cassettes/pen3/grupo-contato-ciclo-pen3--ef478028ecd9.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-pen4#6` → [grupo-contato-ciclo-pen4--c678fbf5b6dc.md](../../cassettes/pen4/grupo-contato-ciclo-pen4--c678fbf5b6dc.md)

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

Na interação 17, o catálogo oferece a edição na linha do grupo. O GET de
edição (18) publica o mesmo ID em `hdnIdGrupoContato`, a descrição anterior
e um membro selecionado. O autocomplete (19) oferece o novo membro em XML.
O replay usa `sbmAlterarGrupoContato=Salvar` e deriva o corpo candidato
ISO-8859-1 com o nome já publicado. O corpo da requisição original está
ausente do acervo.

O POST (20) retorna 302 para a lista. O ID consta na âncora `#ID-`
e o catálogo relido pelo menu (21) mantém todos os IDs e nomes.
A consulta do mesmo grupo (22) publica a nova descrição e substitui
o membro anterior pelo contato retornado no XML.

O teste da CLI e do anti-IES verifica o grupo `007` em SQLite, mantém o grupo
`7` e a outra unidade, e exige a releitura do mesmo ID. A prévia consulta os
dados atuais e o contato proposto. A confirmação executa uma alteração
sintética. O teste em treinamento fica registrado como `NOT_RUN`.

O replay dos seis ciclos passou no commit `f23cf579`.
[Replay de alteração](https://github.com/franklinbaldo/ies/actions/runs/47907762039).

O CI dirigido passou com o teste de rollback em SQLite e os seis testes
da CLI com o anti-IES. A execução usa o código de `7c521ba6`.
[Validação da bancada](https://github.com/franklinbaldo/ies/actions/runs/47908453944).
