---
type: SEIObservation
title: Avanço e validação ao vivo de capacidades do IES em treinamento para produção (13/12/2026)
description: Registro vivo de investigação, ampliação de capacidades, validação nas instalações públicas de treinamento e liberação para produção
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Ensaios realizados nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões privadas `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, confirmação única (`--confirmar`, sem retry automático) e releitura independente antes da liberação para produção. Nenhum cookie, senha, `infra_hash` ou URL assinada é registrado.

## Matriz de validação ao vivo (6/6 alcançáveis; `unb` `NOT_RUN`)

| Capacidade | `pen1` (`TESTE`) | `pen2` (`TESTE`) | `pen3` (`TESTE`) | `pen4` (`TESTE`) | `ufrj` (`PR-P`) | `go` (`CGE/GETEC-18153`) | `unb` | Produção |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `processo criar --observacao` | PASS (`043629/2026-91`, `043630/2026-16`, `8 req`) | PASS (`98290.000194/2026-77`, `8 req`) | PASS (`98390.000141/2026-28`, `8 req`) | PASS (`98490.000162/2026-15`, `8 req`) | PASS (`99079.901873/2026-32`, `8 req`) | PASS (`202611867000223`, `8 req`) | `NOT_RUN` (timeout) | Liberada (`aprovada_em_treinamento() == true`) |
| `processo duplicar --documento ...` (múltiplos docs) | PASS (`043631/2026-61`: `0012742`, `0012743`, `4/7 req`) | PASS (`98290.000196/2026-66`: `0002238`, `0002239`, `4/7 req`) | PASS (`98390.000143/2026-17`: `0001130`, `0001131`, `4/7 req`) | PASS (`98490.000164/2026-12`: `0000990`, `0000991`, `4/7 req`) | PASS (`99079.901875/2026-21`: `0003271`, `0003272`, `4/7 req`) | PASS (`202611867000225`: `8449069`, `8449070`, `4/7 req`) | `NOT_RUN` | Liberada (`aprovada_em_treinamento() == true`) |
| `documento incluir` (`D→R`, `--texto-padrao`, `--modelo`, `--nivel restrito`) | PASS (`--texto-padrao` `3/10 req`; `--modelo --nivel restrito` `3/10 req`) | PASS (`D→R`, `--texto-padrao` + `--nivel restrito 23#...`, `6/12 req`) | PASS (`D→R`, `--texto-padrao` + `--nivel restrito 20#...`, `5/11 req`) | PASS (`D→R`, `--texto-padrao` + `--nivel restrito 19#...`, `6/12 req`) | PASS (`D→R`, `--texto-padrao` + `--nivel restrito 3#...`, `5/11 req`) | PASS (`D→R`, `--texto-padrao` + `--nivel restrito 21#...`, `6/12 req`) | `NOT_RUN` | Liberada (`aprovada_em_treinamento() == true`) |
| `processo alterar --retirar-assunto ID` (após `--incluir-assunto`) | PASS (id `4`, `4/8 req`, restante `991`) | PASS (id `4`, `4/8 req`, restante `991`) | PASS (id `3`, `4/8 req`, restante `019.01`) | PASS (id `3`, `4/8 req`, restante `019.01`) | PASS (id `7`, `4/8 req`, restante `01.01.01`) | PASS em `202611867000225` público (id `105`, `4/8 req`, restante `03.07.01.03`) | `NOT_RUN` | Liberada (`aprovada_em_treinamento() == true`) |

## Achados técnicos e correções implementadas

1. **`ies processo criar --observacao TEXTO`** ([`processo-criar.md`](../../contracts/cli/processo-criar.md)):
   - Habilitado envio de `txaObservacoes` na criação do processo (com conversão CRLF e conferência na releitura independente em `propriedades.observacoes`), validado na bancada anti-IES (incluindo perfil Goiás) e nas 6 instalações de treinamento alcançáveis (`pen1..4`, `ufrj`, `go`).
   - Todas as instalações também preservaram a observação cadastrada na cópia gerada por `processo duplicar`.
2. **`ies processo alterar --retirar-assunto ID` com bloqueio seletivo por ID** ([`alteracao_assunto.rs`](../../src/propriedades_processo/alteracao_assunto.rs)):
   - No SEI real, `procedimento_alterar` publica `arrAssuntosNegados[i] = {id_assunto:'...',...}`. Substituída a recusa global por verificação seletiva por ID sobre `arrAssuntosNegados[...]` e `arrAssuntosNegados.push(...)`, mantendo fail-closed caso haja forma desconhecida.
   - Em `go`, processos elevados para nível `restrito` apenas por documento restrito sem hipótese explícita no cadastro do processo mantiveram recusa segura `CadastroForaDoPerfilSintetico`, enquanto o processo público `202611867000225` completou inclusão e retirada de assunto sem ressalvas.
3. **`ies processo duplicar NUP --documento NUMERO [--documento NUMERO ...]`** ([`processo-duplicar.md`](../../contracts/cli/processo-duplicar.md)):
   - `--documento` passou a ser repetível, enviando `chkInfraItem0`, `chkInfraItem1`, ... e `hdnInfraItensSelecionados` separados por vírgula no mesmo POST mutador (`7 req`), devolvendo `novos_documentos` e conferindo todos os documentos na releitura independente da árvore copiada.
4. **`ies documento incluir` com troca automática `D→R`, `--texto-padrao` e `--nivel restrito`** ([`documento-incluir.md`](../../contracts/cli/documento-incluir.md)):
   - Quando a conta entra em visão detalhada (`hdnTipoVisualizacao=D`), o comando agora alterna para visão resumida via `obter_na_visao_resumida` antes de selecionar os processos da caixa (`pen2..4`, `ufrj` e `go` iniciaram em `D` e concluíram o fluxo em uma única chamada CLI).
   - Substituído `--modelo` exclusivo pelo grupo `--modelo | --texto-padrao NOME` (resolvido via AJAX `texto_padrao_auto_completar` publicado no formulário), adicionado `--nivel publico|restrito` (padrão `publico`) e `--hipotese-legal ID#NOME` via AJAX `hipotese_legal_select_nome_base_legal`.
5. **Limpeza dos ambientes e sessões**:
   - Todos os processos descartáveis criados nos ensaios de `pen1` (`043629/2026-91`, `043630/2026-16`, `043631/2026-61`), `pen2` (`98290.000194/2026-77`, `98290.000195/2026-11`, `98290.000196/2026-66`), `pen3` (`98390.000141/2026-28`, `98390.000142/2026-72`, `98390.000143/2026-17`), `pen4` (`98490.000162/2026-15`, `98490.000163/2026-60`, `98490.000164/2026-12`), `ufrj` (`99079.901873/2026-32`, `99079.901874/2026-87`, `99079.901875/2026-21`) e `go` (`202611867000223`, `202611867000224`, `202611867000225`) foram concluídos ao final com `ies processo concluir --confirmar`.
   - Todas as variantes em [`origem_de_treinamento.rs`](../../src/origem_de_treinamento.rs) seguem liberadas para produção (`aprovada_em_treinamento() == true`).

