---
type: SEIObservation
title: Validação ao vivo e promoção de capacidades pendentes nas instalações de treinamento (12/12/2026)
description: Plano e registro vivo da validação nas instalações públicas de treinamento (pen1, pen2, pen3, pen4, ufrj, go; unb conforme disponibilidade de rede) para promover marcadores, ciclo de blocos, processo alterar, grupo-envio e documento criar com texto padrão ou modelo
---

# Validação ao vivo — avanço e promoção de capacidades (12/12/2026)

Registro vivo dos ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), em sessões privadas `0700` com arquivos `0600` fora do repositório: prévia explícita antes de cada escrita, no máximo um envio mutador com `--confirmar` (sem retry automático) e releitura independente antes de liberar para produção em [src/origem_de_treinamento.rs](../../src/origem_de_treinamento.rs). Nenhum cookie, URL assinada, `infra_hash` ou credencial é gravado ou publicado.

## Alvos em investigação

1. **Marcadores da unidade (`ies marcador criar|alterar|desativar|reativar|excluir`)**: atualmente restritos a `https://sei.test/sei`; validar o ciclo completo com limpeza sem resíduo.
2. **Ciclo de blocos de assinatura (`ies bloco disponibilizar|cancelar-disponibilizacao|concluir|reabrir|excluir|devolver`)**: atualmente restritos a `https://sei.test/sei`; validar criação, inclusão, disponibilização/cancelamento, conclusão/reabertura e exclusão.
3. **Alteração cadastral de processo (`ies processo alterar`)**: atualmente restrita a `https://sei.test/sei` (e inclusão/retirada de assunto no `pen3`); validar especificação, observação, interessados, assuntos, nível/hipótese e tipo em processos descartáveis.
4. **Alteração e exclusão de grupos de envio (`ies grupo-envio alterar|excluir`)**: atualmente restritas a `https://sei.test/sei`.
5. **Documento com texto padrão ou modelo (`ies documento criar --texto-padrao|--modelo`)**: atualmente restritos ao treinamento na prévia e indisponíveis na confirmação.

## Status inicial

- `unb` (`https://sei.treinamento.unb.br/sei`): inacessível nesta rede no levantamento inicial (`000ERR`, timeout HTTPS).
- `pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`: acessíveis (`HTTP 302` na raiz `/sei`).
- Ensaios do binário `ies` nas instalações: em preparação.
