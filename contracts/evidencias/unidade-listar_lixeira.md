---
type: OperationEvidence
title: unidade.listar_lixeira
operation: unidade.listar_lixeira
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: false
ies_implemented: true
upstream_steps: 3
unresolved_steps: 0
---

# unidade.listar_lixeira

`ies unidade listar-lixeira` segue a oferta do Controle e lê a tabela da unidade. O
replay conferiu oito registros no PEN3 e seis no PEN4.
[Replay da lixeira no PEN3 e PEN4](../../src/unidade_lixeira/acervo.rs#L9)

Os estados por instalação registram a matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **na**.

Motivo registrado: a Lixeira é do SEI 5.0: a caixa não publica `lixeira_listar` no menu (medido em 2026-10-17 no PEN1 4.0.12 e na UFRJ 4.1.5, e em 2026-10-20 na UnB 4.0.9 e no PEN2 4.1.5); ver docs/como-o-sei-funciona.md, Lixeira da unidade

Nenhum passo de prova publicado nesta célula.


## pen1

Estado registrado no Todos: **na**.

Motivo registrado: a Lixeira é do SEI 5.0: a caixa não publica `lixeira_listar` no menu (medido em 2026-10-17 no PEN1 4.0.12 e na UFRJ 4.1.5, e em 2026-10-20 na UnB 4.0.9 e no PEN2 4.1.5); ver docs/como-o-sei-funciona.md, Lixeira da unidade

Nenhum passo de prova publicado nesta célula.


## pen2

Estado registrado no Todos: **na**.

Motivo registrado: a Lixeira é do SEI 5.0: a caixa não publica `lixeira_listar` no menu (medido em 2026-10-17 no PEN1 4.0.12 e na UFRJ 4.1.5, e em 2026-10-20 na UnB 4.0.9 e no PEN2 4.1.5); ver docs/como-o-sei-funciona.md, Lixeira da unidade

Nenhum passo de prova publicado nesta célula.


## ufrj

Estado registrado no Todos: **na**.

Motivo registrado: a Lixeira é do SEI 5.0: a caixa não publica `lixeira_listar` no menu (medido em 2026-10-17 no PEN1 4.0.12 e na UFRJ 4.1.5, e em 2026-10-20 na UnB 4.0.9 e no PEN2 4.1.5); ver docs/como-o-sei-funciona.md, Lixeira da unidade

Nenhum passo de prova publicado nesta célula.


## pen3

Estado registrado no Todos: **demonstrada**.

- `unidade-listar-lixeira-pen3#1` → [unidade-listar-lixeira-pen3--5c1966732efc.md](../../cassettes/pen3/unidade-listar-lixeira-pen3--5c1966732efc.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `unidade-listar-lixeira-pen4#1` → [unidade-listar-lixeira-pen4--9ce2efefabca.md](../../cassettes/pen4/unidade-listar-lixeira-pen4--9ce2efefabca.md)

## go

Estado registrado no Todos: **demonstrada**.

- `unidade-listar-lixeira-go#1` → [unidade-listar-lixeira-go--5bdae5caca6d.md](../../cassettes/go/unidade-listar-lixeira-go--5bdae5caca6d.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
