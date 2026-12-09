---
type: CommandContract
title: Consultar estatísticas da unidade
operation: unidade.estatisticas
command: ies unidade estatisticas --de AAAA-MM-DD --ate AAAA-MM-DD
effect: read
implementation: partial
---

# Consultar estatísticas da unidade

```sh
ies --json unidade estatisticas --de 2026-10-12 --ate 2026-10-12
```

Informe os dois dias do intervalo. Use `--unidade SIGLA` para conferir a
unidade ativa antes da consulta.

A CLI abre **Estatísticas** a partir do link publicado no Controle, envia
o formulário com todos os órgãos e confere o intervalo no relatório. A
consulta usa três requisições, ou duas quando o link válido já está no
índice da sessão para a mesma unidade. Em ambos os casos, o formulário
é lido antes do POST, e a consulta termina na página dos totais.

O JSON contém `unidade`, `de`, `ate`, `totais` e `requisicoes`. As datas
publicadas usam `DD/MM/AAAA`. Os totais de documentos são `null` quando a
instalação omite a tabela correspondente. O tempo médio geral mantém a
forma publicada pelo SEI.

As gravações de [UnB](../../cassettes/unb/unidade-estatisticas-acervo-unb--74b641c4a8a1.md),
[Goiás](../../cassettes/go/unidade-estatisticas-acervo-go--c43eb268ad0d.md)
e [UFRJ](../../cassettes/ufrj/unidade-estatisticas-acervo-ufrj--5d94a0dca37b.md)
contêm Controle, formulário e relatório nos passos 1 a 3. O gravador
preservou a resposta, incluindo o período devolvido, e omitiu o corpo
original do POST. A bancada usa totais sintéticos guardados por unidade
e intervalo em SQLite.
