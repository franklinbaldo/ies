---
type: SEIObservation
title: Avanço de catálogos cadastrais, paginação e criação relacionada para produção (13/12/2026)
description: Registro da implementação, validação sintética e ensaio ao vivo nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb NOT_RUN) para cadastro, paginação Infra e documento criar-relacionada
---

# Avanço de catálogos cadastrais, paginação e criação relacionada (13/12/2026)

Ensaios realizados nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)),
com arquivos privados `0700`/`0600` fora do repositório, sem registro de cookies,
senhas, `infra_hash` ou URLs assinadas. Toda escrita usou prévia seguida de um
único `--confirmar`, releitura independente e limpeza dos dados descartáveis.

## Conectividade das instalações

- `pen1`..`pen4`, `ufrj`, `go`: acessíveis.
- `unb` (`https://sei.treinamento.unb.br/sei`): `NOT_RUN` (timeout externo de rede).

## Frente 1 — Descoberta de catálogos (`ies cadastro`)

Novos subcomandos somente leitura:

- `ies cadastro listar-tipos-documento-externo` (`selSerie`, `arrExt`, `selTipoConferencia` de `documento_receber`)
- `ies cadastro listar-hipoteses-legais` (opções de `hipotese_legal_select_nome_base_legal`)

Validação:

- E2E sintético: `tests/aies_cadastro_cli.rs` (**PASS**, 2/2).
- Ao vivo (`pen1..pen4`, `ufrj`, `go`; `unb` `NOT_RUN`): **PASS** nas 6 instalações alcançáveis (`pen4` retornou 23 hipóteses legais; `ufrj` retornou 14 hipóteses legais).

## Frente 2 — Paginação Infra e consulta multipágina em catálogos da unidade

Suporte a `--pagina N` e `--todas` e busca multipágina em:

- `ies unidade listar-textos-padrao` (`texto-padrao obter/alterar/excluir`)
- `ies unidade listar-grupos-acompanhamento` (`grupo-acompanhamento alterar/excluir`)
- `ies unidade listar-grupos-contatos` (`grupo-contato obter/alterar/excluir`)
- `ies unidade listar-grupos-bloco` (`grupo-bloco alterar/excluir`)

Validação:

- E2E sintético de paginação: `tests/aies_unidade_paginacao_cli.rs` (**PASS**, 2/2 com 55 itens em 2 páginas por catálogo) e regressões existentes de `acompanhamento`, `texto_padrao`, `grupo_contato`, `bloco` e `unidade` (**PASS**).
- Ao vivo (`pen1..pen4`, `ufrj`, `go`): `listar-textos-padrao`, `listar-grupos-acompanhamento` e `listar-grupos-bloco` **PASS** nas 6 instalações; `listar-grupos-contatos` **PASS** em `pen1..pen4` e `ufrj`, retornando recusa esperada `MenuNaoOferecido` em `go`; `unb` `NOT_RUN`.

## Frente 3 — Expansão de `ies documento criar-relacionada` e liberação em produção

Novas opções em `ies documento criar-relacionada`: `--descricao`, `--numero`,
`--nome-arvore`, `--observacao`, `--nivel`, `--hipotese-legal`, `--texto-padrao`,
`--modelo` e `--copia-editavel <PASTA>`.

### Validação sintética (`tests/aies_documento_criar_cli/relacionada.rs`)

- **PASS** (3/3): criação básica a partir do documento publicado (`5/7` sem índice, `5/5` com índice), `--nivel restrito --hipotese-legal --texto-padrao --observacao` com releitura em `--com-propriedades` (`"nivel_de_acesso": "restrito"`), `--modelo` e recusas pré-rede de combinações inválidas.

### Validação ao vivo na UFRJ (`FCC`, processo `99079.901804/2026-29`, origem `0003140`)

1. **Prévia + confirmação pública com descrição, observação e cópia editável**:
   - Prévia: **PASS** (3 reqs).
   - Confirmação (`--descricao "Ensaio IES relacionada expandida" --observacao "Validacao live IES" --copia-editavel <PASTA> --confirmar`): **PASS** (6 reqs; gerou `0003283` e cópias `0003283.v1.html` / `0003283.v2.html`).
   - Releitura `documento 0003283 --com-propriedades`: confirmou `descricao`, `observacoes` e `nivel_de_acesso: "publico"`.
   - Limpeza: `0003283` excluído via `ies documento excluir 0003283 --confirmar`.
2. **Prévia + confirmação restrita (`--nivel restrito --hipotese-legal`) com observação**:
   - Prévia: **PASS** (4 reqs, `hipotese_legal: "3"`).
   - Confirmação: **PASS** (6 reqs; gerou `0003285`).
   - Releitura `documento 0003285 --com-propriedades`: confirmou `nivel_de_acesso: "restrito"`, `descricao: "Ensaio IES restrito"` e `observacoes: "Obs restrita live"`.
   - Limpeza: `0003285` excluído via `ies documento excluir 0003285 --confirmar`.
3. **Prévia com `--modelo 0003140 --observacao "Obs modelo"`**:
   - **PASS** (3 reqs, `modelo_solicitado: "0003140"`).
4. **Comportamentos específicos observados no SEI 4.0 da UFRJ**:
   - `--texto-padrao` em `publicacao_gerar_relacionada`: recusado antes de qualquer POST com `AutocompletarNaoDeclarado`.
   - `--nome-arvore` no tipo `Despacho`: o formulário recebeu `txtNomeArvore`, mas o SEI 4.0 gravou `nome_na_arvore: ""` no rótulo da árvore (`"Despacho 0003284"`); a CLI recusou atestar sucesso com `NaoDemonstradoNaArvore(NaoConfirmado)` e o documento residual `0003284` foi excluído.
   - Sessão restaurada para a unidade `PR-P` (`ies unidade trocar PR-P --confirmar`).

### Produção

- `Escrita::DocumentoCriarRelacionada` está habilitada em `src/origem_de_treinamento.rs::aprovada_em_treinamento()`.
