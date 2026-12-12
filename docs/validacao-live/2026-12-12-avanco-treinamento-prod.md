---
type: SEIObservation
title: Avanço e validação ao vivo de capacidades do IES em treinamento para produção (12/12/2026 — rodada 3)
description: Registro vivo de investigação, correções, ampliação de capacidades, ensaios nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb conforme disponibilidade) e liberação para produção
---

# Avanço de capacidades do IES — treinamento para produção (12/12/2026)

Ensaios conduzidos nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões privadas `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, no máximo um envio mutador com `--confirmar` (sem retry automático) e releitura independente antes da liberação para produção em [src/origem_de_treinamento.rs](../../src/origem_de_treinamento.rs).

## Frente em curso

1. Levantamento ao vivo de capacidades parciais, não ensaiadas ou com lacunas em `pen1`, `pen2`, `pen3`, `pen4`, `ufrj` e `go` (`unb` em `NOT_RUN` quando indisponível na rede).
2. Ampliação de capacidades reais da CLI (ex.: anexação externa além de PDF nato-digital, envio com retorno programado, filtros avançados e correções de paridade com o SEI real).
3. Validação ponta a ponta em treinamento e promoção/liberação para uso em produção.
