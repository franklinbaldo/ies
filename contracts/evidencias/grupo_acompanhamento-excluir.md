---
type: OperationEvidence
title: grupo_acompanhamento.excluir
operation: grupo_acompanhamento.excluir
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 7
unresolved_steps: 0
---

# grupo_acompanhamento.excluir

O replay cobre PEN1, Goiás, UFRJ e UnB. A CLI deriva o POST individual
do formulário publicado para o ID da linha, confere o 302 e relê o
catálogo. Nas gravações, apenas o grupo criado no próprio ciclo sai.
O gravador registra o método, a URL e a resposta, sem o corpo do POST.

A bancada usa o SQLite existente. Recusa atomicamente um grupo
referenciado por acompanhamentos. O E2E do último grupo usa uma área de
tabela vazia e contador zero, forma Infra reproduzida do Acompanhamento
Especial no PEN4. As 84 respostas de catálogo nos sete ciclos originais
contêm grupos, incluindo as releituras após exclusão. Ensaio em treinamento: `NOT_RUN`.

[Contrato da CLI](../cli/grupo-acompanhamento-excluir.md)

Os estados abaixo vêm da matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `grupo-acompanhamento-ciclo-unb#8` → [grupo-acompanhamento-ciclo-unb--059dd5f2d67b.md](../../cassettes/unb/grupo-acompanhamento-ciclo-unb--059dd5f2d67b.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `grupo-acompanhamento-ciclo-pen1#8` → [grupo-acompanhamento-ciclo-pen1--f00ee38653c1.md](../../cassettes/pen1/grupo-acompanhamento-ciclo-pen1--f00ee38653c1.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `grupo-acompanhamento-ciclo-pen2#8` → [grupo-acompanhamento-ciclo-pen2--5838fa8fce4b.md](../../cassettes/pen2/grupo-acompanhamento-ciclo-pen2--5838fa8fce4b.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `grupo-acompanhamento-ciclo-ufrj#8` → [grupo-acompanhamento-ciclo-ufrj--74c25fd954d7.md](../../cassettes/ufrj/grupo-acompanhamento-ciclo-ufrj--74c25fd954d7.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `grupo-acompanhamento-ciclo-pen3#8` → [grupo-acompanhamento-ciclo-pen3--644306b4510a.md](../../cassettes/pen3/grupo-acompanhamento-ciclo-pen3--644306b4510a.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `grupo-acompanhamento-ciclo-pen4#8` → [grupo-acompanhamento-ciclo-pen4--d268a726a0f2.md](../../cassettes/pen4/grupo-acompanhamento-ciclo-pen4--d268a726a0f2.md)

## go

Estado registrado no Todos: **demonstrada**.

- `grupo-acompanhamento-ciclo-go#8` → [grupo-acompanhamento-ciclo-go--085eff32edc1.md](../../cassettes/go/grupo-acompanhamento-ciclo-go--085eff32edc1.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
