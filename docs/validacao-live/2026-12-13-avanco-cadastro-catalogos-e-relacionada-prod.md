---
type: SEIObservation
title: Avanço de capacidades do IES — catálogos cadastrais, paginação de catálogos e criação relacionada em treinamento para produção (13/12/2026)
description: Registro vivo da investigação, ampliação de capacidades da CLI, testes E2E no anti-IES e validação ao vivo nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb conforme disponibilidade) para uso em produção
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões efêmeras `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, confirmação única (`--confirmar`, sem retry automático) e releitura independente do efeito antes de liberar uso em produção. Nenhum cookie, senha, `infra_hash` ou URL assinada é gravado no repositório.

## Conectividade inicial das instalações

- `pen1` (`https://sei.orgao1.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen2` (`https://sei.orgao2.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen3` (`https://sei.orgao3.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen4` (`https://sei.orgao4.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `ufrj` (`https://teste.sei.tic.ufrj.br/sei`): acessível (`HTTP 301`).
- `go` (`https://seitreinamento.go.gov.br/sei`): acessível (`HTTP 301`).
- `unb` (`https://sei.treinamento.unb.br/sei`): `NOT_RUN` (timeout externo de conexão HTTPS).

## Frentes planejadas

1. **Catálogos cadastrais (`ies cadastro`)**:
   - Investigar e implementar `ies cadastro listar-tipos-documento-externo --processo NUP` (tipos externos, extensões `arrExt` e tipos de conferência) e `ies cadastro listar-hipoteses-legais` (hipóteses `ID#NOME` ativas para `--nivel restrito`).
2. **Paginação completa nos catálogos da unidade**:
   - Suportar listas paginadas em `ies unidade listar-grupos-acompanhamento`, `ies unidade listar-textos-padrao`, `ies unidade listar-grupos-contatos` e `ies unidade listar-grupos-bloco` (incluindo itens em páginas posteriores).
3. **Ampliação de `ies documento criar-relacionada`** (e revisão de capacidades complementares em treinamento):
   - Investigar o formulário `publicacao_gerar_relacionada` e ampliar metadados, nível/hipótese e texto inicial quando oferecidos.
4. **Validação ao vivo nas instalações de treinamento e liberação para produção**:
   - Exercitar cada frente nas instalações alcançáveis (`pen1..pen4`, `ufrj`, `go`), limpar dados descartáveis e manter uso liberado em produção em [`src/origem_de_treinamento.rs`](../../src/origem_de_treinamento.rs).
