---
type: OperationEvidence
title: documento.assinaturas_externas
operation: documento.assinaturas_externas
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: false
ies_implemented: true
upstream_steps: 10
unresolved_steps: 0
---

# documento.assinaturas_externas

Os estados por instalação registram a matriz de demonstrações do Todos.
A CLI lê a lista de liberações do documento. O replay da UFRJ confere a
mesma liberação antes e depois do cancelamento gravado.
[Referência da operação](../cli/documento-assinaturas-externas.md) · [Evidência do IES](https://github.com/franklinbaldo/ies/actions/runs/47829228261)

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `liberacoes-e-versoes-leitura-unb#5` → [liberacoes-e-versoes-leitura-unb--a781b0fbca8f.md](../../cassettes/unb/liberacoes-e-versoes-leitura-unb--a781b0fbca8f.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `liberacoes-e-versoes-leitura-pen1#5` → [liberacoes-e-versoes-leitura-pen1--f46eada4effb.md](../../cassettes/pen1/liberacoes-e-versoes-leitura-pen1--f46eada4effb.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `liberacoes-e-versoes-leitura-pen2#5` → [liberacoes-e-versoes-leitura-pen2--8524cf9ab35b.md](../../cassettes/pen2/liberacoes-e-versoes-leitura-pen2--8524cf9ab35b.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `documento-assinatura-externa-ufrj#3,6,9` → [documento-assinatura-externa-ufrj--7e09a1815b35.md](../../cassettes/ufrj/documento-assinatura-externa-ufrj--7e09a1815b35.md)
- `liberacoes-e-versoes-leitura-ufrj#5` → [liberacoes-e-versoes-leitura-ufrj--37ca449e6b97.md](../../cassettes/ufrj/liberacoes-e-versoes-leitura-ufrj--37ca449e6b97.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `liberacoes-e-versoes-leitura-pen3#5` → [liberacoes-e-versoes-leitura-pen3--d26a229876cd.md](../../cassettes/pen3/liberacoes-e-versoes-leitura-pen3--d26a229876cd.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `liberacoes-e-versoes-leitura-pen4#5` → [liberacoes-e-versoes-leitura-pen4--e50e4fdacce1.md](../../cassettes/pen4/liberacoes-e-versoes-leitura-pen4--e50e4fdacce1.md)

## go

Estado registrado no Todos: **demonstrada**.

- `liberacoes-e-versoes-leitura-go#5` → [liberacoes-e-versoes-leitura-go--3ca10f1df295.md](../../cassettes/go/liberacoes-e-versoes-leitura-go--3ca10f1df295.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
