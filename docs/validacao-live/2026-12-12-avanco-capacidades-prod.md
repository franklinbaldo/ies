---
type: SEIObservation
title: Avanço e validação ao vivo de capacidades do IES em treinamento para produção (12/12/2026 — rodada 2)
description: Registro vivo de investigação, correções, ensaios nas instalações públicas de treinamento e liberação para produção
---

# Avanço de capacidades do IES — treinamento para produção (12/12/2026)

Ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões privadas `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, no máximo um envio mutador com `--confirmar` (sem retry automático) e releitura independente antes da liberação para produção em [src/origem_de_treinamento.rs](../../src/origem_de_treinamento.rs).

## Frente de trabalho

1. **`ies documento criar-relacionada`** (`Escrita::DocumentoCriarRelacionada`):
   - Investigar documentos já publicados nas instalações acessíveis (`pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`) que ofereçam `publicacao_gerar_relacionada`.
   - Testar prévia, `--confirmar`, releitura independente e limpeza; corrigir eventuais divergências no SEI 4.1.5 / 5.0.x; promover para produção se validada ao vivo.
2. **Nível `sigiloso` e opções cadastrais avançadas**:
   - Verificar nas telas reais das instalações de treinamento o suporte a `optSigiloso`, `selGrauSigilo`, `selHipoteseLegal`, bem como campos cadastrais em `documento alterar` / `documento criar` / `documento incluir-externo`.
3. **Validação ao vivo de buscas avançadas e capacidades pendentes**:
   - Exercitar ao vivo filtros avançados (`processo buscar`, `documento buscar`), lotes (`documento incluir-externo --arquivo ...`), Base de Conhecimento (`#344`), leitura pública (`#865`) e demais operações com `NOT_RUN` ou lacunas observáveis nas instalações de treinamento.
4. **Higiene e promoções**:
   - Atualizar contratos, matrizes, testes no anti-IES e `src/origem_de_treinamento.rs` conforme os ensaios comprovados.
