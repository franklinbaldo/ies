---
type: SEIObservation
title: Avanço de capacidades do IES em treinamento para produção (13/12/2026 — frentes complementares)
description: Registro vivo da investigação, ampliação de capacidades da CLI, testes E2E no anti-IES e validação ao vivo nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb conforme disponibilidade) para uso em produção
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões efêmeras `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, confirmação única (`--confirmar`, sem retry automático) e releitura independente do efeito antes de liberar ou confirmar uso em produção. Nenhum cookie, senha, `infra_hash` ou URL assinada é registrado no repositório.

## Conectividade inicial das instalações

- `pen1` (`https://sei.orgao1.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen2` (`https://sei.orgao2.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen3` (`https://sei.orgao3.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen4` (`https://sei.orgao4.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `ufrj` (`https://teste.sei.tic.ufrj.br/sei`): acessível (`HTTP 301`).
- `go` (`https://seitreinamento.go.gov.br/sei`): acessível (`HTTP 301`).
- `unb` (`https://sei.treinamento.unb.br/sei`): `NOT_RUN` (timeout externo de conexão HTTPS).

## Frentes entregues e validadas ao vivo (binário do commit `ad851f9`)

1. **`ies grupo-email alterar` parcial** ([contrato](../../contracts/cli/grupo-email-alterar.md)):
   - Suporta `--nome`, `--descricao`, `--membro`, `--adicionar` e `--remover`, preservando os campos omitidos a partir do `GET grupo_email_alterar`, recusando no-op/duplicidade/ausência antes de qualquer `POST` e validando membros de forma independente da ordem (observou-se que o SEI real devolve membros ordenados de forma decrescente após atualização).
   - Ciclo completo ao vivo (`criar --confirmar` -> prévia/confirmação de `--nome`, `--descricao`, `--adicionar`, `--remover` -> recusa local de no-op -> releitura independente com `obter` -> `excluir --confirmar` com código de retorno `0`):
     - `pen1`: PASS (`id=13`, limpeza `0`)
     - `pen2`: PASS (`id=5`, limpeza `0`)
     - `pen3`: PASS (`id=7`, limpeza `0`)
     - `pen4`: PASS (`id=5`, limpeza `0`)
     - `ufrj`: PASS (`id=18`, limpeza `0`)
     - `go`: PASS (`id=2238`, limpeza `0`)
     - `unb`: `NOT_RUN` (`000ERR`)

2. **`ies texto-padrao alterar` parcial** ([contrato](../../contracts/cli/texto-padrao-alterar.md)):
   - Suporta `--nome`, `--descricao` e `--conteudo-arquivo` opcionais (ao menos um), preservando os campos omitidos lidos por `detalhe::ler_campos` no formulário e recusando no-op antes do `POST`.
   - Ciclo completo ao vivo (`criar --confirmar` -> prévia/confirmação de `--nome`, `--descricao`, `--conteudo-arquivo` -> recusa local de no-op -> releitura independente com `obter` -> `excluir --confirmar` com código de retorno `0`):
     - `pen1`: PASS (`id=17`, limpeza `0`)
     - `pen2`: PASS (`id=9`, limpeza `0`)
     - `pen3`: PASS (`id=15`, limpeza `0`)
     - `pen4`: PASS (`id=14`, limpeza `0`)
     - `ufrj`: PASS (`id=170`, limpeza `0`)
     - `go`: PASS (`id=100520`, limpeza `0`)
     - `unb`: `NOT_RUN` (`000ERR`)

3. **`ies unidade recebidos|gerados|sobrestados --todas`** ([resumida](../../contracts/cli/unidade-recebidos-gerados.md) · [sobrestados](../../contracts/cli/unidade-sobrestados.md)):
   - Percorre da página 1 até a última, conferindo continuidade de faixa (`faixa_observada: 1..total`), igualdade com `total_declarado` e unicidade de IDs e NUPs.
   - Observação operacional: como o `--todas` avança a paginação da visão resumida até a última página na sessão PHP do servidor, um comando subsequente que espere itens recém-criados na página 1 da caixa (como `documento incluir`) deve retornar à página 1 (`ies unidade gerados --pagina 1`) caso a caixa possua mais de uma página.
   - Leituras ao vivo:
     - `pen1`: `recebidos=147 (1..147)`, `gerados=264 (1..264)`, `sobrestados=1 (1..1)` — PASS
     - `pen2`: `recebidos=499 (1..499)`, `gerados=219 (1..219)`, `sobrestados=3 (1..3)` — PASS
     - `pen3`: `recebidos=172 (1..172)`, `gerados=146 (1..146)`, `sobrestados=1 (1..1)` — PASS
     - `pen4`: `recebidos=160 (1..160)`, `gerados=118 (1..118)`, `sobrestados=0` — PASS
     - `ufrj`: `recebidos=4 (1..4)`, `gerados=30 (1..30)`, `sobrestados=0` — PASS
     - `go`: `sobrestados=2 (1..2)` — PASS (com espaçamento contra WAF para escritas e consulta de caixa)
     - `unb`: `NOT_RUN` (`000ERR`)

4. **`ies documento incluir` em lote e sonda `frmDocumentoGeracaoMultiplo`** ([contrato](../../contracts/cli/documento-incluir.md)):
   - A sonda real em `pen1` (`procedimento_controlar` -> `documento_gerar_multiplo`) confirmou que `frmDocumentoGeracaoMultiplo` oferece somente `rdoTextoInicial` com opções `D` (`--modelo`) e `T` (`--texto-padrao`), `rdoNivelAcesso`, `selHipoteseLegal` e `selBloco`; não há opção de documento em branco (`N`) nem campos de descrição/número/observações no lote.
   - Execução ao vivo em lote com dois processos descartáveis e `--texto-padrao` descartável (`--tipo Despacho --nivel publico`, prévia -> `--confirmar` -> releitura independente via `ies processo <NUP> --json` -> `processo concluir --confirmar` x2 e `texto-padrao excluir --confirmar`):
     - `pen1`: PASS (`043696/2026-14` e `043697/2026-51`, `estado=confirmado`, limpeza `proc:0, proc:0, tp:0`)
     - `pen3`: PASS (`98390.000159/2026-20` e `98390.000160/2026-54`, `estado=confirmado`, limpeza `proc:0, proc:0, tp:0`)

## Liberação em produção

- Verificado em [`src/origem_de_treinamento.rs`](../../src/origem_de_treinamento.rs): `Escrita::aprovada_em_treinamento()` retorna `true` para todas as escritas promovidas (`GrupoEmailAlterar`, `TextoPadraoAlterar`, `DocumentoIncluir` e demais variantes), permitindo aos usuários executá-las diretamente em instalações de produção sem travas de origem.
