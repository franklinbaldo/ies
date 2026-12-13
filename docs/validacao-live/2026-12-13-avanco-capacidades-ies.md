---
type: SEIObservation
title: Avanço e validação ao vivo de capacidades do IES em treinamento para produção (13/12/2026)
description: Registro vivo da investigação, ampliação de capacidades, validação nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb NOT_RUN por timeout de rede) e liberação para produção
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões privadas `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, confirmação única (`--confirmar`, sem retry automático) e releitura independente do efeito antes de liberar uso em produção. Nenhum cookie, senha, `infra_hash` ou URL assinada é registrado no repositório.

## Conectividade inicial das instalações

- `pen1` (`https://sei.orgao1.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen2` (`https://sei.orgao2.tramita.processoeletronico.gov.br/sei`): acessível.
- `pen3` (`https://sei.orgao3.tramita.processoeletronico.gov.br/sei`): acessível.
- `pen4` (`https://sei.orgao4.tramita.processoeletronico.gov.br/sei`): acessível.
- `ufrj` (`https://teste.sei.tic.ufrj.br/sei`): acessível (`HTTP 301`).
- `go` (`https://seitreinamento.go.gov.br/sei`): acessível (`HTTP 301`).
- `unb` (`https://sei.treinamento.unb.br/sei`): `NOT_RUN` (timeout externo de conexão HTTPS).

## Frente 1: `ies grupo-contato criar` e `ies grupo-contato alterar` com múltiplos membros e edição parcial

- **Lacuna corrigida**: na `main`, `ies grupo-contato criar` aceitava apenas 1 `--contato`, enquanto `ies grupo-contato alterar` exigia `--descricao` + `--contato` (singular), recusava qualquer grupo real com número de membros diferente de 1 (como o grupo real `1 | proad` no PEN1 com 4 contatos), e não suportava renomear (`--nome`) nem edição incremental (`--adicionar`, `--remover`).
- **Avanço entregue**:
  - `ies grupo-contato criar`: `--contato` agora é repetível sem duplicatas (`valor_da_lupa` com separadores `±`/`¥` e validação por conjunto na releitura).
  - `ies grupo-contato alterar`: aceita grupos com 1 ou mais contatos e suporta `--nome`, `--descricao`, `--contato` (repetível, substituição completa), `--adicionar` (repetível) e `--remover` (repetível por nome ou ID), preservando ao menos um contato, sem chamadas AJAX quando não há contatos novos a resolver.
  - Liberação em produção: `Escrita::GrupoContatoCriar` e `Escrita::GrupoContatoAlterar` já habilitadas em `src/origem_de_treinamento.rs` (`aprovada_em_treinamento() == true`) e comprovadas nas instalações reais.

### Evidência ao vivo (prévia → `--confirmar` único → `grupo-contato obter` → `grupo-contato excluir`)

| Instalação | Unidade | Grupo criado / alterado | Prévia → Confirmação (`criar` 2 contatos) | Prévia → Confirmação (`alterar --nome`) | Prévia → Confirmação (`--remover` + `--adicionar`) | Limpeza (`excluir`) |
| --- | --- | --- | --- | --- | --- | --- |
| `pen1` | `TESTE` | ID `4` (`Ensaio Multi 1213` → `Ensaio Renom 1213`) | OK (`4` → `7` reqs) | OK | OK (`4` → `7` reqs) | OK (`3` reqs) |
| `pen2` | `TESTE` | ID `4` (`Ensaio Multi 1213` → `Ensaio Renom 1213`) | OK (`4` → `7` reqs) | OK (`3` → `6` reqs) | OK (`4` → `7` reqs) | OK (`3` reqs) |
| `pen3` | `TESTE` | ID `8` (`Ensaio Multi 1213` → `Ensaio Renom 1213`) | OK (`4` → `7` reqs) | OK (`3` → `6` reqs) | OK (`4` → `7` reqs) | OK (`3` reqs) |
| `pen4` | `TESTE` | ID `5` (`Ensaio Multi 1213` → `Ensaio Renom 1213`) | OK (`4` → `7` reqs) | OK (`3` → `6` reqs) | OK (`4` → `7` reqs) | OK (`3` reqs) |
| `ufrj` | `PR-P` | ID `6` (`Ensaio Multi 1213` → `Ensaio Renom 1213`) | OK (`4` → `7` reqs) | OK (`3` → `6` reqs) | OK (`4` → `7` reqs) | OK (`3` reqs) |
| `go` | `CGE/GETEC-18153` | — | `MenuNaoOferecido` (menu de Grupos de Contatos não publicado no GO) | — | — | — |
| `unb` | — | — | `NOT_RUN` (timeout externo HTTPS) | — | — | — |

## Frente 2: `ies bloco N --tipo assinatura|interno|reuniao` e `ies unidade sobrestados [--pagina N]`

