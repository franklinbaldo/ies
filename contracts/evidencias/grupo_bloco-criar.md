---
type: OperationEvidence
title: grupo_bloco.criar
operation: grupo_bloco.criar
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 7
unresolved_steps: 0
---

# grupo_bloco.criar

O IES deriva a prévia do cadastro publicado pelo SEI e confirma a criação na
bancada sintética. [Contrato da CLI](../cli/grupo-bloco-criar.md).

Os estados por instalação vêm da matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `grupo-bloco-ciclo-unb#3` → [grupo-bloco-ciclo-unb--4c19b17debc2.md](../../cassettes/unb/grupo-bloco-ciclo-unb--4c19b17debc2.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `grupo-bloco-ciclo-pen1#3` → [grupo-bloco-ciclo-pen1--66d38030544e.md](../../cassettes/pen1/grupo-bloco-ciclo-pen1--66d38030544e.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `grupo-bloco-ciclo-pen2#3` → [grupo-bloco-ciclo-pen2--c12e5902b3ec.md](../../cassettes/pen2/grupo-bloco-ciclo-pen2--c12e5902b3ec.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `grupo-bloco-ciclo-ufrj#3` → [grupo-bloco-ciclo-ufrj--80ae9491ceb4.md](../../cassettes/ufrj/grupo-bloco-ciclo-ufrj--80ae9491ceb4.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `grupo-bloco-ciclo-pen3#3` → [grupo-bloco-ciclo-pen3--5ff4ee6a1060.md](../../cassettes/pen3/grupo-bloco-ciclo-pen3--5ff4ee6a1060.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `grupo-bloco-ciclo-pen4#3` → [grupo-bloco-ciclo-pen4--9cea998e9408.md](../../cassettes/pen4/grupo-bloco-ciclo-pen4--9cea998e9408.md)

## go

Estado registrado no Todos: **demonstrada**.

- `grupo-bloco-ciclo-go#3` → [grupo-bloco-ciclo-go--d36dfa53eaf9.md](../../cassettes/go/grupo-bloco-ciclo-go--d36dfa53eaf9.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).

## Replay da UnB, de Goiás e da UFRJ

O botão **Novo** publica `grupo_bloco_cadastrar`. O formulário
`frmGrupoBlocoCadastro` contém `hdnInfraTipoPagina=1`, o botão
`sbmCadastrarGrupoBloco=Salvar`, `txtNome` com limite de 100 e
`hdnIdGrupoBloco` vazio. O replay deriva o corpo ISO-8859-1 com um nome
sintético e confere a URL com a do POST gravado.

O POST retorna 302 para `grupo_bloco_listar`, com `id_grupo_bloco` e uma
âncora `#ID-` seguida do mesmo identificador. A releitura independente pela
tela de blocos de assinatura publica o novo grupo e preserva os anteriores.
Os números indicam interações HTTP contadas a partir de 1.

| Instalação | Lista inicial | Formulário → POST | Lista relida | Grupos |
| --- | --- | --- | --- | --- |
| [UnB](../../cassettes/unb/grupo-bloco-ciclo-unb--4c19b17debc2.md) | 7 | 8 → 9 | 11 | 24 → 25 |
| [Goiás](../../cassettes/go/grupo-bloco-ciclo-go--d36dfa53eaf9.md) | 9 | 10 → 11 | 13 | 10 → 11 |
| [UFRJ](../../cassettes/ufrj/grupo-bloco-ciclo-ufrj--80ae9491ceb4.md) | 7 | 8 → 9 | 11 | 0 → 1 |

A lista vazia da UFRJ tem uma área de tabela vazia e o campo oculto
`hdnInfraNroItens=0`, junto dos campos de identidade e seleção vazios. O
replay exige essa estrutura do formulário para reconhecer o catálogo vazio.
