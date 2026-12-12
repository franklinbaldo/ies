---
type: SEIObservation
title: Avanço e validação ao vivo de capacidades pendentes nas instalações de treinamento (12/12/2026)
description: Registro vivo da investigação e validação das capacidades ainda restritas ao treinamento ou parciais (documento criar-relacionada, bloco listar --pagina, documento salvar, documento cancelar, entre outras) em pen1, pen2, pen3, pen4, ufrj e go
---

# Avanço e validação ao vivo — capacidades pendentes (12/12/2026)

Este registro acompanha os ensaios em andamento nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões privadas `0700` / `0600` fora do repositório, com prévia explícita antes de cada escrita, no máximo um envio mutador por `--confirmar` (sem retry automático) e releitura independente do efeito.

## Conectividade inicial

- `pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`: acessíveis (`HTTP 301`).
- `unb` (`https://sei.treinamento.unb.br/sei`): timeout de conexão externa (`000ERR`, `NOT_RUN`).

## Frente de investigação e validação

1. **`ies documento criar-relacionada`** (`Escrita::DocumentoCriarRelacionada`): única escrita em `src/origem_de_treinamento.rs` ainda com `aprovada_em_treinamento() == false`. Investigar documentos efetivamente publicados nas 6 instalações acessíveis para executar prévia, confirmação `--confirmar` e releitura antes de promover para produção.
2. **`ies bloco listar --pagina N`**: atualmente limitado a `--tipo interno --pagina 2`. Avaliar paginação real em `assinatura`, `interno` e `reuniao` e páginas `>= 2` nas instalações de treinamento com múltiplas páginas (ex.: `go`, `ufrj`) para liberar navegação completa.
3. **`ies documento salvar --confirmar`** e **`--vincular-referencias`**: verificar paridade do editor nativo/CKEditor 5 e vinculação de referências nas instalações reais (SEI 4.1.5 e 5.0.x).
4. **Demais capacidades com validação ao vivo pendente (`NOT_RUN`)**: `ies documento cancelar`, `ies processo exportar`, `ies unidade listar-lixeira`, `ies unidade acervo`, `ies base-conhecimento buscar`, `ies processo sobrestar`/`retomar`, `ies processo ciente`, `ies documento ciente`, verificando eventual regressão ou lacuna no SEI real.
