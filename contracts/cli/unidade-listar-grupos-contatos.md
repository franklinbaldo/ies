---
type: CommandContract
title: Grupos de contatos da unidade
operation: unidade.listar_grupos_contatos
command: ies unidade listar-grupos-contatos
effect: read
implementation: partial
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
---

# Grupos de contatos da unidade

Para consultar os grupos de contatos da unidade ativa, execute `ies unidade listar-grupos-contatos`. O comando também aceita `grupos-contatos`. Para exigir uma unidade específica na sessão, use `ies --unidade SIGLA unidade listar-grupos-contatos`.

Em uma sessão válida, a leitura abre o Controle e segue o link de **Grupos de Contatos** em dois GETs. O IES confere a unidade na lista. Quando o menu não oferece a operação, a CLI retorna `MenuNaoOferecido` após ler o Controle. A disponibilidade depende do menu da sessão. [Evidência por instalação](../evidencias/unidade-listar_grupos_contatos.md).

Com `--json`, a resposta inclui `unidade`, `origem`, `requisicoes`, `total_declarado`, `total_observado`, `faixa_observada` e `grupos`. Cada grupo tem `id` decimal preservado como texto e `nome`. O IES confere o ID entre a seleção da linha e o link **Consultar**. A leitura termina na lista de grupos.

A CLI aceita a página preenchida quando a legenda, o contador e as linhas
concordam. Em um catálogo vazio, o formulário da unidade publica a área
vazia, os campos da página e os comandos assinados de **Novo** e **Fechar**.
A resposta usa `total_declarado: 0`, `total_observado: 0`,
`faixa_observada: null` e `grupos: []`. Uma área vazia com formato
divergente retorna `Lista(VazioNaoComprovado)`.

A CLI recusa paginação e falhas na tabela ou na unidade com código 1 e
`stdout` vazio. Em caso de tela de login, aplica a política de relogin.
[Sessão e relogin](sessao-login.md#relogin-único-nas-leituras).
