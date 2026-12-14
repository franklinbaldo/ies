---
type: CommandContract
title: Grupos de contatos da unidade
operation: unidade.listar_grupos_contatos
command: ies unidade listar-grupos-contatos [--pagina N | --todas]
effect: read
implementation: partial
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
---

# Grupos de contatos da unidade

Para consultar os grupos de contatos da unidade ativa, execute `ies unidade listar-grupos-contatos [--pagina N | --todas]`. O comando também aceita `grupos-contatos`. Para exigir uma unidade específica na sessão, use `ies --unidade SIGLA unidade listar-grupos-contatos`.

Com índice vazio, a leitura abre o Controle e segue o link de **Grupos de Contatos** em dois GETs. Com a oferta guardada na mesma instalação, sessão e unidade, faz um GET. A lista precisa confirmar a sigla da unidade e o escopo do formulário. Se a tela contradisser a oferta, o IES descarta o link e consulta o Controle. Quando o menu não oferece a operação, a CLI retorna `MenuNaoOferecido`. [Evidência por instalação](../evidencias/unidade-listar_grupos_contatos.md).

Com `--json`, a resposta inclui `unidade`, `origem`, `requisicoes`, `total_declarado`, `total_observado`, `faixa_observada` e `grupos` (além de `pagina_atual` com `--pagina N`; sem `--pagina`, percorre todas as páginas como `--todas` e restaura a inicial). Cada grupo tem `id` decimal preservado como texto e `nome`. O IES confere o ID entre a seleção da linha e o link **Consultar**. A leitura termina na lista de grupos.

A CLI aceita a página preenchida quando a legenda, o contador e as linhas
concordam. Quando o catálogo publica múltiplas páginas via `hdnInfraPaginaAtual`,
a listagem percorre todas as páginas mantendo a unicidade de IDs e restaura a
página inicial, e `grupo-contato obter|alterar|excluir` também operam registros
de qualquer página. Em um catálogo vazio, o formulário da unidade publica a área
vazia, os campos da página e os comandos assinados de **Novo** e **Fechar**.
A resposta usa `total_declarado: 0`, `total_observado: 0`,
`faixa_observada: null` e `grupos: []`. Uma área vazia com formato
divergente retorna `Lista(VazioNaoComprovado)`.

Falhas na tabela ou na unidade encerram com código 1 e `stdout` vazio.
Em caso de tela de login, aplica a política de relogin.
[Sessão e relogin](sessao-login.md#relogin-único-nas-leituras).
