---
type: SEIObservation
title: Avanço de capacidades do IES nas instalações de treinamento e promoção para produção (12/12/2026)
description: Plano e registro vivo dos ensaios nas instalações públicas de treinamento (pen1, pen2, pen3, pen4, ufrj, go; unb em NOT_RUN por timeout de rede) para habilitar e promover capacidades ainda restritas
---

# Validação ao vivo — avanço de capacidades do IES (12/12/2026)

Ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões `0700` e arquivos `0600` fora do repositório: prévia explícita antes de cada escrita, no máximo um envio mutador por `--confirmar` (sem retry automático) e releitura independente antes da promoção em [src/origem_de_treinamento.rs](../../src/origem_de_treinamento.rs). Nenhum cookie, URL assinada, `infra_hash` ou senha é gravado ou publicado.

## Conectividade inicial das instalações

- `pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`: acessíveis (`HTTP 302` na raiz `/sei`).
- `unb` (`https://sei.treinamento.unb.br/sei`): **`NOT_RUN`** (timeout de conexão HTTPS externo ao IES).

## Capacidades em andamento

1. **`ies grupo-envio alterar` e `ies grupo-envio excluir`**: remover a trava exclusiva de `https://sei.test/sei` e adaptar ao formulário real (`frmGrupoCadastro`) observado nas cassettes e nas instalações de treinamento.
2. **`ies marcador criar|alterar|desativar|reativar|excluir` e `ies marcador listar-processos`**: remover a trava exclusiva de `https://sei.test/sei` (e de `go` em `listar-processos`), validar o ciclo completo com limpeza sem resíduo e promover para produção.
3. **`ies bloco disponibilizar|cancelar-disponibilizacao|concluir|reabrir|excluir|devolver`**: alinhar ações reais do controlador (`bloco_disponibilizar`, `bloco_cancelar_disponibilizacao`, `bloco_concluir`, `bloco_reabrir`, `bloco_excluir`, `bloco_devolver`) e validar o ciclo nas instalações de treinamento.
4. **`ies documento criar --texto-padrao` / `--modelo` e `ies documento criar-relacionada`**: avaliar e validar confirmação de criação com texto inicial e criação relacionada em documento publicado.
