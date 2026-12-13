---
type: SEIObservation
title: Avanço e validação ao vivo de capacidades do IES em treinamento para produção (13/12/2026 — bloco incluir processo e ampliações)
description: Registro vivo da investigação, implementação em IES/anti-IES e validação ao vivo nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb NOT_RUN se inacessível) para habilitar novas capacidades em produção
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões privadas `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, no máximo um envio mutador por `--confirmar` (sem retry automático) e releitura independente antes da liberação para produção. Nenhum cookie, senha, `infra_hash` ou URL assinada é gravado no repositório.

## Conectividade inicial

- `pen1` (`https://sei.orgao1.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen2` (`https://sei.orgao2.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen3` (`https://sei.orgao3.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen4` (`https://sei.orgao4.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `ufrj` (`https://teste.sei.tic.ufrj.br/sei`): acessível (`HTTP 301`).
- `go` (`https://seitreinamento.go.gov.br/sei`): acessível (`HTTP 301`).
- `unb` (`https://sei.treinamento.unb.br/sei`): `NOT_RUN` (timeout de conexão HTTPS `HTTP 000`).

## Frentes executadas e planejadas

- Nota inicial: `ies bloco incluir --processo` já havia sido validado e liberado para produção no PR #1721 (`a5709c75`).

### 1. `ies bloco alterar` (`--tipo assinatura|interno|reuniao`, `--descricao`, `--para`, `--retirar-para`) — CONCLUÍDA E LIBERADA EM PRODUÇÃO

- **Descoberta ao vivo (`pen1`, `ufrj`, `go`):** `bloco_assinatura_alterar`, `bloco_interno_alterar` e `bloco_reuniao_alterar` compartilham `form#frmBlocoCadastro`, `sbmAlterarBloco="Salvar"`, `txtDescricao`/`txaDescricao`, `selGrupoBloco`, `selUnidades`, `hdnIdBloco`, `hdnUnidades` e respondem com 302 para `bloco_*_listar&acao_origem=bloco_*_alterar&...#ID-<bloco>`.
- **Implementação e testes:** adicionada ação `BlocoInternoAlterar`, generalizada a derivação/confirmação tipada em `ies`, suporte no `iesei`/`anti-ies` (migração `0097_bloco_alterar_estendido.sql`), E2E em `tests/bloco_destino_https/composicao.rs`, contrato em `contracts/cli/blocos.md` e matriz em `docs/performance/matriz-requisicoes-blocos.md`. Rejeição explícita (`InternoSemDestinos`) ao informar `--para`/`--retirar-para` em `--tipo interno`.
- **Validação ao vivo (13/12/2026, sessões temporárias e limpeza imediata dos blocos criados):**
  - `pen1`: PASS (`assinatura #121`, `interno #122`, `reuniao #123` — prévia, `--para`, `--descricao`, idempotência, `--retirar-para` e `excluir`).
  - `pen2`: PASS (`assinatura #29`, `interno #30`, `reuniao #31` — prévia, `--para`, `--descricao`, idempotência, `--retirar-para` e `excluir`).
  - `pen3`: PASS (`assinatura #40`, `interno #41`, `reuniao #42` — prévia, `--para`, `--descricao`, idempotência, `--retirar-para` e `excluir`).
  - `pen4`: PASS (`assinatura #31`, `interno #32`, `reuniao #33` — prévia, `--para`, `--descricao`, idempotência, `--retirar-para` e `excluir`).
  - `ufrj`: PASS (`assinatura #530`, `interno #531`, `reuniao #532` — prévia, `--para`, `--descricao`, idempotência, `--retirar-para` e `excluir`).
  - `go`: PASS (`assinatura #275436`, `interno #275437`, `reuniao #275438` — prévia, `--para`, `--descricao`, idempotência, `--retirar-para` e `excluir`).
  - `unb`: `NOT_RUN` (timeout `HTTP 000`).

### 2. `ies processo sobrestar --vincular NUP_DESTINO` (`rdoSobrestar=V`) — CONCLUÍDA E LIBERADA EM PRODUÇÃO

