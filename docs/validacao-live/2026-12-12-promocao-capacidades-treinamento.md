---
type: SEIObservation
title: Validação ao vivo e promoção de processo alterar nas instalações de treinamento (12/12/2026)
description: Registro vivo da validação nas instalações públicas de treinamento (pen1, pen2, pen3, pen4, ufrj, go; unb NOT_RUN por timeout de rede) para promover ies processo alterar para produção
---

# Validação ao vivo — promoção de `ies processo alterar` (12/12/2026)

Registro vivo dos ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), em sessões privadas `0700` com arquivos `0600` fora do repositório: prévia explícita antes de cada escrita, no máximo um envio mutador com `--confirmar` (sem retry automático) e releitura independente antes de liberar para produção em [src/origem_de_treinamento.rs](../../src/origem_de_treinamento.rs). Nenhum cookie, URL assinada, `infra_hash` ou credencial é gravado ou publicado.

## Status inicial

- `unb` (`https://sei.treinamento.unb.br/sei`): inacessível nesta rede no levantamento inicial (`000ERR`, timeout HTTPS; `NOT_RUN`).
- `pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`: acessíveis (`HTTP 302` na raiz `/sei`).

## 1. `ies processo alterar` (Promovida para produção: `Escrita::ProcessoAlterar`)

Correções identificadas na validação ao vivo:
- [interessados.rs](../../src/processo_criar/interessados.rs): `.trim()` na leitura da linha de declaração `objAutoCompletarInteressadoRI1225` para suportar indentação em `procedimento_alterar`.
- [alteracao_recarga.rs](../../src/propriedades_processo/alteracao_recarga.rs): `recarregado_compativel` preserva assuntos anteriores enquanto aceita novos assuntos sugeridos pelo tipo alvo no reload (`hdnFlagProcedimentoCadastro=1`).
- [alteracao.rs](../../src/propriedades_processo/alteracao.rs): removida a recusa de perfil sintético quando `observacoes`, `interessados` ou nível `restrito` estão preenchidos no PEN3 ou nas instalações promovidas.

Matriz observada em processos descartáveis (criação, prévia, `--confirmar`, releitura independente e limpeza integral sem resíduo via `ies processo excluir`):

| Operação | pen1 | pen2 | pen3 | pen4 | ufrj | go | unb |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `--especificacao` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `--observacao` e `--observacao ""` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `--especificacao --observacao` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `--incluir-assunto` e `--retirar-assunto` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `--incluir-interessado` e `--retirar-interessado` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `--nivel restrito --hipotese-legal` e `--nivel publico` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `--especificacao` em processo restrito | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `--tipo` e `--tipo --especificacao` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
