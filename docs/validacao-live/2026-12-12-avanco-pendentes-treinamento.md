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

## Achados e avanços implementados

### 1. `ies bloco listar --tipo <assinatura|interno|reuniao> --pagina <N>`

- **Causa raiz corrigida no código real (`src/bloco_cli/paginacao.rs`, `src/bloco_cli.rs`)**:
  1. Ao paginar `frmBlocoLista` com `hdnFlagBlocos=1`, a omissão dos filtros e caixas marcadas (`chkSinEstadoGerado`, `chkSinEstadoDisponibilizado`, `chkSinEstadoRecebido`, `chkSinEstadoRetornado`, `chkSinEstadoConcluido`, `txtPalavrasPesquisaBloco`, `selGrupoBloco`, `selUnidadeGeradora`) fazia o SEI desmarcar os estados na sessão PHP, levando a `FaixaDeBlocosIncoerente` ou lista vazia.
  2. Listas reais com **2 páginas** (ex.: `go` `SEAD/CDE-09516`, `bloco_reuniao_listar`, `67` blocos — `1 a 50` / `51 a 67`) não publicam `<select name="selInfraPaginacaoSuperior">`, apenas setas `infraAcaoPaginar('+'|'-', ..., 'Infra', null)` junto de `hdnInfraPaginaAtual`.
- **Correção entregue**: `ler_pagina_solicitada` agora atende os três tipos (`assinatura`, `interno`, `reuniao`) e qualquer página `N >= 1`, preserva os filtros e checkboxes ativos de `frmBlocoLista`, reutiliza a resposta inicial quando já está na página pedida (inclusive mantendo a sessão lembrada), alterna entre os seletores `selInfraPaginacao*` (listas com 3+ páginas) e as setas `infraAcaoPaginar` (listas com 2 páginas), e recusa páginas fora da oferta com `PaginaDeBlocosNaoOferecida` antes do POST.
- **Evidência ao vivo em `go` (`SEAD/CDE-09516`, unidade restaurada para `CGE/GETEC-18153` após o ensaio)**:
  - `--tipo assinatura --pagina 2`: `PASS` (`51..100` de `3055`, `50` itens, `2 req`).
  - `--tipo assinatura --pagina 3`: `PASS` (`101..150` de `3055`, `50` itens, `2 req`).
  - `--tipo assinatura --pagina 1`: `PASS` (`1..50` de `3055`, `50` itens, `2 req`, retorno após página 3 preservando todos os estados).
  - `--tipo interno --pagina 2`: `PASS` (`51..100` de `951`, `50` itens, `2 req`).
  - `--tipo interno --pagina 3`: `PASS` (`101..150` de `951`, `50` itens, `2 req`).
  - `--tipo interno --pagina 1`: `PASS` (`1..50` de `951`, `50` itens, `2 req`).
  - `--tipo reuniao --pagina 2`: `PASS` (`51..67` de `67` via `infraAcaoPaginar`, `17` itens, `2 req`).
  - `--tipo reuniao --pagina 1`: `PASS` (`1..50` de `67` via `infraAcaoPaginar`, `50` itens, `2 req`).
  - `--pagina 9999` / `--pagina 3` em `reuniao`: `PASS` (`PaginaDeBlocosNaoOferecida` antes do POST).

### 2. Textos de ajuda desatualizados na CLI

- Removidas menções obsoletas a `"na bancada sei.test"` / `"na bancada sintética"` / `"em treinamento"` em comandos já promovidos para produção (`src/cli_marcador.rs`, `src/cli_bloco.rs`, `src/cli_documento.rs`, `src/cli_entrada.rs`, `src/cli_processo.rs`).

## Matriz de validação ao vivo em processos descartáveis

Todos os processos descartáveis criados durante os ensaios foram concluídos com `ies processo concluir --confirmar` ao término dos testes e todos os arquivos temporários locais foram removidos.

| Capacidade | `pen1` | `pen2` | `pen3` | `pen4` | `ufrj` | `go` | `unb` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `documento salvar --vincular-referencias --confirmar` | PASS (10 req, v2 + vínculo) | PASS (10 req, v2 + vínculo) | PASS (10 req, v2 + vínculo) | PASS (10 req, v2 + vínculo) | PASS (10 req, v2 + vínculo) | PASS (10 req, v2 + vínculo) | NOT_RUN |
| `documento cancelar --confirmar` (após envio) | PASS (5 req) | NOT_RUN | PASS (5 req) | NOT_RUN | PASS (5 req) | NOT_RUN | NOT_RUN |
| `processo exportar` (`pdf` / `zip`) | PASS (3 req) | PASS (3 req, `pdf`) | PASS (3 req) | PASS (3 req, `pdf`) | PASS (3 req) | PASS (3 req) | NOT_RUN |
| `processo sobrestar` / `retomar` | PASS (5 / 5 req) | PASS (5 / 5 req) | PASS (5 / 5 req) | PASS (5 / 5 req) | PASS (5 / 5 req) | PASS (5 / 5 req) | NOT_RUN |
| `processo ciente --confirmar` | PASS (6 req) | PASS (6 req) | PASS (6 req) | PASS (6 req) | PASS (6 req) | PASS (6 req) | NOT_RUN |
| `bloco listar --tipo <all> --pagina <N>` | — | — | — | — | — | PASS (`SEAD/CDE-09516`, `assinatura`/`interno`/`reuniao`) | NOT_RUN |
| `documento criar-relacionada` (`aprovada_em_treinamento() == false`) | NOT_RUN | NOT_RUN | NOT_RUN | NOT_RUN | NOT_RUN | NOT_RUN | NOT_RUN |

## Notas operacionais observadas no SEI real

- **`ies documento salvar` e preservação de `prefixo`/`sufixo`**: ao editar `DOC.v2.html`, ferramentas que convertem `\r\n` para `\n` fora da seção editável acionam corretamente `RegiaoNaoEditavelAlterada`; preservando os bytes fora da seção principal editável, `--vincular-referencias --confirmar` criou a versão 2 com âncora `ancora_sei` e releitura confirmada nas **6 instalações acessíveis** (SEI 4.1.5 e SEI 5.0.x).
- **`ies unidade estatisticas` em `go` (`SEAD/CDE-09516`)**: a página inicial de estatísticas retorna `HTTP 200`, mas a geração por POST expirou no transporte (`Transporte(Rede)`). Fica mantida a evidência já existente sem alteração na operação.
- **`ies documento criar-relacionada`**: segue como única variante `Escrita` ainda com `aprovada_em_treinamento() == false` em `src/origem_de_treinamento.rs`, pois não houve documento publicado elegível com `publicacao_gerar_relacionada` nas instalações acessíveis (`NOT_RUN`).

