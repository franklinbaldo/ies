---
type: SEIObservation
title: Avanço de capacidades do IES em treinamento para produção (13/12/2026 — frentes complementares)
description: Registro vivo da investigação, ampliação de capacidades da CLI, testes E2E no anti-IES e validação ao vivo nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb conforme disponibilidade) para uso em produção
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões efêmeras `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, confirmação única (`--confirmar`, sem retry automático) e releitura independente do efeito antes de liberar ou confirmar uso em produção. Nenhum cookie, senha, `infra_hash` ou URL assinada é registrado no repositório.

## Conectividade inicial das instalações

- `pen1` (`https://sei.orgao1.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen2` (`https://sei.orgao2.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen3` (`https://sei.orgao3.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen4` (`https://sei.orgao4.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `ufrj` (`https://teste.sei.tic.ufrj.br/sei`): acessível (`HTTP 301`).
- `go` (`https://seitreinamento.go.gov.br/sei`): acessível (`HTTP 301`).
- `unb` (`https://sei.treinamento.unb.br/sei`): `NOT_RUN` (timeout externo de conexão HTTPS).

## Frentes planejadas

1. **`ies grupo-email alterar`**:
   - Permitir alteração parcial (`--nome`, `--descricao`, `--membro`, `--adicionar`, `--remover` opcionais, exigindo ao menos uma opção) preservando nome, descrição e membros omitidos, sem sobrescrever com vazio, com detecção de no-op antes do POST, suporte em `anti-ies` e validação ao vivo nas 6 instalações alcançáveis.
2. **`ies texto-padrao alterar`**:
   - Permitir alteração parcial (`--nome`, `--descricao`, `--conteudo-arquivo` opcionais, exigindo ao menos uma opção) preservando os campos omitidos a partir do formulário lido, com detecção de no-op antes do POST e validação ao vivo nas 6 instalações alcançáveis.
3. **`ies documento incluir` / `ies unidade recebidos|gerados|sobrestados --todas`**:
   - Investigar suporte real de `frmDocumentoGeracaoMultiplo` nas instalações de treinamento (documento em branco `rdoTextoInicial=N` e campos adicionais quando ofertados) e paginação integral `--todas` em `recebidos`, `gerados` e `sobrestados`.
4. **Liberação em produção**:
   - Conferir que todas as variantes de `Escrita` em [`src/origem_de_treinamento.rs`](../../src/origem_de_treinamento.rs) permanecem liberadas para produção e que nenhum bloqueio artificial de origem impeça os usuários de executar os comandos avançados em produção.
