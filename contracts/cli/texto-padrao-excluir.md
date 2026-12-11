---
type: CommandContract
title: Excluir um texto padrão da unidade
operation: texto_padrao.excluir
command: ies texto-padrao excluir ID [--unidade SIGLA] [--confirmar] [--json]
effect: write
implementation: partial
---

# Excluir um texto padrão da unidade

Encontre o ID textual com `ies unidade listar-textos-padrao`. Faça a
prévia antes de excluir o texto:

```sh
ies texto-padrao excluir 007
```

A prévia confere a oferta individual da linha e mostra o ID, o nome e a
unidade. Para efetivar a exclusão em uma instalação de treinamento,
repita com `--confirmar`. A CLI envia um POST e relê o catálogo pelo
link da unidade. A confirmação exige o 302 esperado, a saída do ID da
lista e a preservação dos IDs, nomes e descrições dos demais itens.

Use `--unidade SIGLA` para exigir a unidade ativa indicada e `--json`
para receber `unidade`, `id`, `nome` e `excluido`. Se faltar o aceite
do POST, o erro informa a causa e o resultado da releitura. Confira
o catálogo antes de repetir.

O [ciclo gravado no PEN3](../../cassettes/pen3/texto-padrao-ciclo-pen3--b80d6dae654e.md)
registra a oferta individual, o redirecionamento e a lista relida. O IES
deriva os campos do formulário e da ação publicada na linha. A captura
omite o corpo do POST original.
