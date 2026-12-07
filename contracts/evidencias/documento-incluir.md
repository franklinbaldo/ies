---
type: OperationEvidence
title: documento.incluir
operation: documento.incluir
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 7
unresolved_steps: 0
---

# documento.incluir

Os estados por instalação registram a matriz de demonstrações do Todos.
O IES inclui um documento público a partir de um modelo em cada processo
do lote e confere os documentos nas árvores relidas. Passaram os replays
de Goiás e da UnB e os testes da CLI contra o anti-IES. Os corpos originais
dos POSTs e o ensaio da CLI em treinamento seguem `NOT_RUN`.
[Contrato da CLI](../cli/documento-incluir.md) ·
[Replay Goiás e UnB](https://github.com/franklinbaldo/ies/actions/runs/47910610213) ·
[Suíte da CLI contra o anti-IES](https://github.com/franklinbaldo/ies/actions/runs/47910680443)

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `documento-incluir-unb#6` → [documento-incluir-unb--cbaae321c0c1.md](../../cassettes/unb/documento-incluir-unb--cbaae321c0c1.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `documento-incluir-pen1#6` → [documento-incluir-pen1--3d879b332aac.md](../../cassettes/pen1/documento-incluir-pen1--3d879b332aac.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `documento-incluir-pen2#6` → [documento-incluir-pen2--d717b7e5a034.md](../../cassettes/pen2/documento-incluir-pen2--d717b7e5a034.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `documento-incluir-ufrj#6` → [documento-incluir-ufrj--2ae847715992.md](../../cassettes/ufrj/documento-incluir-ufrj--2ae847715992.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `documento-incluir-pen3#6` → [documento-incluir-pen3--afde2b1d5f4b.md](../../cassettes/pen3/documento-incluir-pen3--afde2b1d5f4b.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `documento-incluir-pen4#6` → [documento-incluir-pen4--ed9e81156eab.md](../../cassettes/pen4/documento-incluir-pen4--ed9e81156eab.md)

## go

Estado registrado no Todos: **demonstrada**.

- `documento-incluir-go#6` → [documento-incluir-go--fa4845e16ba9.md](../../cassettes/go/documento-incluir-go--fa4845e16ba9.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
