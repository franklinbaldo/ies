---
type: CommandContract
title: Pesquisar e ler artigos da Base de Conhecimento
operation: base_conhecimento.buscar
command: ies base-conhecimento buscar TERMO [--abrir ID] [--pagina N|--todas]
effect: read
implementation: complete
---

# Pesquisar e ler artigos da Base de Conhecimento

Execute `ies base-conhecimento buscar TERMO` para listar a primeira
página da pesquisa por palavras-chave, `--pagina N` para ler uma página
específica (1-based, 10 itens por página) ou `--todas` para percorrer
todas as páginas da pesquisa. Para ler um artigo presente nos resultados
carregados, combine a consulta com `--abrir ID`.

O comando usa o link publicado pelo Controle da unidade. A pesquisa
preserva o termo, inclusive aspas e operadores da interface Web, envia o
formulário servido (`frmPesquisaBaseConhecimento`) e navega entre páginas
com `hdnInicio` validado pela paginação do SEI. Com `--abrir`, o IES
exige um endereço único para o identificador nos resultados carregados.

Com `--json`, a saída inclui `unidade`, `total` declarado pelo SEI e
`resultados`, com ID e título por linha (`pagina` quando `--pagina` é
informado; `paginas_lidas` quando `--todas` é informado). A abertura
inclui `artigo`, com ID, título e texto. A lista conserva linhas
repetidas publicadas pela pesquisa.

[Respostas observadas na UFRJ e no PEN3](../../docs/validacao-live/2026-12-08-base-conhecimento-ufrj-pen3.md)
