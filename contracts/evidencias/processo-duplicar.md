---
type: OperationEvidence
title: processo.duplicar
operation: processo.duplicar
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 7
unresolved_steps: 0
---

# processo.duplicar

`ies processo duplicar --documento` copia o documento selecionado pelo número SEI e
confere o novo processo. A bancada verifica a cópia de um entre dois documentos
homônimos.
[Teste da duplicação seletiva](../../tests/aies_processo_criar_cli/duplicacao.rs#L119) · [Replay PEN1](https://github.com/franklinbaldo/ies/actions/runs/47873709163)

Os estados por instalação registram a matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `processo-duplicar-unb#5` → [processo-duplicar-unb--17affc3ba81e.md](../../cassettes/unb/processo-duplicar-unb--17affc3ba81e.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `processo-duplicar-pen1#5` → [processo-duplicar-pen1--edfdba8a1991.md](../../cassettes/pen1/processo-duplicar-pen1--edfdba8a1991.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `processo-duplicar-pen2#5` → [processo-duplicar-pen2--f63f5911cc9e.md](../../cassettes/pen2/processo-duplicar-pen2--f63f5911cc9e.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `processo-duplicar-ufrj#5` → [processo-duplicar-ufrj--d184ec3d8e0c.md](../../cassettes/ufrj/processo-duplicar-ufrj--d184ec3d8e0c.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `processo-duplicar-pen3#5` → [processo-duplicar-pen3--b15ed942f61c.md](../../cassettes/pen3/processo-duplicar-pen3--b15ed942f61c.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `processo-duplicar-pen4#5` → [processo-duplicar-pen4--24dec9ab8eeb.md](../../cassettes/pen4/processo-duplicar-pen4--24dec9ab8eeb.md)

## go

Estado registrado no Todos: **demonstrada**.

- `processo-duplicar-go#5` → [processo-duplicar-go--624c6d290205.md](../../cassettes/go/processo-duplicar-go--624c6d290205.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
