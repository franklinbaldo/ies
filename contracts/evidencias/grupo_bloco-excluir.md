---
type: OperationEvidence
title: grupo_bloco.excluir
operation: grupo_bloco.excluir
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 7
unresolved_steps: 0
---

# grupo_bloco.excluir

O IES deriva a exclusão individual a partir da oferta na linha do grupo e
confirma a exclusão na bancada sintética. Consulte o [contrato da CLI](../cli/grupo-bloco-excluir.md).

Os estados por instalação vêm da matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `grupo-bloco-ciclo-unb#8` → [grupo-bloco-ciclo-unb--4c19b17debc2.md](../../cassettes/unb/grupo-bloco-ciclo-unb--4c19b17debc2.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `grupo-bloco-ciclo-pen1#8` → [grupo-bloco-ciclo-pen1--66d38030544e.md](../../cassettes/pen1/grupo-bloco-ciclo-pen1--66d38030544e.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `grupo-bloco-ciclo-pen2#8` → [grupo-bloco-ciclo-pen2--c12e5902b3ec.md](../../cassettes/pen2/grupo-bloco-ciclo-pen2--c12e5902b3ec.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `grupo-bloco-ciclo-ufrj#8` → [grupo-bloco-ciclo-ufrj--80ae9491ceb4.md](../../cassettes/ufrj/grupo-bloco-ciclo-ufrj--80ae9491ceb4.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `grupo-bloco-ciclo-pen3#8` → [grupo-bloco-ciclo-pen3--5ff4ee6a1060.md](../../cassettes/pen3/grupo-bloco-ciclo-pen3--5ff4ee6a1060.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `grupo-bloco-ciclo-pen4#8` → [grupo-bloco-ciclo-pen4--9cea998e9408.md](../../cassettes/pen4/grupo-bloco-ciclo-pen4--9cea998e9408.md)

## go

Estado registrado no Todos: **demonstrada**.

- `grupo-bloco-ciclo-go#8` → [grupo-bloco-ciclo-go--d36dfa53eaf9.md](../../cassettes/go/grupo-bloco-ciclo-go--d36dfa53eaf9.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).

## Replay da UnB, de Goiás e da UFRJ

A linha oferece `acaoExcluir(id,desc)` e aponta para a âncora do mesmo ID.
O script preenche `hdnInfraItemId`, define o destino `grupo_bloco_excluir` e
submete `frmGrupoBlocoLista`. O replay deriva o corpo da lista com a seleção
individual, o hash publicado e a lista de IDs da página. O corpo original
da requisição não consta no acervo.

O 302 redireciona para `grupo_bloco_listar` com origem `grupo_bloco_excluir`.
O grupo permanece ausente na releitura independente pelo menu de blocos de
assinatura, e os demais IDs e nomes são preservados.

Os números indicam interações HTTP contadas a partir de 1.

| Instalação | Lista inicial | POST | Lista do 302 | Lista relida | Grupos |
| --- | --- | --- | --- | --- | --- |
| UnB | 25 | 26 | 27 | 29 | 25 → 24 |
| Goiás | 27 | 28 | 29 | 31 | 11 → 10 |
| UFRJ | 25 | 26 | 27 | 29 | 1 → 0 |

A lista vazia da UFRJ publica o contador zero e a área de tabela vazia,
confirmando a exclusão do último grupo.
