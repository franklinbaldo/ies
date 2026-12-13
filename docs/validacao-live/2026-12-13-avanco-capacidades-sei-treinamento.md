---
type: SEIObservation
title: Avanço e validação ao vivo de capacidades do IES em treinamento para produção (13/12/2026 — frente 2)
description: Investigação, implementação, testes sintéticos/anti-IES e validação ao vivo nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb conforme disponibilidade) para ampliar capacidades da CLI e liberar para produção
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Ensaios conduzidos nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões privadas `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, no máximo uma confirmação mutadora (`--confirmar`, sem retry automático) e releitura independente antes da liberação para produção. Nenhum cookie, senha, `infra_hash` ou URL assinada é registrado.

## Escopo inicial de investigação

1. **`ies processo anexar --confirmar`**: validação ao vivo completa (além da prévia) nas instalações de treinamento (`pen1..pen4`, `ufrj`, `go`), investigação de compatibilidade SEI 4/5 e correção de eventuais divergências.
2. **`ies processo alterar`** em processos elevados a `restrito` por documento restrito (`hdnStaNivelAcessoGlobal="1"` / sem hipótese explícita no cadastro do processo, caso observado em `go`) e demais lacunas cadastrais observadas ao vivo.
3. **`ies documento alterar`** (`--numero`, metadados cadastrais adicionais oferecidos em `frmDocumentoCadastro`) e **`ies documento assinar`** (múltiplas assinaturas / co-assinatura em documento já assinado por outro usuário ou pela sessão).
4. **Demais lacunas observadas nas instalações de treinamento**: levantar no SEI real o que ainda recusa ou falta nos comandos existentes (processos, documentos, unidade, pesquisa) para ampliar capacidades reais e liberar uso em produção.
