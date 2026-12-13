---
type: CommandContract
title: Listar hipóteses legais
operation: cadastro.listar_hipoteses_legais
command: ies cadastro listar-hipoteses-legais
effect: read
implementation: complete
---

# Listar hipóteses legais

```sh
ies --json cadastro listar-hipoteses-legais
ies --json cadastro listar-hipoteses-legais --processo 00001.000001/2026-01
ies --unidade SIGLA cadastro listar-hipoteses-legais
```

O comando consulta o catálogo ativo de hipóteses legais para `--nivel restrito`
via `hipotese_legal_select_nome_base_legal` (`staNivelAcesso=1`), conferindo que
o formulário oferece `optRestrito` habilitado na unidade ativa. Sem
`--processo`, abre **Iniciar Processo** (`procedimento_gerar`); com
`--processo NUP`, abre `documento_receber` do processo informado.

No JSON devolve `unidade`, `processo` (quando informado), `nivel`, `hipoteses`
(cada item com `id`, `nome` e `opcao` no formato exato `ID#NOME` aceito por
`--hipotese-legal`), `total` e `requisicoes`. Validado na bancada anti-IES e em
treinamento (`pen1`, `pen2`, `pen3`, `ufrj`, `go`).
