---
type: OperationEvidence
title: bloco.retirar
operation: bloco.retirar
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 18
unresolved_steps: 0
---

# bloco.retirar

O IES oferece prévia e confirmação na bancada para a retirada de um documento
de um bloco de assinatura **Gerado** na unidade geradora. [Contrato da CLI](../cli/bloco-retirar.md).

Os estados por instalação vêm da matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-unb#13` → [bloco-ciclo-unb--5b7bceedf419.md](../../cassettes/unb/bloco-ciclo-unb--5b7bceedf419.md)
- `bloco-devolver-unb#10` → [bloco-devolver-unb--f91bc4cdddf0.md](../../cassettes/unb/bloco-devolver-unb--f91bc4cdddf0.md)
- `bloco-disponibilizar-unb#13` → [bloco-disponibilizar-unb--e5e244620c3c.md](../../cassettes/unb/bloco-disponibilizar-unb--e5e244620c3c.md)
- `bloco-incluir-anotar-retirar-unb#11` → [bloco-incluir-anotar-retirar-unb--c3232a87e814.md](../../cassettes/unb/bloco-incluir-anotar-retirar-unb--c3232a87e814.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-pen1#13` → [bloco-ciclo-pen1--64e3be726ee5.md](../../cassettes/pen1/bloco-ciclo-pen1--64e3be726ee5.md)
- `bloco-disponibilizar-pen1#13` → [bloco-disponibilizar-pen1--11ecf08ab7ae.md](../../cassettes/pen1/bloco-disponibilizar-pen1--11ecf08ab7ae.md)
- `bloco-interno-processos-pen1#7` → [bloco-interno-processos-pen1--69795bb274d6.md](../../cassettes/pen1/bloco-interno-processos-pen1--69795bb274d6.md)
- `bloco-reuniao-ciclo-pen1#12` → [bloco-reuniao-ciclo-pen1--6f7d8329b52c.md](../../cassettes/pen1/bloco-reuniao-ciclo-pen1--6f7d8329b52c.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-pen2#13` → [bloco-ciclo-pen2--1b3b82ded33b.md](../../cassettes/pen2/bloco-ciclo-pen2--1b3b82ded33b.md)
- `bloco-disponibilizar-pen2#13` → [bloco-disponibilizar-pen2--8ee62988ae5c.md](../../cassettes/pen2/bloco-disponibilizar-pen2--8ee62988ae5c.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-ufrj#13` → [bloco-ciclo-ufrj--9119d6015d02.md](../../cassettes/ufrj/bloco-ciclo-ufrj--9119d6015d02.md)
- `bloco-devolver-ufrj#10` → [bloco-devolver-ufrj--5ec0a808f72d.md](../../cassettes/ufrj/bloco-devolver-ufrj--5ec0a808f72d.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-pen3#13` → [bloco-ciclo-pen3--de556c70c2ad.md](../../cassettes/pen3/bloco-ciclo-pen3--de556c70c2ad.md)
- `bloco-disponibilizar-pen3#13` → [bloco-disponibilizar-pen3--aec2a85f490e.md](../../cassettes/pen3/bloco-disponibilizar-pen3--aec2a85f490e.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-pen4#13` → [bloco-ciclo-pen4--76a9c903dca6.md](../../cassettes/pen4/bloco-ciclo-pen4--76a9c903dca6.md)
- `bloco-disponibilizar-pen4#13` → [bloco-disponibilizar-pen4--47ae19db9102.md](../../cassettes/pen4/bloco-disponibilizar-pen4--47ae19db9102.md)

## go

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-go#13` → [bloco-ciclo-go--9c382ec43dd0.md](../../cassettes/go/bloco-ciclo-go--9c382ec43dd0.md)
- `bloco-devolver-go#10` → [bloco-devolver-go--87741a72a8c9.md](../../cassettes/go/bloco-devolver-go--87741a72a8c9.md), [bloco-devolver-go--d0951370f2d8.md](../../cassettes/go/bloco-devolver-go--d0951370f2d8.md) (revisões não desambiguadas)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).

## Replay da retirada na UnB

O GET 138 publicou `frmRelBlocoProtocoloLista` e a oferta singular na linha do
documento. A âncora, o controle de seleção e `acaoExcluir` usam o mesmo par de
identificadores, com o ID interno do documento seguido do número do bloco.
A função preenche `hdnInfraItemId` e publica a ação de retirada do formulário.

O POST 139 retornou 302 para a lista de documentos do mesmo bloco. Os GETs 140
e 146, pelo retorno e pela lista de blocos respectivamente, publicaram o rótulo
**Nenhum registro encontrado.** na área da tabela, com `hdnInfraNroItens=0`.
Os números são passos HTTP contados a partir de 1. [Cassette da UnB](../../cassettes/unb/bloco-incluir-anotar-retirar-unb--c3232a87e814.md).
