---
type: SEIObservation
title: Avanço e validação ao vivo de prazos, lixeira, listas e capacidades do IES em treinamento para produção (13/12/2026)
description: Registro da implementação em IES/anti-IES e validação ao vivo nas instalações públicas de treinamento alcançáveis para ampliar capacidades da CLI e manter uso liberado em produção
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões privadas `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, no máximo um envio mutador por `--confirmar` (sem retry automático) e releitura independente antes de liberar para produção. Nenhum cookie, senha, `infra_hash` ou URL assinada foi gravado no repositório.

## Frentes entregues

1. **Paginação e leitura completa em `ies unidade listar-lixeira` e `ies unidade listar-prazos`** ([`paginacao_infra.rs`](../../src/paginacao_infra.rs)):
   - `ies unidade listar-lixeira [--pagina N | --todas]`: substituída a montagem rígida de legenda pela leitura via `ler_legenda`, com validação de faixa e suporte a tabelas multipágina (`total_declarado`, `faixa_observada`, `pagina_atual`), recusando páginas fora do intervalo antes de enviar POST e restaurando a página inicial da sessão em `--todas`.
   - `ies unidade listar-prazos [--pagina N | --todas]`: suporte completo ao paginador Infra (`hdnInfraPaginaAtual`, `selInfraPaginacao*`, `lnkInfraProximaPagina*` / `Anterior*`) e unicidade de IDs entre páginas em `--todas`.
2. **Controle de prazo com dias úteis (`ies processo prazo NUP --dias N --dias-uteis`)**:
   - Suporte a `chkSinDiasUteis` na CLI (`cli_processo.rs`, `processo_prazo.rs`, `processo_prazo_cli.rs`), falha fechada antes do POST se o controle não existir no formulário, validação da data útil na releitura independente (`releitura_confirma`), e suporte no `anti-ies` (`crates/anti-ies/src/prazo_processo.rs`) + E2E em [`cenarios.rs`](../../tests/aies_prazo_cli/cenarios.rs).
   - Busca paginada em `ies processo prazo NUP --excluir` ([`exclusao/paginacao.rs`](../../src/processo_prazo_cli/exclusao/paginacao.rs)) quando a lista de prazos da unidade possui múltiplas páginas.

## Liberação em produção

- [`src/origem_de_treinamento.rs`](../../src/origem_de_treinamento.rs) já autoriza [`Escrita::ProcessoPrazo`](../../src/origem_de_treinamento.rs#L39) com `aprovada_em_treinamento() == true` para toda a família `ies processo prazo` (incluindo `--ate`, `--dias`, `--dias --dias-uteis` e `--excluir`).
- `ies unidade listar-lixeira` e `ies unidade listar-prazos` permanecem liberadas para qualquer instalação autorizada (incluindo `--pagina N` e `--todas`).

## Validação ao vivo por instalação (13/12/2026)

| Instalação | Unidade | Processo descartável | `listar-lixeira` (`padrao` / `p1` / `todas` / `p99`) | `listar-prazos` (`padrao` / `p1` / `todas` / `p99`) | `processo prazo` (`--ate`, `--dias 5`, `--dias 7 --dias-uteis`, `--excluir`) | Limpeza final |
| --- | --- | --- | --- | --- | --- | --- |
| `pen1` | `TESTE` | `043701/2026-81` | **PASS** `43/43` (`1` req); `p99` recusada antes do POST | **PASS** `4/4` (`1` req), depois `5` com NUP; `p99` recusada | **PASS** `--ate 28/12` (`5` req), `--dias 5` → `18/12` (`5` req), `--dias 7 --dias-uteis` → `22/12` (`5` req), `--excluir` (`7` req) → `sem_prazo` | Concluído (`depois: []`) |
| `pen2` | `TESTE` | `98290.000209/2026-05` | **PASS** `23/23` (`1` req); `p99` recusada | **PASS** `0/0` (`1` req), depois `1` com NUP; `p99` recusada | **PASS** `--ate 28/12` (`5` req), `--dias 5` → `18/12` (`5` req), `--dias 7 --dias-uteis` → `22/12` (`5` req), `--excluir` (`7` req) → `sem_prazo` | Concluído (`depois: []`) |
| `pen3` | `TESTE` | `98390.000161/2026-07` | **PASS** `21/21` (`1` req); `p99` recusada | **PASS** `0/0` (`1` req), depois `1` com NUP; `p99` recusada | **PASS** `--ate 28/12` (`5` req), `--dias 5` → `18/12` (`5` req), `--dias 7 --dias-uteis` → `22/12` (`5` req), `--excluir` (`7` req) → `sem_prazo` | Concluído (`depois: []`) |
| `pen4` | `TESTE` | `98490.000178/2026-28` | **PASS** `21/21` (`1` req); `p99` recusada | **PASS** `0/0` (`1` req), depois `1` com NUP; `p99` recusada | **PASS** `--ate 28/12` (`5` req), `--dias 5` → `18/12` (`5` req), `--dias 7 --dias-uteis` → `22/12` (`5` req), `--excluir` (`7` req) → `sem_prazo` | Concluído (`depois: []`) |
| `ufrj` | `PR-P` | `99079.901896/2026-47` | Falha fechada esperada `LixeiraNaoOferecida` | **PASS** `1/1` (`1` req), depois `2` com NUP; `p99` recusada | **PASS** `--ate 28/12` (`5` req), `--dias 5` → `18/12` (`5` req), `--dias 7 --dias-uteis` → `22/12` (`5` req), `--excluir` (`7` req) → `sem_prazo` | Concluído (`depois: []`) |
| `go` | `CGE/GETEC-18153` (`SEAD/CDE-09516`) | `202611867000244` | **PASS** `31/31` (`1` req); `SEAD/CDE-09516`: `31/31` (`1` req); `p99` recusada | **PASS** `2/2` (`1` req), depois `3`; `SEAD/CDE-09516`: `43/43` (`1` req); `p99` recusada | `--ate 28/12` **PASS** (`5` req); `--dias 5` → `18/12` **PASS** (`5` req); prévia `--dias 7 --dias-uteis` **PASS** (`chkSinDiasUteis`, `3` req); POST `--dias 7 --dias-uteis` devolveu HTTP 500 externo (`Veículo de Publicação`), tratado sem retry (`NaoConfirmado`); `--excluir` **PASS** (`7` req) → `sem_prazo` | Concluído (`depois: []`), sessão em `CGE/GETEC-18153` |
| `unb` | — | — | `NOT_RUN` (timeout externo HTTPS `curl (28)`) | `NOT_RUN` | `NOT_RUN` | — |

### Observações técnicas do ensaio

- **Dias úteis reais no SEI:** partindo de domingo `13/12/2026`, `--dias 5` gravou sexta `18/12/2026` (corridos), enquanto `--dias 7 --dias-uteis` gravou terça `22/12/2026` (saltando sábado `19/12` e domingo `20/12`) em todas as 5 instalações onde o ambiente processou o POST (`pen1..pen4` e `ufrj`).
- **Indisponibilidade externa em `go`:** na confirmação de `--dias 7 --dias-uteis`, o servidor de treinamento de Goiás respondeu HTTP 500 `"Falha na conexão com o Web Service do Veículo de Publicação."` — comportamento já observado em ensaios anteriores nesse ambiente — e a CLI preservou o estado anterior (`18/12/2026`) sem repetir POST, permitindo excluir o prazo (`--excluir --confirmar`) e concluir o processo normalmente em seguida.
- **Reúso de índice:** em todas as listagens repetidas (`listar-lixeira` e `listar-prazos`), a oferta guardada no índice SQLite local reduziu o consumo observado de `2` para `1` GET.
