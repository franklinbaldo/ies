---
type: SEIObservation
title: Avanço e validação ao vivo de capacidades do IES em treinamento para produção (13/12/2026 — prioridade em processo, bloco paginado e catálogos de unidade)
description: Registro da implementação vertical (ies, iesei, anti-ies, contratos, matriz) e da validação ao vivo em pen1..pen4, ufrj e go (unb NOT_RUN por timeout de rede) com liberação para produção
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando diretórios temporários privados (`0700`/`0600`) fora do repositório removidos ao final de cada rodada, prévia explícita antes de cada escrita, no máximo um POST por `--confirmar` (sem retry automático) e releitura independente antes de liberar para produção. Nenhum segredo, cookie, `infra_hash` ou URL assinada foi gravado.

## Frentes entregues

1. **Prioridade legal de processo (`selTipoPrioridade` em `frmProcedimentoCadastro`)**:
   - Leitura e publicação opcional de `prioridade` (e `id_prioridade` sob `--ids-propriedades`) em `ies processo NUP`, omitida quando sem prioridade marcada.
   - `ies processo criar --prioridade VALOR` (prévia, resolução unívoca de `<option>` ativa por `ID#NOME`, `value` ou nome normalizado sem distinção de caixa, envio e verificação pós-POST).
   - `ies processo alterar NUP [--prioridade VALOR | --sem-prioridade]` (combinável no fluxo composto, com preservação da prioridade atual quando não alterada e releitura integral independente).
   - Migração SQLite `0101_prioridade_processo.sql` (`iesei`), suporte completo no `anti-ies`, contratos (`processo-obter-propriedades.md`, `processo-criar.md`, `processo-alterar.md`) e matriz de requisições.
2. **Detalhe de bloco paginado e resolução multipágina (`ies bloco`)**:
   - `ies bloco N [--pagina N | --todas]` sobre `frmRelBlocoProtocoloLista` (`tblProtocolosBlocos`), com recusa antes de POST quando fora do intervalo.
   - Varredura de páginas seguintes de `frmBlocoLista` quando o bloco não consta da página 1 (restaurando a página inicial da sessão).
   - Suporte no `anti-ies` (`bloco_detalhe.rs` com `infra_paginacao`), contrato (`bloco-obter.md`) e matriz de requisições (`matriz-requisicoes-blocos.md`).
3. **Paginação explícita (`--pagina N | --todas`) nos catálogos remanescentes da unidade**:
   - `ies unidade listar-textos-padrao`, `listar-grupos-bloco`, `listar-grupos-acompanhamento` e `listar-grupos-contatos`, mantendo retorno completo quando omitidos e `pagina_atual` apenas em `--pagina N`.
   - Contratos atualizados e matriz (`matriz-requisicoes-unidades.md`).

## Liberação em produção

- [`src/origem_de_treinamento.rs`](../../src/origem_de_treinamento.rs) mantém `Escrita::ProcessoCriar` e `Escrita::ProcessoAlterar` liberadas para instalações de produção (`aprovada_em_treinamento()`), cobrindo criação e alteração com `--prioridade` / `--sem-prioridade` (verificado em [`cli_origem_treinamento.rs`](../../tests/cli_origem_treinamento.rs)).
- Todas as ampliações de leitura (`processo NUP`, `bloco N [--pagina N | --todas]` e `unidade listar-* [--pagina N | --todas]`) são leituras Web sem restrição de treinamento.

## Validação ao vivo por instalação (13/12/2026)

| Instalação | Unidade | Catálogos `--pagina 1` / `--todas` | `bloco` (`listar` / `obter --pagina 1` / `--todas`) | Prioridade (`criar` / `--propriedades` / `alterar` / `--sem-prioridade`) | Limpeza |
| --- | --- | --- | --- | --- | --- |
| `pen1` | `TESTE` | `textos-padrao` (`7/7`), `grupos-bloco` (`5/5`, `2→1` req), `grupos-acompanhamento` (`8/8`), `grupos-contatos` (`1/1`) | `assinatura` (`25`), bloco `69` (`0`), `reuniao` `105` (`1`), `interno` `62` (`3`); `--pagina 1` e `--todas` **PASS** | Ambiente sem prioridades configuradas (`PRIOS=[]`): `--prioridade 1` recusada antes do POST (`PrioridadeNaoOferecida`, `3` req); criação (`043749/2026-99`), `alterar --especificacao` e `--sem-prioridade` (no-op) **PASS** | `043749/2026-99` concluído |
| `pen2` | `TESTE` | `textos-padrao` (`2/2`), `grupos-bloco` (`0/0`, `2→1`), `grupos-acompanhamento` (`2/2`), `grupos-contatos` (`0/0`) | `assinatura` (`7`), bloco `11` (`0`); `--pagina 1` e `--todas` **PASS** | Sem prioridades configuradas (`PRIOS=[]`); prévia fechada | Nenhuma escrita residual |
| `pen3` | `TESTE` | `textos-padrao` (`2/2`), `grupos-bloco` (`0/0`, `2→1`), `grupos-acompanhamento` (`3/3`), `grupos-contatos` (`0/0`) | `assinatura` (`7`), bloco `18` (`0`); `--pagina 1` e `--todas` **PASS** | Sem prioridades configuradas (`PRIOS=[]`); prévia fechada | Nenhuma escrita residual |
| `pen4` | `TESTE` | `textos-padrao` (`1/1`), `grupos-bloco` (`0/0`, `2→1`), `grupos-acompanhamento` (`1/1`), `grupos-contatos` (`0/0`) | `assinatura` (`4`), bloco `9` (`0`); `--pagina 1` e `--todas` **PASS** | Sem prioridades configuradas (`PRIOS=[]`); prévia fechada | Nenhuma escrita residual |
| `ufrj` | `PR-P` | `textos-padrao` (`1/1`), `grupos-bloco` (`2/2`, `2→1`), `grupos-acompanhamento` (`2/2`), `grupos-contatos` (`0/0`) | `assinatura` (`12`), bloco `497` (`2`), `528` (`0`), `reuniao` `527` (`1`), `interno` `526` (`1`); `--pagina 1` e `--todas` **PASS** | **Ciclo completo PASS**: `criar --prioridade 1` (`99079.901918/2026-79`, prévia `3` / conf `8` req) → `--ids-propriedades` (`id_prio=1`) → `alterar --prioridade 2` (`7` req, `"Idoso entre 60 e 80 anos..."`) → `alterar --sem-prioridade` (`7` req, sem chave `"prioridade"`) | `99079.901918/2026-79` concluído (`depois: []`) |
| `go` | `CGE/GETEC-18153` | `textos-padrao` (`25/25`), `grupos-bloco` (`0/0`, `2→1`), `grupos-acompanhamento` (`25/25`); `grupos-contatos` recusado pelo perfil (`MenuNaoOferecido`) | `assinatura` (`34`), `275405` (`1`), `275415` (`0`), `reuniao` `275407` (`2`), `interno` `275413` (`2`); `--pagina 1` e `--todas` **PASS** | Sem prioridades configuradas (`PRIOS=[]`); criação (`202611867000257`), `alterar --especificacao` e `--sem-prioridade` (no-op) **PASS** | `202611867000257` concluído |
| `unb` | — | `NOT_RUN` (timeout TLS externo `curl (28)`) | `NOT_RUN` | `NOT_RUN` | — |
