---
type: CommandContract
title: Listar prioridades legais
operation: cadastro.listar_prioridades
command: ies cadastro listar-prioridades
effect: read
implementation: complete
---

# Listar prioridades legais

```sh
ies --json cadastro listar-prioridades
ies --unidade SIGLA cadastro listar-prioridades
```

O comando consulta o controle `selTipoPrioridade` habilitado no formulário
`frmProcedimentoCadastro` (via **Iniciar Processo** / `procedimento_gerar`) na
unidade ativa, sem postar nem criar processo.

No JSON devolve `unidade`, `prioridades` (cada item com `id` e `nome` válidos
para `--prioridade` em `processo criar` e `processo alterar`), `total` e
`requisicoes`. Quando a instalação não tiver prioridades cadastradas além da
opção vazia (`null`), devolve lista vazia (`"prioridades": []`, `"total": 0`).
Validado na bancada anti-IES e em treinamento (`pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`).
