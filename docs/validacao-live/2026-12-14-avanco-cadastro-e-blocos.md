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

## 1. `ies cadastro listar-prioridades` (validado ao vivo)

Executado com `./target/debug/ies --json cadastro listar-prioridades` a frio e aquecido (reúso do índice):

| Origem | Unidade | Total | Prioridades observadas | Requisições (frio / aquecido) | Resultado |
| --- | --- | --- | --- | --- | --- |
| `pen1` | `TESTE` | `0` | `[]` | `4 / 3` | OK (`rc=0`) |
| `pen2` | `TESTE` | `0` | `[]` | `4 / 3` | OK (`rc=0`) |
| `pen3` | `TESTE` | `0` | `[]` | `4 / 3` | OK (`rc=0`) |
| `pen4` | `TESTE` | `0` | `[]` | `4 / 3` | OK (`rc=0`) |
| `ufrj` | `PR-P` | `6` | PcD, Idoso 60–80, Idoso >80, Doença Grave, ECA, Licença Ambiental | `4 / 3` | OK (`rc=0`) |
| `go` | `CGE/GETEC-18153` | `3` | `alta` (`1`), `média` (`2`), `baixa` (`3`) | `4 / 3` | OK (`rc=0`) |
| `unb` | — | — | — | — | `NOT_RUN` (timeout TLS externo) |

