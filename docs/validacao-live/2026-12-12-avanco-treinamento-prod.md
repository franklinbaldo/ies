---
type: SEIObservation
title: Avanço e validação ao vivo de capacidades do IES em treinamento para produção (12/12/2026 — rodada 3)
description: Registro vivo de investigação, correções, ampliação de capacidades, ensaios nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb conforme disponibilidade) e liberação para produção
---

# Avanço de capacidades do IES — treinamento para produção (12/12/2026)

Ensaios conduzidos nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões privadas `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, no máximo um envio mutador com `--confirmar` (sem retry automático) e releitura independente antes da liberação para produção em [src/origem_de_treinamento.rs](../../src/origem_de_treinamento.rs).

## Frente em curso

1. Levantamento ao vivo de capacidades parciais, não ensaiadas ou com lacunas em `pen1`, `pen2`, `pen3`, `pen4`, `ufrj` e `go` (`unb` em `NOT_RUN` — timeout de rede `000ERR`).
2. Ampliação de capacidades reais da CLI (envio com retorno programado, anexação externa além de PDF nato-digital, correções de paridade com o SEI real).
3. Validação ponta a ponta em treinamento e promoção/liberação para uso em produção.

## Resultados validados em treinamento (12/12/2026)

### 1. `ies unidade retornos` — tabela mensal somente "Para Devolver" (`GO 2026-11`)

- **Defeito observado**: em Goiás `2026-11`, `hdnAguardandoNroItens="0"` e `hdnDevolverNroItens="2"`; o SEI renderiza somente `<table summary="Tabela de processos para devolver">` dentro de `divAguardandoAreaTabela`, sem `divDevolverAreaTabela`. O leitor anterior exigia `reconhecidas == ["aguardando"]` e falhava com `ListaDeRetornosIncompleta`.
- **Correção**: [`extrair_retornos`](../../src/unidade_retornos.rs) aceita uma única tabela mensal (`aguardando` ou `devolver`) dentro de `divAguardandoAreaTabela`, conferindo o contador oculto da situação omitida quando presente (`"0"`).
- **Prova ao vivo após correção**: `ies --json unidade retornos --mes 2026-11` e `--mes 2026-12` **PASS 6/6** (`go` 2026-11: 2 itens; `go` 2026-12: 1; `pen1`..`pen4`: 4/1/2/1 e 0; `ufrj`: 0).

### 2. `ies processo enviar` — Retorno Programado (`--retorno-ate`, `--retorno-dias`, `--retorno-dias-uteis`)

- **Capacidade adicionada**: aceita `--retorno-ate DD/MM/AAAA` ou `--retorno-dias N` (`1..=999`) com `--retorno-dias-uteis` opcional, nas famílias SEI 4.0 (`rdoPrazo`, `txtPrazo`, `txtDias`, `chkSinDiasUteis`) e SEI 4.1/5.0 (`rdoPrazoRetornoProgramado`, `txtPrazoRetornoProgramado`, `txtDiasRetornoProgramado`, `chkSinDiasUteisRetornoProgramado`), falhando fechado antes do autocomplete caso os controles não sejam servidos.
- **Prova ao vivo (`--confirmar` + releitura independente em `ies unidade retornos --mes 2026-12`)**:
  - `pen1` (SEI 5.0.4, `TESTE` → `TESTE_1_1`): processo `043601/2026-54` com `--retorno-dias 5 --retorno-dias-uteis --manter-aberto --confirmar` → `confirmado=true`; relido em `unidade retornos` como `aguardando` com `data_programada: 18/12/2026`.
  - `ufrj` (SEI 4.1.5, `PR-P` → `ADCENTRAL`): processo `99079.901864/2026-41` com `--retorno-ate 21/12/2026 --manter-aberto --confirmar` → `confirmado=true`; relido em `unidade retornos` como `aguardando` com `data_programada: 21/12/2026`.
  - `go` (SEI 5.0.3, `CGE/GETEC-18153` → `CBM/GECONT-18149`): processo `202611867000207` com `--retorno-dias 3 --manter-aberto --confirmar` → `confirmado=true`; relido em `unidade retornos` como `aguardando` com `data_programada: 15/12/2026`.
  - Prévias (`pen2`, `pen3`, `pen4`): **PASS** em todas.

