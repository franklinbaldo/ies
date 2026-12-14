---
type: SEIObservation
title: Avanço de participantes/assuntos na criação de documentos, inclusão externa e validação ao vivo de anexação de processos para produção (14/12/2026)
description: Plano e registro vivo da implementação em IES/anti-IES e validação nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb NOT_RUN se inacessível) para documento criar/criar-relacionada, documento incluir-externo/processo juntar e processo anexar em produção
---

# Avanço de capacidades do IES — treinamento para produção (14/12/2026)

Ensaios planejados e executados nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões privadas `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, no máximo um envio mutador por `--confirmar` (sem retry automático), releitura independente e limpeza dos dados descartáveis. Nenhuma credencial, cookie, `infra_hash` ou URL assinada é gravada no repositório.

## Frentes planejadas

1. **Participantes e assuntos na criação de documentos internos (`ies documento criar` e `ies documento criar-relacionada`)**:
   - Suporte a `--interessado CONTATO`, `--destinatario CONTATO` e `--assunto ASSUNTO` (repetíveis) na prévia e confirmação em `frmDocumentoCadastro`, com validação por visibilidade/autocomplete (`divInteressados`, `divDestinatarios`, `divAssuntos`), preservação de valores padrão via `valor_da_lupa` e conferência posterior via `--com-propriedades`.
2. **Remetente, interessados e assuntos na inclusão de documentos externos (`ies documento incluir-externo` e `ies processo juntar`)**:
   - Suporte a `--remetente CONTATO`, `--interessado CONTATO` e `--assunto ASSUNTO` em `documento_receber`, validados em `--consultar-sei`/prévia e gravados em `--confirmar`, com conferência via `--com-propriedades`.
3. **Validação ao vivo de `ies processo anexar` e ajustes necessários**:
   - Ensaio completo (prévia, `--confirmar`, releitura da lista/árvore e limpeza) nas instalações públicas de treinamento para comprovar e ajustar o comportamento real em SEI 4 e SEI 5, mantendo liberação para produção em `src/origem_de_treinamento.rs`.

## Conectividade e ensaios

- A registrar após a execução nas instalações públicas de treinamento (`pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`, `unb`).
