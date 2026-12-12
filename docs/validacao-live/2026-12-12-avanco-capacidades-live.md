---
type: SEIObservation
title: Avanço e validação ao vivo de capacidades do IES em treinamento (12/12/2026)
description: Registro vivo da investigação, implementação e validação ao vivo nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb conforme disponibilidade) para liberar capacidades para produção
---

# Avanço de capacidades do IES — treinamento para produção (12/12/2026)

Ensaios realizados nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões descartáveis `0700`/`0600` fora do repositório, prévia explícita antes de cada escrita, confirmação única (`--confirmar`) sem retry automático e releitura independente do efeito.

## Conectividade inicial

- `pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`: acessíveis (`HTTP 302` na raiz `/sei/`).
- `unb` (`https://sei.treinamento.unb.br/sei`): timeout de conexão HTTPS (`000ERR`, `NOT_RUN`).

## Frentes de avanço

1. **`ies documento criar --nivel restrito --hipotese-legal ID#NOME`**: habilitar criação de documento interno com nível de acesso restrito e resolução da hipótese legal no cadastro (`frmDocumentoCadastro`), validando nas instalações de treinamento e promovendo para uso em produção.
2. **`ies processo juntar --acesso restrito --hipotese-legal ID#NOME`** (e `ies documento incluir-externo`): habilitar juntada de documento externo com nível de acesso restrito e resolução de hipótese legal.
3. **`ies documento criar-relacionada`**: investigar existência de documento publicado com `publicacao_gerar_relacionada` nas instalações de treinamento acessíveis (`pen1..pen4`, `ufrj`, `go`) para validar prévia, confirmação única, releitura e promover `Escrita::DocumentoCriarRelacionada` em [src/origem_de_treinamento.rs](../../src/origem_de_treinamento.rs).
4. **Outras capacidades parciais ou pendentes**: auditar e ensaiar ao vivo `ies processo exportar` (PDF/ZIP e `--documentos`), `ies processo marcar` (`--marcador` e `--retirar`), `ies documento cancelar`, `ies unidade listar-lixeira`, `ies unidade sobrestados`, corrigindo divergências observadas no SEI real.
