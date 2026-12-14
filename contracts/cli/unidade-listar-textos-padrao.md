---
type: CommandContract
title: Listar os textos padrão da unidade
operation: unidade.listar_textos_padrao
command: ies unidade listar-textos-padrao [--pagina N | --todas] [--unidade SIGLA] [--json]
effect: read
implementation: partial
---

# Listar os textos padrão da unidade

Com uma sessão ativa no SEI, execute:

```sh
ies unidade listar-textos-padrao [--pagina N | --todas] --json
```

Sem `--pagina`, percorre todas as páginas publicadas (como `--todas`) e
restaura a página inicial. Com `--pagina N` (1-based), navega pelo
paginador Infra até a página pedida e publica `pagina_atual` em `--json`.

O comando segue o link de Textos Padrão do menu da unidade. São dois GETs
quando precisa abrir o Controle e um GET quando o índice já tem uma oferta
válida para a mesma sessão e unidade. Use `--unidade SIGLA` para exigir uma
unidade ativa específica. A listagem abrange ID, nome e descrição.

Em JSON, `unidade` identifica a unidade ativa, `total_declarado` traz a
contagem da tabela e `itens` mantém a ordem publicada em todas as páginas
(`hdnInfraPaginaAtual`, restaurando a página inicial quando há mais de uma).
Cada item contém `id` como texto, `nome` e `descricao`. Se a descrição estiver
vazia na tabela, o comando devolve uma string vazia. Os comandos `texto-padrao
obter|alterar|excluir` também localizam e operam registros de qualquer página.

O replay cobre as tabelas originais de UnB, PEN1, PEN2, UFRJ, PEN3, PEN4
e Goiás. [Cassettes de listagem por instalação](../evidencias/unidade-listar_textos_padrao.md).
