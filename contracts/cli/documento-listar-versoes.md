---
type: CommandContract
title: Listar as versões de um documento
operation: documento.listar_versoes
command: ies documento listar-versoes DOC
effect: read
implementation: partial
---

# Listar as versões de um documento

Com uma sessão SEI configurada, execute `ies documento listar-versoes DOC`.
Se souber o número do processo, use `ies documento --processo NUP listar-versoes DOC`.

O comando segue o link de histórico publicado na barra do documento. Ele confere a
tabela e exibe versão, usuário, unidade e data de modificação de cada linha na
ordem recebida. Com `--json`, a saída contém também `numero`, `processo`, `total`,
`versao_atual` e `requisicoes`. A saída inclui os metadados sem o conteúdo das versões.

Se a barra não publicar o histórico ou a tabela divergir da contagem, o comando
retorna erro. Para abrir o conteúdo de uma versão, use `ies documento DOC --versao N`.
[Contrato de leitura de versões](documento-obter-versoes.md) · [Evidências da listagem](../evidencias/documento-listar_versoes.md)
