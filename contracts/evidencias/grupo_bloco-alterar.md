---
type: OperationEvidence
title: grupo_bloco.alterar
operation: grupo_bloco.alterar
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 7
unresolved_steps: 0
---

# grupo_bloco.alterar

O IES deriva a edição publicada na linha do grupo e confirma o novo nome na
bancada sintética. Consulte o [contrato da CLI](../cli/grupo-bloco-alterar.md).

Os estados por instalação vêm da matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `grupo-bloco-ciclo-unb#6` → [grupo-bloco-ciclo-unb--4c19b17debc2.md](../../cassettes/unb/grupo-bloco-ciclo-unb--4c19b17debc2.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `grupo-bloco-ciclo-pen1#6` → [grupo-bloco-ciclo-pen1--66d38030544e.md](../../cassettes/pen1/grupo-bloco-ciclo-pen1--66d38030544e.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `grupo-bloco-ciclo-pen2#6` → [grupo-bloco-ciclo-pen2--c12e5902b3ec.md](../../cassettes/pen2/grupo-bloco-ciclo-pen2--c12e5902b3ec.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `grupo-bloco-ciclo-ufrj#6` → [grupo-bloco-ciclo-ufrj--80ae9491ceb4.md](../../cassettes/ufrj/grupo-bloco-ciclo-ufrj--80ae9491ceb4.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `grupo-bloco-ciclo-pen3#6` → [grupo-bloco-ciclo-pen3--5ff4ee6a1060.md](../../cassettes/pen3/grupo-bloco-ciclo-pen3--5ff4ee6a1060.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `grupo-bloco-ciclo-pen4#6` → [grupo-bloco-ciclo-pen4--9cea998e9408.md](../../cassettes/pen4/grupo-bloco-ciclo-pen4--9cea998e9408.md)

## go

Estado registrado no Todos: **demonstrada**.

- `grupo-bloco-ciclo-go#6` → [grupo-bloco-ciclo-go--d36dfa53eaf9.md](../../cassettes/go/grupo-bloco-ciclo-go--d36dfa53eaf9.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).

## Replay da UnB, de Goiás e da UFRJ

A linha oferece `grupo_bloco_alterar` com o ID publicado. O formulário
`frmGrupoBlocoCadastro` confirma esse ID em `hdnIdGrupoBloco` e publica o nome
anterior em `txtNome`. O replay usa `sbmAlterarGrupoBloco=Salvar` para derivar
o corpo ISO-8859-1 com um nome sintético. O acervo preserva a URL e a resposta
do POST. O corpo original da requisição está ausente.

O 302 retorna para `grupo_bloco_listar` com origem `grupo_bloco_alterar`.
A consulta da URL de retorno omite o ID. A âncora `#ID-` traz o ID editado.
A releitura pelo menu de blocos de assinatura preserva o mesmo ID com o
nome alterado e os demais grupos.

Os números indicam as interações HTTP contadas a partir de 1.

| Instalação | Lista inicial | Formulário → POST | Lista relida |
| --- | --- | --- | --- |
| UnB | 17 | 18 → 19 | 21 |
| Goiás | 19 | 20 → 21 | 23 |
| UFRJ | 17 | 18 → 19 | 21 |
