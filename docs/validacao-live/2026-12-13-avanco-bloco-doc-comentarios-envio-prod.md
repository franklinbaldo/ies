---
type: SEIObservation
title: Avanço de capacidades do IES — bloco alterar múltiplo, documento comentarios paginado, processo enviar multi-grupo e documento criar --copia-editavel (13/12/2026)
description: Plano de avanço e registro vivo de validação nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb conforme disponibilidade) para uso em produção
---

# Avanço de capacidades do IES — 13/12/2026

Ensaios planejados nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões efêmeras `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, confirmação única (`--confirmar`, sem retry automático) e releitura independente antes da liberação/confirmação em produção.

## Frentes planejadas

1. **`ies bloco alterar` com múltiplos destinos (`--para` e `--retirar-para` repetíveis)**:
   - Permitir acrescentar e retirar múltiplas unidades de destino em uma única prévia e único `POST`, além de revisar `--grupo` em `bloco criar`/`alterar` conforme comportamento observado em `frmBlocoCadastro`.
2. **`ies documento comentarios NUMERO [--pagina N | --todas]`**:
   - Paginação Infra na leitura de comentários documentais (em paridade com `ies processo comentarios`) e suporte à releitura de listas paginadas em `ies documento comentar`, com simulação correspondente no `anti-ies`.
3. **`ies processo enviar` com múltiplos grupos (`--grupo` repetível, opcionalmente com `--para`)**:
   - Permitir informar múltiplos `--grupo ID` na mesma tramitação, unindo e deduplicando os membros com eventuais `--para` explícitos em um único `POST`.
4. **`ies documento criar --copia-editavel <PASTA>`**:
   - Permitir escolher o diretório de gravação da cópia editável HTML após `--confirmar` (em paridade com `ies documento criar-relacionada`).

## Estado inicial de validação ao vivo

A executar após implementação e aprovação dos testes locais com `anti-ies`.
