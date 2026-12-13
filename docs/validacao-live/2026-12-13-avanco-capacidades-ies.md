---
type: SEIObservation
title: Avanço e validação ao vivo de capacidades do IES em treinamento para produção (13/12/2026)
description: Registro vivo da investigação, ampliação de capacidades, validação nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb NOT_RUN por timeout de rede) e liberação para produção
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões privadas `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, confirmação única (`--confirmar`, sem retry automático) e releitura independente do efeito antes de liberar uso em produção. Nenhum cookie, senha, `infra_hash` ou URL assinada é registrado no repositório.

## Conectividade inicial das instalações

- `pen1` (`https://sei.orgao1.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen2` (`https://sei.orgao2.tramita.processoeletronico.gov.br/sei`): acessível.
- `pen3` (`https://sei.orgao3.tramita.processoeletronico.gov.br/sei`): acessível.
- `pen4` (`https://sei.orgao4.tramita.processoeletronico.gov.br/sei`): acessível.
- `ufrj` (`https://teste.sei.tic.ufrj.br/sei`): acessível (`HTTP 301`).
- `go` (`https://seitreinamento.go.gov.br/sei`): acessível (`HTTP 301`).
- `unb` (`https://sei.treinamento.unb.br/sei`): `NOT_RUN` (timeout externo de conexão HTTPS).

## Frentes de investigação e avanço

1. **`ies bloco incluir BLOCO --processo NUP [--confirmar]`** (`src/bloco_incluir_cli.rs`, `src/bloco_incluir/processo_sintetico.rs`):
   - Atualmente bloqueado por `ErroInclusaoProcessual::InclusaoDeProcessoIndisponivel` mesmo com código de confirmação existente; investigar a tela real de inclusão processual em blocos internos e de reunião nas instalações de treinamento, alinhar o fluxo e o anti-IES, validar ao vivo e liberar uso em produção.
2. **Capacidades pendentes de validação ao vivo e correções no SEI real**:
   - Auditar e ensaiar ao vivo nas instalações de treinamento alcançáveis operações com lacunas ou sem validação ao vivo recente (`processo sobrestar` / `retomar` / `unidade sobrestados`, `processo atribuir`, `processo marcar`, `marcador criar/alterar/desativar/reativar/excluir`, `documento salvar`), corrigindo divergências observadas no SEI 4.0/4.1/5.0 e ampliando o suporte em produção.
