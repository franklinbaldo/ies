---
type: OperationEvidence
title: processo.acessos_externos
operation: processo.acessos_externos
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: false
ies_implemented: true
upstream_steps: 22
unresolved_steps: 0
---

# processo.acessos_externos

`ies processo acessos-externos` lê a lista publicada na barra do processo. A bancada
distingue acessos ativos e cancelados e verifica a ausência de POST.
[Teste da CLI com acessos ativos e cancelados](../../tests/aies_comentarios_cli/acessos_externos.rs#L28)

Os estados por instalação registram a matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `liberacoes-e-versoes-leitura-unb#4` → [liberacoes-e-versoes-leitura-unb--a781b0fbca8f.md](../../cassettes/unb/liberacoes-e-versoes-leitura-unb--a781b0fbca8f.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `liberacoes-e-versoes-leitura-pen1#4` → [liberacoes-e-versoes-leitura-pen1--f46eada4effb.md](../../cassettes/pen1/liberacoes-e-versoes-leitura-pen1--f46eada4effb.md)
- `processo-acesso-externo-pen1#2,5,8` → [processo-acesso-externo-pen1--a5fc9f019e6b.md](../../cassettes/pen1/processo-acesso-externo-pen1--a5fc9f019e6b.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `liberacoes-e-versoes-leitura-pen2#4` → [liberacoes-e-versoes-leitura-pen2--8524cf9ab35b.md](../../cassettes/pen2/liberacoes-e-versoes-leitura-pen2--8524cf9ab35b.md)
- `processo-acesso-externo-pen2#2,5,8` → [processo-acesso-externo-pen2--4cab0467d307.md](../../cassettes/pen2/processo-acesso-externo-pen2--4cab0467d307.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `liberacoes-e-versoes-leitura-ufrj#4` → [liberacoes-e-versoes-leitura-ufrj--37ca449e6b97.md](../../cassettes/ufrj/liberacoes-e-versoes-leitura-ufrj--37ca449e6b97.md)
- `processo-acesso-externo-ufrj#2,5,8` → [processo-acesso-externo-ufrj--ba3a98eecfc8.md](../../cassettes/ufrj/processo-acesso-externo-ufrj--ba3a98eecfc8.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `liberacoes-e-versoes-leitura-pen3#4` → [liberacoes-e-versoes-leitura-pen3--d26a229876cd.md](../../cassettes/pen3/liberacoes-e-versoes-leitura-pen3--d26a229876cd.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `liberacoes-e-versoes-leitura-pen4#4` → [liberacoes-e-versoes-leitura-pen4--e50e4fdacce1.md](../../cassettes/pen4/liberacoes-e-versoes-leitura-pen4--e50e4fdacce1.md)
- `processo-acesso-externo-pen4#2,5,8` → [processo-acesso-externo-pen4--660ccfe29fd2.md](../../cassettes/pen4/processo-acesso-externo-pen4--660ccfe29fd2.md)

## go

Estado registrado no Todos: **demonstrada**.

- `liberacoes-e-versoes-leitura-go#4` → [liberacoes-e-versoes-leitura-go--3ca10f1df295.md](../../cassettes/go/liberacoes-e-versoes-leitura-go--3ca10f1df295.md)
- `processo-acesso-externo-go#2,5,8` → [processo-acesso-externo-go--34dedaf86d52.md](../../cassettes/go/processo-acesso-externo-go--34dedaf86d52.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
