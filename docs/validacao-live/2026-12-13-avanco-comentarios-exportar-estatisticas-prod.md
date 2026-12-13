---
type: LiveValidationReport
title: Validação live e evolução de processo comentarios, processo exportar e unidade estatisticas para produção
description: Evidências em treinamento (pen1, pen2, pen3, pen4, ufrj, go; unb NOT_RUN) e bancadas sintéticas
---

# Validação live em treinamento e liberação em produção (13/12/2026)

## Escopo entregue

1. **`ies processo comentarios NUP [--todos] [--pagina N | --todas]`** (+ tolerância a legenda paginada em `processo comentar`):
   - `--todos`: quando `frmComentarioLista` abre em `P` e publica `<a id="ancVisualizacao" onclick="verComentarios('T')">`, envia 1 POST com `hdnVisualizacao=T`, passando a incluir comentários vinculados aos documentos do processo (`Protocolo`, `Tipo`).
   - `--pagina N` (1-based) e `--todas`: navegam pela paginação Infra (`hdnInfraPaginaAtual`, `selInfraPaginacaoSuperior`/`Inferior`) via `paginacao_infra::coletar_alcance`.
   - `ler_pagina_da_lista` e `ler_lista` aceitam faixas paginadas válidas (`N registros - X a Y`), corrigindo a falha anterior (`LegendaDosComentariosInvalida`) tanto na leitura quanto na releitura de `processo comentar`.
2. **`ies processo exportar NUP --formato pdf|zip --saida ARQ [--documentos DOC ...]`**:
   - Validado ao vivo em modo integral e seletivo (inclusive anexos externos e tipos com acentuação/espaços como `Modelo para teste de numeração 1`) em todas as 6 instalações alcançáveis (`pen1`–`pen4`, `ufrj`, `go`), sem necessidade de flexibilização insegura no leitor de ZIP nominal.
3. **`ies unidade estatisticas --de AAAA-MM-DD --ate AAAA-MM-DD [--orgao ORGAO] [--detalhar]`**:
   - `--orgao`: resolve `selOrgao` publicado no formulário (`frmEstatisticas`) reutilizando `unidade_desempenho::filtros` e valida o `<option selected>` na resposta. Quando o link já está aquecido no índice, órgão inexistente falha em 1 GET sem abrir o Controle novamente.
   - `--detalhar`: extrai todas as 7 tabelas por tipo já devolvidas no POST de `gerar_estatisticas_unidade`, inclusive intervalos multimês (`ufrj` 01/11/2026..13/12/2026), conferindo a soma dos itens contra `TOTAL:`.

## Prontidão para produção

- Todas as operações alteradas aqui (`processo comentarios`, `processo exportar`, `unidade estatisticas`) são de leitura/exportação (sem bloqueio em `src/origem_de_treinamento.rs`), e `processo comentar` (escrita que se beneficia da leitura de listas paginadas) permanece aprovada em `Escrita::aprovada_em_treinamento` (`src/origem_de_treinamento.rs`).

## Matriz de ensaios ao vivo (13/12/2026)

| Instalação | Versão / Ambiente | `unidade estatisticas` (`--orgao`, `--detalhar`) | `processo exportar` (integral & `--documentos` PDF/ZIP) | `processo comentarios` (`--todos`, P/T, releitura) | Observações |
| --- | --- | --- | --- | --- | --- |
| `pen1` (`ORGAO1`) | SEI 5.x treinamento (`TESTE`) | PASS (`2026-11-01..2026-12-13 --detalhar`: 15/54/13/10 tipos, 2 reqs; `--orgao INEXISTENTE` recusado em 1 GET) | PASS (`043668/2026-99` integral + seletivo `0012761`, `0012762`, `0012761+0012762`; vazio `043677/2026-80` -> `ExportacaoNaoOferecida`; `9999999` -> `DocumentoSelecionadoForaDaArvore`) | PASS (`043721/2026-51`: `P` -> `total: 1` ["77"], `--todos` -> 1 POST para `T` -> `total: 2` ["78" doc `0012775`, "77" proc]; `--pagina 1`, `--todas` ok) | Processo descartável `043721/2026-51` criado e concluído após validação (`concluir --confirmar`) |
| `pen2` (`ORGAO2`) | SEI treinamento (`TESTE`) | PASS (`--detalhar`: 7/58/7/2 tipos, 2 reqs) | PASS (`98290.000193/2026-22` integral + seletivo `0002235` PDF/ZIP: `[1]-0002235_E_mail.html`) | Coberto via `frmComentarioLista` compartilhado e `pen1`/`go` | Leitura e exportação sem alterações no ambiente |
| `pen3` (`ORGAO`) | SEI treinamento (`TESTE`) | PASS (`--detalhar`: 8/38/4/2 tipos, 2 reqs) | PASS (`21148.007243/2026-11` integral + seletivo anexo `0001076` PDF/ZIP: `[1]-0001076_Carta.html`) | Coberto via `frmComentarioLista` compartilhado e `pen1`/`go` | Leitura e exportação sem alterações no ambiente |
| `pen4` (`ORGAO4`) | SEI treinamento (`TESTE`) | PASS (`--detalhar`: 8/23/4/2 tipos, 2 reqs) | PASS (`98490.000161/2026-71` integral + seletivo `0000987` PDF/ZIP: `[1]-0000987_E_mail.html`) | Coberto via `frmComentarioLista` compartilhado e `pen1`/`go` | Leitura e exportação sem alterações no ambiente |
| `ufrj` (`UFRJ`) | SEI 4.x treinamento (`PR-P`) | PASS (`--detalhar`: 12/15/14/2 tipos multimês; `--orgao ufrj --detalhar` -> `orgao: "UFRJ"`, 2 reqs) | PASS (`99079.901872/2026-98` integral + seletivo `0003268` PDF/ZIP: `[1]-0003268_E_mail.html`) | Coberto via `frmComentarioLista` compartilhado e `pen1`/`go` | Período multimês `Nov` + `Dez` validado com soma exata |
| `go` (`SEAD`) | SEI treinamento (`CGE/GETEC-18153`) | Menu `gerar_estatisticas_unidade` ausente para `aluno05` -> erro tipado `MenuDeEstatisticasNaoReconhecido` | PASS (`202611867000237` doc `8449077` PDF/ZIP; `202611867000206` doc `8449045` `Modelo para teste de numeração 1` PDF/ZIP: `[1]-8449045_Modelo_para_teste_de_numeracao_1.html`) | PASS (`202611867000237` e `202600005006353` -> `visao: "P"`, `total: 0`, `lista_completa: true`) | Requests espaçados para respeitar WAF |
| `unb` (`UnB`) | `sei.treinamento.unb.br` | `NOT_RUN` | `NOT_RUN` | `NOT_RUN` | Timeout de conexão (`curl exit 28`); mantido em replay offline de cassettes |
