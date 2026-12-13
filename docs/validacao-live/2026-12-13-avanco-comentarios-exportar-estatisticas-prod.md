---
type: SEIObservation
title: Avanço e validação ao vivo de comentários, exportação, estatísticas e capacidades do IES para produção (13/12/2026)
description: Registro da investigação ao vivo nas instalações públicas de treinamento, evolução do IES/anti-IES/iesei e validação antes da liberação para produção
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Frente iniciada sobre a base `origin/main` (`ab0348e`) para investigar, avançar e validar ao vivo capacidades da CLI nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), assegurando uso liberado para produção após comprovação.

## Frentes em andamento

1. **Investigação e avanço de `ies processo comentarios` (`--todos`, paginação `--pagina`/`--todas`)**:
   - Verificar nas instalações de treinamento (`pen1..pen4`, `ufrj`, `go`) a alternância de visão (`P` ↔ `T` / "Ver todos") e a paginação Infra em `frmComentarioLista`.
2. **Investigação e validação ao vivo de `ies processo exportar` (integral e seletivo `--documentos` em PDF/ZIP)**:
   - Conferir ao vivo o comportamento de `frmProcedimentoPdf` e `frmProcedimentoZip` (incluindo nomes dos membros do ZIP seletivo e seleção de documentos da árvore).
3. **Investigação e avanço de `ies unidade estatisticas` (`--orgao` e detalhamento) e demais capacidades pendentes em treinamento**:
   - Verificar as opções de órgão e tabelas de detalhamento publicadas pelas instalações reais.

## Regras de segurança e execução

- Uso exclusivo de sessões privadas `0700`/`0600` fora do repositório.
- Nenhuma credencial, cookie, `infra_hash` ou URL assinada será gravada no repositório.
- Escritas seguem prévia explícita, `--confirmar` único (sem retry) e releitura independente, com limpeza dos artefatos descartáveis em treinamento.
