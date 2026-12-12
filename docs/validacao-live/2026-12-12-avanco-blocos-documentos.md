---
type: SEIObservation
title: Avanço e promoção de capacidades de blocos e criação documental em treinamento (12/12/2026)
description: Plano vivo e registro dos ensaios nas instalações públicas de treinamento para blocos (excluir, concluir, reabrir, disponibilizar, cancelar-disponibilizacao, devolver, incluir --processo) e criação documental (--texto-padrao, --modelo, criar-relacionada)
---

# Avanço e promoção de capacidades — blocos e criação documental (12/12/2026)

Registro vivo dos ensaios realizados nas instalações públicas de treinamento configuradas em [credenciais públicas](../interfaces/credenciais-de-treinamento.md) (`pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`; `unb` conforme disponibilidade de rede), utilizando sessões descartáveis `0700`/`0600` fora do repositório, prévia explícita antes de cada escrita, no máximo uma confirmação `--confirmar` (sem retry automático) e releitura independente antes de liberar o uso em produção.

## Escopo de capacidades

1. **Ciclo de blocos e inclusão processual** (atualmente restritos à bancada `https://sei.test/sei`):
   - `ies bloco excluir BLOCO [--confirmar]`
   - `ies bloco concluir BLOCO [--confirmar]`
   - `ies bloco reabrir BLOCO [--confirmar]`
   - `ies bloco disponibilizar BLOCO [--confirmar]`
   - `ies bloco cancelar-disponibilizacao BLOCO [--confirmar]`
   - `ies bloco devolver BLOCO [--confirmar]`
   - `ies bloco incluir BLOCO --processo NUP [--confirmar]`
2. **Criação documental** (atualmente restrita a treinamento ou sem confirmação):
   - `ies documento criar --texto-padrao NOME [--confirmar]`
   - `ies documento criar --modelo NUMERO [--confirmar]`
   - `ies documento criar-relacionada DOC --processo NUP [--confirmar]`

## Status inicial (pré-ensaio)

Todas as capacidades acima permanecem em validação antes da habilitação para produção; resultados por instalação serão atualizados a cada etapa concluída.
