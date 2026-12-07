---
type: OperationEvidence
title: processo.exportar
operation: processo.exportar
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: false
ies_implemented: true
upstream_steps: 14
unresolved_steps: 0
---

# processo.exportar

`ies processo exportar` baixa PDF e ZIP nativos. No cenário de PDF integral de Goiás,
a CLI baixou do anti-IES um arquivo byte a byte igual ao original.
[Captura e comparação do PDF integral de Goiás](../../docs/validacao-live/2026-12-06-go-editor-exportacao.md)

Os estados por instalação registram a matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `processo-arquivo-apenas-alem-de-100-unb#1` → [processo-arquivo-apenas-alem-de-100-unb--dff8c4a20a0d.md](../../cassettes/unb/processo-arquivo-apenas-alem-de-100-unb--dff8c4a20a0d.md)
- `processo-arquivo-documentos-unb#1,2` → [processo-arquivo-documentos-unb--4462ca5487d7.md](../../cassettes/unb/processo-arquivo-documentos-unb--4462ca5487d7.md)
- `processo-arquivo-pdf-unb#1` → [processo-arquivo-pdf-unb--216a198480de.md](../../cassettes/unb/processo-arquivo-pdf-unb--216a198480de.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `processo-arquivo-pdf-pen1#1` → [processo-arquivo-pdf-pen1--dc7105ed0350.md](../../cassettes/pen1/processo-arquivo-pdf-pen1--dc7105ed0350.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `processo-arquivo-pdf-pen2#1` → [processo-arquivo-pdf-pen2--bd2c2facb9f2.md](../../cassettes/pen2/processo-arquivo-pdf-pen2--bd2c2facb9f2.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `processo-arquivo-documentos-ufrj#1,2` → [processo-arquivo-documentos-ufrj--e31767afa85d.md](../../cassettes/ufrj/processo-arquivo-documentos-ufrj--e31767afa85d.md)
- `processo-arquivo-pdf-ufrj#1` → [processo-arquivo-pdf-ufrj--79b3979e9b95.md](../../cassettes/ufrj/processo-arquivo-pdf-ufrj--79b3979e9b95.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `processo-arquivo-documentos-pen3#1,2` → [processo-arquivo-documentos-pen3--c735f3427e2d.md](../../cassettes/pen3/processo-arquivo-documentos-pen3--c735f3427e2d.md)
- `processo-arquivo-pdf-pen3#1` → [processo-arquivo-pdf-pen3--281b724cb8d5.md](../../cassettes/pen3/processo-arquivo-pdf-pen3--281b724cb8d5.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `processo-arquivo-pdf-pen4#1` → [processo-arquivo-pdf-pen4--a7ae3f8b4c13.md](../../cassettes/pen4/processo-arquivo-pdf-pen4--a7ae3f8b4c13.md)

## go

Estado registrado no Todos: **demonstrada**.

- `processo-arquivo-pdf-go#1` → [processo-arquivo-pdf-go--05c4342a73ec.md](../../cassettes/go/processo-arquivo-pdf-go--05c4342a73ec.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
