---
type: SEIObservation
title: Avanço e validação ao vivo de capacidades do IES em treinamento para produção (13/12/2026 — bloco incluir processo e ampliações)
description: Registro vivo da investigação, implementação em IES/anti-IES e validação ao vivo nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb NOT_RUN se inacessível) para habilitar novas capacidades em produção
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões privadas `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, no máximo um envio mutador por `--confirmar` (sem retry automático) e releitura independente antes da liberação para produção. Nenhum cookie, senha, `infra_hash` ou URL assinada é gravado no repositório.

## Conectividade inicial

- `pen1` (`https://sei.orgao1.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen2` (`https://sei.orgao2.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen3` (`https://sei.orgao3.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen4` (`https://sei.orgao4.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `ufrj` (`https://teste.sei.tic.ufrj.br/sei`): acessível (`HTTP 301`).
- `go` (`https://seitreinamento.go.gov.br/sei`): acessível (`HTTP 301`).
- `unb` (`https://sei.treinamento.unb.br/sei`): `NOT_RUN` (timeout de conexão HTTPS `HTTP 000`).

## Frentes executadas e planejadas

- Nota inicial: `ies bloco incluir --processo` já havia sido validado e liberado para produção no PR #1721 (`a5709c75`).

### 1. `ies bloco alterar` (`--tipo assinatura|interno|reuniao`, `--descricao`, `--para`, `--retirar-para`) — CONCLUÍDA E LIBERADA EM PRODUÇÃO

- **Descoberta ao vivo (`pen1`, `ufrj`, `go`):** `bloco_assinatura_alterar`, `bloco_interno_alterar` e `bloco_reuniao_alterar` compartilham `form#frmBlocoCadastro`, `sbmAlterarBloco="Salvar"`, `txtDescricao`/`txaDescricao`, `selGrupoBloco`, `selUnidades`, `hdnIdBloco`, `hdnUnidades` e respondem com 302 para `bloco_*_listar&acao_origem=bloco_*_alterar&...#ID-<bloco>`.
- **Implementação e testes:** adicionada ação `BlocoInternoAlterar`, generalizada a derivação/confirmação tipada em `ies`, suporte no `iesei`/`anti-ies` (migração `0097_bloco_alterar_estendido.sql`), E2E em `tests/bloco_destino_https/composicao.rs`, contrato em `contracts/cli/blocos.md` e matriz em `docs/performance/matriz-requisicoes-blocos.md`. Rejeição explícita (`InternoSemDestinos`) ao informar `--para`/`--retirar-para` em `--tipo interno`.
- **Validação ao vivo (13/12/2026, sessões temporárias e limpeza imediata dos blocos criados):**
  - `pen1`: PASS (`assinatura #121`, `interno #122`, `reuniao #123` — prévia, `--para`, `--descricao`, idempotência, `--retirar-para` e `excluir`).
  - `pen2`: PASS (`assinatura #29`, `interno #30`, `reuniao #31` — prévia, `--para`, `--descricao`, idempotência, `--retirar-para` e `excluir`).
  - `pen3`: PASS (`assinatura #40`, `interno #41`, `reuniao #42` — prévia, `--para`, `--descricao`, idempotência, `--retirar-para` e `excluir`).
  - `pen4`: PASS (`assinatura #31`, `interno #32`, `reuniao #33` — prévia, `--para`, `--descricao`, idempotência, `--retirar-para` e `excluir`).
  - `ufrj`: PASS (`assinatura #530`, `interno #531`, `reuniao #532` — prévia, `--para`, `--descricao`, idempotência, `--retirar-para` e `excluir`).
  - `go`: PASS (`assinatura #275436`, `interno #275437`, `reuniao #275438` — prévia, `--para`, `--descricao`, idempotência, `--retirar-para` e `excluir`).
  - `unb`: `NOT_RUN` (timeout `HTTP 000`).

### 2. `ies processo sobrestar --vincular NUP_DESTINO` (`rdoSobrestar=V`) — EM DESENVOLVIMENTO

- **Descoberta ao vivo (`pen1`, `ufrj`, `go`):** `procedimento_sobrestar` resolve o destino via `protocolo_RI1023`, preenche `hdnIdProcedimentoDestino`, `txtProcedimentoDestino`, `txtIdentificacaoProcedimentoDestino`, redireciona por 302 para `arvore_visualizar` e publica `vinculacao` na tela `procedimento_sobrestado_listar` (`ies unidade sobrestados`).

### 3. Outras capacidades em investigação

- Avaliar `ies cadastro` / `ies documento incluir` (`documento_gerar`, `documento_gerar_multiplo`) conforme viabilidade e escopo deste PR.
