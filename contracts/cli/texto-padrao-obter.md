---
type: CommandContract
title: Obter um texto padrão da unidade
operation: texto_padrao.obter
command: ies texto-padrao obter ID [--unidade SIGLA] [--json]
effect: read
implementation: partial
---

# Obter um texto padrão da unidade

Com uma sessão ativa no SEI, use `ies unidade listar-textos-padrao` para
encontrar o ID do texto e passe esse ID ao comando. Preserve os zeros iniciais.

```sh
ies texto-padrao obter 007 > texto.html
ies texto-padrao obter 007 --json
```

A leitura segue o link de consulta publicado na linha do catálogo da unidade
ativa. Ao informar `--unidade SIGLA`, você exige que a sessão esteja nessa
unidade. O comando retorna o conteúdo quando o detalhe confirma a unidade,
o ID, o nome e a descrição da linha. A leitura usa três GETs quando precisa
abrir o Controle e dois quando o link do catálogo está no índice da sessão.

A saída padrão contém o fragmento HTML publicado no campo de conteúdo.
O IES lê o valor do campo como o navegador, incluindo espaços, entidades
decodificadas e quebras de linha normalizadas. O comando conserva as
variáveis do modelo e escreve somente o fragmento, sem acrescentar uma
quebra de linha. Com `--json`, o objeto contém `unidade`, `id`, `nome`,
`descricao` e `conteudo_html`.

As [cassettes de consulta](../evidencias/texto_padrao-obter.md) cobrem
UnB, PEN1, PEN2, UFRJ, PEN3, PEN4 e Goiás.
