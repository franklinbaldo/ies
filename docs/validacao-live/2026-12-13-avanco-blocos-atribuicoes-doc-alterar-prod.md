---
type: SEIObservation
title: Avanço e validação ao vivo de blocos (--grupo/--para/filtros), unidade listar-atribuicoes, documento alterar (interessados/destinatários/assuntos/remetente) e documento enviar-email para produção (13/12/2026)
description: Registro vivo da investigação, implementação em IES/anti-IES/iesei e validação nas instalações públicas de treinamento alcançáveis para liberação em produção
---

# Avanço de capacidades do IES — 13/12/2026

Ensaios planejados e executados nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões efêmeras `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, confirmação única (`--confirmar`, sem retry automático), releitura independente e limpeza completa dos dados descartáveis antes da liberação em produção. Nenhuma credencial, cookie, `infra_hash` ou URL assinada é gravada no repositório.

## Frentes planejadas

1. **`ies bloco criar`, `ies bloco alterar` e `ies bloco listar`**:
   - `ies bloco criar`: suporte a `--grupo GRUPO` (`selGrupoBloco`) e `--para DESTINO` repetível (`selUnidades`/`hdnUnidades` em blocos de assinatura e reunião), com conferência na releitura.
   - `ies bloco alterar`: suporte a `--grupo GRUPO` (`selGrupoBloco`, incluindo limpeza), combinável com `--para`, `--retirar-para` e `--descricao` em um único `POST`.
   - `ies bloco listar`: filtros `--prioridade`, `--revisao` e `--comentario` (`chkSinPrioridade`, `chkSinRevisao`, `chkSinComentario` em `frmBlocoLista`).
2. **`ies unidade listar-atribuicoes`** (`procedimento_atribuicao_listar`):
   - Novo comando de leitura Web para listar os processos atribuídos na unidade ativa (`[--usuario USUARIO] [--pagina N | --todas]`), com suporte no `anti-ies`/`iesei`, reúso pelo índice e disponibilidade direta em produção.
3. **`ies documento alterar` e `ies documento --com-propriedades`**:
   - Suporte a `--interessado`, `--retirar-interessado`, `--destinatario`, `--retirar-destinatario`, `--assunto`, `--retirar-assunto` e `--remetente`, além da projeção desses campos em `ies documento --com-propriedades`.
4. **`ies documento enviar-email` sem exigir `--processo` obrigatório**:
   - Resolução automática do processo pela árvore quando `--processo` é omitido, mantendo compatibilidade com `--processo NUP`.

## Conectividade inicial das instalações (13/12/2026)

- `pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`: acessíveis (`HTTP 301` na raiz `/sei`; `pen1`, `ufrj` e `go` já validados com `ies login` `rc=0`).
- `unb`: `NOT_RUN` (timeout de conexão HTTPS externa).