- **Descoberta ao vivo (`pen1`, `ufrj`, `go`):** `procedimento_sobrestar` (`frmDesentranharDocumento`) resolve o destino via `protocolo_RI1023`, preenche `hdnIdProcedimentoDestino`, `txtProcedimentoDestino`, `txtIdentificacaoProcedimentoDestino`, redireciona por 302 para `arvore_visualizar` e publica `vinculacao` na tela `procedimento_sobrestado_listar` (`ies unidade sobrestados`).
- **Implementação e testes:** adicionada a opção `--vincular <NUP>` em `ies processo sobrestar` (com rejeição offline de autovinculação `VincularAoProprioProcesso`), resolução AJAX na prévia e na confirmação, envio de `rdoSobrestar=V`, reconciliação dupla (`arvore_visualizar` + `procedimento_sobrestado_listar` quando publicada pelo Controle), suporte no `iesei`/`anti-ies` (migração `0098_sobrestamento_vinculo.sql` + rota `procedimento_sobrestado_listar`), E2E em `tests/aies_sobrestamento_cli.rs` (`bdd_269_04_sobrestar_vinculado_e_retomar_com_releitura`), contrato em `contracts/cli/processo-sobrestar.md` e matriz em `docs/performance/matriz-requisicoes-processos-situacao.md`.
- **Validação ao vivo (13/12/2026, sessões temporárias com dois processos descartáveis por instalação, prévia, `--confirmar`, conferência em `unidade sobrestados`, `retomar --confirmar` e `concluir --confirmar`):**
  - `pen1`: PASS (`043688/2026-60` -> `043689/2026-12`, `reqs=9`, `vinculacao` conferida em `unidade sobrestados`).
  - `pen2`: PASS (`98290.000205/2026-19` -> `98290.000206/2026-63`, `reqs=9`, `vinculacao` conferida em `unidade sobrestados`).
  - `pen3`: PASS (`98390.000153/2026-52` -> `98390.000154/2026-05`, `reqs=9`, `vinculacao` conferida em `unidade sobrestados`).
  - `pen4`: PASS (`98490.000174/2026-40` -> `98490.000175/2026-94`, `reqs=9`, `vinculacao` conferida em `unidade sobrestados`).
  - `ufrj`: PASS (`99079.901892/2026-69` -> `99079.901893/2026-11`, `reqs=9`, `vinculacao` conferida em `unidade sobrestados`).
  - `go`: PASS (`202611867000240` -> `202611867000241`, `reqs=9`, `vinculacao` conferida em `unidade sobrestados`).
  - `unb`: `NOT_RUN` (timeout `HTTP 000`).

### 3. `ies cadastro listar-tipos-documento --processo NUP` — CONCLUÍDA E LIBERADA EM PRODUÇÃO

- **Descoberta e reuso:** reutilizada a leitura autenticada de `documento_escolher_tipo` e o filtro `FILTRAR_TIPOS` (`hdnFiltroSerie=T`) já existentes em `documento_criar`, extraindo `id` (de `escolher(id)` no SEI 4.1/5 ou `id_serie` no SEI 4.0) e `nome` exato em `#tblSeries` (excluindo **Externo**) para alimentar `ies documento criar` e `ies documento incluir`.
- **Implementação e testes:** adicionada `AcaoDoCadastro::ListarTiposDocumento` em `src/cadastro_cli.rs`, extraído `src/documento_criar/lista_de_tipos.rs`, testes unitários de parser SEI 4.0/5, E2E CLI <-> anti-IES <-> SQLite em `tests/aies_documento_criar_cli/tipos_documento.rs` (com expansão `hdnFiltroSerie=T` e reúso de índice), contrato em `contracts/cli/cadastro-listar-tipos-documento.md` e linha `cadastro.listar_tipos_documento` na matriz (`docs/performance/matriz-requisicoes-documentos-edicao.md`).
- **Validação ao vivo (13/12/2026, processo descartável aberto por instalação, leitura fria + aquecida com índice e conclusão imediata `aberto_em=[]`):**
  - `pen1`: PASS (`043690/2026-39`, unidade `TESTE`, `total=78`, `req_frio=4`, `req_quente=3`).
  - `pen2`: PASS (`98290.000207/2026-16`, unidade `TESTE`, `total=78`, `req_frio=4`, `req_quente=3`).
  - `pen3`: PASS (`98390.000155/2026-41`, unidade `TESTE`, `total=79`, `req_frio=4`, `req_quente=3`).
  - `pen4`: PASS (`98490.000176/2026-39`, unidade `TESTE`, `total=78`, `req_frio=4`, `req_quente=3`).
  - `ufrj`: PASS (`99079.901894/2026-58`, unidade `PR-P`, `total=609`, `req_frio=4`, `req_quente=3`).
  - `go`: PASS (`202611867000242`, unidade `CGE/GETEC-18153`, `total=307`, `req_frio=4`, `req_quente=3`).
  - `unb`: `NOT_RUN` (timeout `HTTP 000`).