- **Avanços entregues**:
  - `ies bloco <NUMERO> [--tipo assinatura|interno|reuniao]` (`src/cli_bloco.rs`, `src/bloco_cli.rs`, `src/bloco_cli/resolucao.rs`): permite consultar diretamente o detalhe de um bloco pelo tipo, evitando varrer as demais listas (`3 → 2 GETs` com lista no índice, validado também em `src/bloco_cli/tests_reuso.rs`).
  - `ies unidade sobrestados [--pagina N]` (`src/unidade_sobrestados.rs`, `src/unidade_sobrestados/web.rs`): suporta paginação 1-based (`hdnInfraPaginaAtual`, `selInfraPaginacaoSuperior`/`Inferior` e `lnkInfraProximaPagina*`, mantendo recusa fechada com `PaginaNaoOferecida` quando página `N > 1` não é oferecida).
  - Liberação em produção: comandos de leitura e operações de bloco (`BlocoCriar`, `BlocoExcluir`) habilitados em produção (`src/origem_de_treinamento.rs` sem bloqueios artificiais).

### Evidência ao vivo de `bloco <N> --tipo interno`, `unidade sobrestados`, `listar-lixeira` e `listar-prazos`

| Instalação | Unidade | `unidade sobrestados` (p1) | `unidade sobrestados --pagina 2` | `bloco criar --tipo interno` → `bloco <N> --tipo interno` | Limpeza (`bloco excluir`) | `unidade listar-lixeira` | `unidade listar-prazos` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `pen1` | `TESTE` | OK (`1` item, `1` req) | `PaginaNaoOferecida` | `116` (`2` GETs) | OK | OK (`43` itens) | OK (`4` prazos) |
| `pen2` | `TESTE` | OK (`3` itens, `1` req) | `PaginaNaoOferecida` | `27` (`2` GETs) | OK | OK (`23` itens) | OK (`0` prazos) |
| `pen3` | `TESTE` | OK (`1` item, `1` req) | `PaginaNaoOferecida` | `37` (`2` GETs) | OK | OK (`21` itens) | OK (`0` prazos) |
| `pen4` | `TESTE` | OK (`0` itens, `1` req) | `PaginaNaoOferecida` | `29` (`2` GETs) | OK | OK (`21` itens) | OK (`0` prazos) |
| `ufrj` | `PR-P` | OK (`0` itens, `1` req) | `PaginaNaoOferecida` | `529` (`2` GETs) | OK | `LixeiraNaoOferecida` | OK (`1` prazo) |
| `go` | `CGE/GETEC-18153` | OK (`2` itens, `1` req) | `PaginaNaoOferecida` | `275435` (`2` GETs) | OK | OK (`31` itens) | OK (`2` prazos) |
| `unb` | — | `NOT_RUN` | `NOT_RUN` | `NOT_RUN` | — | `NOT_RUN` | `NOT_RUN` |

## Frente 3: Validação ao vivo de `ies processo atribuir` (prévia, `--confirmar`, releitura independente e `--remover`)

Ciclo completo em processos descartáveis (`processo criar` → `atribuir` prévia → `atribuir --confirmar` → `ies processo NUP` confirmando `aberto_em[].atribuido_a` → `atribuir --remover --confirmar` → `processo concluir --confirmar`):

| Instalação | Processo descartável | Usuário atribuído | `atribuir` prévia → `--confirmar` | Releitura (`aberto_em.atribuido_a`) | `--remover --confirmar` → `concluir` |
| --- | --- | --- | --- | --- | --- |
| `pen1` | `043675/2026-91` | `ORGAO1` | OK (`3` → `5` reqs) | Confirmado (`ORGAO1`) | OK (`5` reqs) → OK (`5` reqs) |
| `pen2` | `98290.000204/2026-74` | `ORGAO2` | OK (`3` → `5` reqs) | Confirmado (`ORGAO2`) | OK (`5` reqs) → OK |
| `pen3` | `98390.000152/2026-16` | `ORGAO3` | OK (`3` → `5` reqs) | Confirmado (`ORGAO3`) | OK (`5` reqs) → OK |
| `pen4` | `98490.000173/2026-03` | `ORGAO4` | OK (`3` → `5` reqs) | Confirmado (`ORGAO4`) | OK (`5` reqs) → OK |
| `ufrj` | `99079.901891/2026-14` | `admunid` | OK (`3` → `5` reqs) | Confirmado (`admunid`) | OK (`5` reqs) → OK |
| `go` | `202611867000239` | `aluno05` | OK (`3` → `5` reqs) | Confirmado (`aluno05`) | OK (`5` reqs) → OK |
| `unb` | — | — | `NOT_RUN` | — | — |

## Liberação em produção

- Verificado em `src/origem_de_treinamento.rs`: todas as variantes de `Escrita` possuem `aprovada_em_treinamento() == true` (nenhum bloqueio artificial remanescente para uso em produção).
