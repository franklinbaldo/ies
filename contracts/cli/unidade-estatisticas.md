---
type: CommandContract
title: Consultar estatísticas da unidade
operation: unidade.estatisticas
command: ies unidade estatisticas --de AAAA-MM-DD --ate AAAA-MM-DD [--orgao SIGLA] [--detalhar]
effect: read
implementation: complete
---

# Consultar estatísticas da unidade

```sh
ies --json unidade estatisticas --de 2026-10-12 --ate 2026-10-12 [--orgao ORGAO] [--detalhar]
```

Informe os dois dias do intervalo. Use `--unidade SIGLA` para conferir a
unidade ativa antes da consulta, `--orgao ORGAO` para filtrar pelo seletor
`selOrgao` publicado no formulário (`frmEstatisticas`) e `--detalhar` para
incluir o detalhamento por tipo de processo e documento já retornado nas sete
tabelas do mesmo POST.

A CLI abre **Estatísticas** a partir do link publicado no Controle, envia
o formulário com todos os órgãos (ou com o valor resolvido de `--orgao`) e
confere o intervalo (e o `<option selected>` do órgão, quando solicitado) no
relatório. A consulta usa três requisições, ou duas quando o link válido já
está no índice da sessão para a mesma unidade (1 GET se `--orgao` falhar
na validação de um formulário válido no índice). Em ambos os casos, o
formulário é lido antes do POST, e `--detalhar` não acrescenta requisições.

O JSON contém `unidade`, `de`, `ate`, `totais`, opcionalmente `orgao`
(quando `--orgao` foi informado) e `detalhamento` (quando `--detalhar` foi
informado), além de `requisicoes`. As datas publicadas usam `DD/MM/AAAA`. Os
totais de documentos e suas tabelas detalhadas são `null` quando a instalação
omite a tabela correspondente. Em períodos multimês, o detalhamento usa a
última célula da linha e confere a soma contra `TOTAL:`. O tempo médio geral
mantém a forma publicada pelo SEI.

As gravações de [UnB](../../cassettes/unb/unidade-estatisticas-acervo-unb--74b641c4a8a1.md),
[Goiás](../../cassettes/go/unidade-estatisticas-acervo-go--c43eb268ad0d.md)
e [UFRJ](../../cassettes/ufrj/unidade-estatisticas-acervo-ufrj--5d94a0dca37b.md)
contêm Controle, formulário e relatório nos passos 1 a 3. O gravador
preservou a resposta, incluindo o período devolvido, e omitiu o corpo
original do POST. Validado ao vivo em `pen1`..`pen4` e `ufrj` (incluindo
`--orgao ufrj --detalhar` e período multimês; em `go` o menu não publica
`gerar_estatisticas_unidade`, devolvendo `MenuDeEstatisticasNaoReconhecido`),
conforme [relatório live](../../docs/validacao-live/2026-12-13-avanco-comentarios-exportar-estatisticas-prod.md).
