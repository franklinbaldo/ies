# Validação live — Avanço de cadastro e inclusão em blocos (14/12/2026)

Registro incremental da validação em instalações públicas de treinamento do SEI
para os comandos e flags desta entrega (`ies cadastro listar-prioridades` e
ampliações de `ies bloco incluir`), antes da consolidação em produção.

## Conectividade inicial das instalações de treinamento

- `pen1`, `pen2`, `pen3`, `pen4`: alcançáveis via HTTPS (`ies --json login` OK).
- `ufrj`: alcançável via HTTPS (`ies --json login` OK).
- `go`: alcançável via HTTPS (`ies --json login` OK).
- `unb`: timeout de conexão TLS na rede externa atual (registrada como `NOT_RUN` quando persistir indisponível).

## Escopo desta entrega

1. `ies cadastro listar-prioridades`: descoberta dos valores configurados em `selTipoPrioridade` na unidade ativa para uso com `--prioridade` em `processo criar` e `processo alterar`.
2. `ies bloco incluir BLOCO`: extensão da inclusão de documentos em bloco de assinatura (`--disponibilizar` via `sbmIncluirDisponibilizar` e seleção múltipla por `--documento` repetível em `frmBlocoEscolher`).
