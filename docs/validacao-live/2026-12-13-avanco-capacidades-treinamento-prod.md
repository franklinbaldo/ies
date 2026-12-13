---
type: SEIObservation
title: Avanço e validação ao vivo de capacidades do IES em treinamento para produção (13/12/2026)
description: Registro vivo de investigação, ampliação de capacidades, validação nas instalações públicas de treinamento e liberação para produção
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Ensaios realizados nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões privadas `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, confirmação única (`--confirmar`, sem retry automático) e releitura independente antes da liberação para produção. Nenhum cookie, senha, `infra_hash` ou URL assinada é registrado.

## Frentes de investigação e avanço

1. **Verificação de conectividade das instalações de treinamento** (`pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`, `unb`).
2. **Ampliação de capacidades cadastrais e operacionais** já iniciadas na CLI, alinhando paridade entre criação, alteração, duplicação e inclusão documental em lote com o SEI real observado:
   - `ies processo criar`: investigar e habilitar metadados cadastrais adicionais oferecidos no SEI (`--observacao` em `txaObservacoes`), com validação prévia, envio único e conferência independente na releitura pós-POST.
   - `ies processo alterar`: auditar proteções e combinações de campos no SEI real (como remoção seletiva em `arrAssuntosNegados` e combinações cadastrais suportadas pela tela).
   - `ies documento incluir` / `ies processo duplicar` / `ies unidade listar-lixeira`: auditar comportamento ao vivo em treinamento e ampliar capacidades suportadas pelas telas reais do SEI.
3. **Validação ponta a ponta nas instalações de treinamento e liberação para produção**:
   - Prévia, confirmação única (`--confirmar`), releitura independente e limpeza dos processos e itens descartáveis.
   - Atualização dos contratos, matrizes, anti-IES e testes de regressão.
