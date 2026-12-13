---
type: CommandContract
title: Listar tipos de documento
operation: cadastro.listar_tipos_documento
command: ies cadastro listar-tipos-documento
effect: read
implementation: verified
---

# Listar tipos de documento

```sh
ies --json cadastro listar-tipos-documento --processo NUP
ies --unidade SIGLA cadastro listar-tipos-documento --processo NUP
```

O comando abre o processo aberto na unidade ativa, segue o link publicado
**Incluir Documento** (`documento_escolher_tipo`) e lista os tipos internos
oferecidos em `#tblSeries` (excluindo **Externo**). Quando a primeira tela
exibe apenas os tipos usados e oferece **Exibir todos** (`hdnFiltroSerie=T`),
o IES aplica o filtro publicado para obter o catálogo completo, mantendo
o mesmo comportamento de escolha de `ies documento criar`.

O JSON retorna `processo`, `unidade`, `tipos` (`id` quando publicado e
`nome`), `total` e `requisicoes`. O catálogo resultante fornece os nomes
exatos aceitos por `--tipo` em `ies documento criar` e `ies documento incluir`.
Uma tabela vazia após o filtro é recusada como `ListaForaDaForma`.
