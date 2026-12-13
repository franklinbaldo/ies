---
type: CommandContract
title: Listar tipos de documento externo
operation: cadastro.listar_tipos_documento_externo
command: ies cadastro listar-tipos-documento-externo --processo NUP
effect: read
implementation: complete
---

# Listar tipos de documento externo

```sh
ies --json cadastro listar-tipos-documento-externo --processo 00001.000001/2026-01
ies --unidade SIGLA cadastro listar-tipos-documento-externo --processo 00001.000001/2026-01
```

O comando abre um processo aberto na unidade ativa, segue a inclusão de
documento até **Externo** (`documento_receber`) sem fazer upload nem gravar
cadastro, e devolve:

- `tipos`: todas as opções válidas de `selSerie` (`id`, `nome`),
- `extensoes_permitidas`: todas as extensões e limites declarados em `arrExt` (`extensao`, `limite_mb`, `limite_bytes`),
- `tipos_conferencia`: as opções válidas de `selTipoConferencia` (`id`, `nome`),
- `processo`, `unidade`, `total` e `requisicoes`.

Na bancada anti-IES e nas instalações de treinamento (`pen1`, `pen2`, `pen3`,
`ufrj`, `go`), um único acesso a `documento_receber` já publica os três
catálogos sem postar criação.
