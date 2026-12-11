---
type: CommandContract
title: Excluir um grupo de e-mail da unidade
operation: grupo_email.excluir
command: ies grupo-email excluir ID [--unidade SIGLA] [--confirmar] [--json]
effect: write
implementation: partial
---

# Excluir um grupo de e-mail da unidade

Encontre o ID com `ies unidade listar-grupos-email`. Passe esse ID à
prévia para conferir a oferta individual e os dados do grupo:

```sh
ies grupo-email excluir 007
```

Para efetivar a exclusão em treinamento, repita o comando com
`--confirmar`. A CLI envia um POST e relê a lista pelo link do menu.
A confirmação exige o 302 esperado, a ausência do ID e a permanência
dos demais grupos com os mesmos IDs, nomes e descrições.

Use `--unidade SIGLA` para exigir a unidade ativa indicada e `--json`
para receber os campos `id`, `nome`, `unidade` e `excluido`.
Se faltar o aceite do POST, o erro informa a causa e o resultado da
releitura. Confira a lista antes de repetir.

O [ciclo gravado no PEN3](../../cassettes/pen3/grupo-email-ciclo-pen3--d8c7dfa800fc.md)
registra a oferta, o redirecionamento e a lista vazia relida. O POST
da CLI vem do formulário e da ação individual publicada. A gravação
omite o corpo original do POST.
