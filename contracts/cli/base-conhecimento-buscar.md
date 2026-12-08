---
type: CommandContract
title: Pesquisar e ler artigos da Base de Conhecimento
operation: base_conhecimento.buscar
command: ies base-conhecimento buscar TERMO [--abrir ID]
effect: read
implementation: partial
---

# Pesquisar e ler artigos da Base de Conhecimento

Execute `ies base-conhecimento buscar TERMO` para listar a primeira
página da pesquisa por palavras-chave. Para ler um artigo dessa
página, repita a consulta com `--abrir ID`.

O comando usa o link publicado pelo Controle da unidade. A pesquisa
preserva o termo, inclusive aspas e operadores da interface Web, e
envia o formulário servido. Com `--abrir`, o IES exige um endereço
único para o identificador nos resultados da consulta.

Com `--json`, a saída inclui `unidade`, `total` declarado pelo SEI e
`resultados`, com ID e título por linha. A abertura inclui `artigo`,
com ID, título e texto. A lista conserva linhas repetidas publicadas
pela pesquisa.

[Respostas observadas na UFRJ e no PEN3](../../docs/validacao-live/2026-12-08-base-conhecimento-ufrj-pen3.md)
