---
type: SEIObservation
title: Avanço de capacidades do IES em treinamento para produção (13/12/2026)
description: Plano e registro vivo da investigação, implementação e validação ao vivo nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb NOT_RUN por timeout de rede) para habilitar novas capacidades da CLI em produção
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões privadas `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, no máximo um envio mutador por `--confirmar` (sem retry automático) e releitura independente do efeito antes de liberar uso em produção. Nenhum cookie, senha, `infra_hash` ou URL assinada é gravado no repositório.

## Conectividade inicial das instalações

- `pen1` (`https://sei.orgao1.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 302`).
- `pen2` (`https://sei.orgao2.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 302`).
- `pen3` (`https://sei.orgao3.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 302`).
- `pen4` (`https://sei.orgao4.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 302`).
- `ufrj` (`https://teste.sei.tic.ufrj.br/sei`): acessível (`HTTP 302`).
- `go` (`https://seitreinamento.go.gov.br/sei`): acessível (`HTTP 302`).
- `unb` (`https://sei.treinamento.unb.br/sei`): `NOT_RUN` (timeout externo de conexão HTTPS `HTTP 000`).

## Frentes planejadas

1. **Acesso externo parcial (`ies processo liberar-acesso-externo --documento NUMERO ...`)**:
   - Implementado suporte a `rdoTipo=P` e `hdnProtocolos` via lupa `acesso_externo_protocolo_selecionar` (`protocolos.rs`), migração `0095_acesso_externo_parcial.sql` (`sim_processo_acesso_externo_documento`), simulador `anti-ies`/`iesei` e testes E2E sintéticos.
   - Achados empíricos ao vivo no SEI 4.1/5.0:
     - Documentos internos não assinados não são listados em `acesso_externo_protocolo_selecionar`; quando 0 protocolos são selecionáveis, o SEI omite `<table>` e publica `hdnInfraNroItens=0` (tratado como `DocumentoNaoOferecidoParaAcessoExterno`).
     - Na tabela de gerenciamento (`acesso_externo_gerenciar`), a coluna `Visualização` registra apenas a data/hora da primeira abertura externa (vazia após a criação), tanto no modo integral quanto no parcial.
2. **Correspondência eletrônica com anexos e múltiplos destinatários (`ies processo enviar-email` e `ies documento enviar-email`)**:
   - Implementado `--para` repetível (`hdnDestinatario` com `;` e recusa de duplicados), `--cco` (`chkSinCCO=on`) e `--documento NUMERO ...` em `processo enviar-email` via lupa `documento_selecionar` (`anexos.rs`), `anti-ies` e testes E2E sintéticos.
   - Achado empírico ao vivo no SEI 5.0 (`documento_selecionar`): a coluna do número SEI tem cabeçalho `"Nº SEI"`, enquanto a coluna `"Documento"` traz a descrição do tipo (`"Despacho "`): a seleção foi corrigida para buscar `"Nº SEI" | "Protocolo"` e ignorar `"Documento"`.
3. **Ciclo completo de blocos (`ies bloco`)**:
   - Investigar e habilitar operações pendentes no SEI real para blocos internos, de reunião e de assinatura (`retirar --processo`, `anotar --processo`, `reabrir --tipo`, `disponibilizar`/`cancelar-disponibilizacao`/`devolver` em reunião, alteração de descrição/destinos e assinatura via bloco, conforme oferta real observada nas instalações).
4. **Validação ao vivo nas instalações de treinamento e liberação para produção**:
   - Exercitar prévia, `--confirmar` único, releitura independente e limpeza de dados descartáveis nas instalações alcançáveis (`pen1..pen4`, `ufrj`, `go`), mantendo uso liberado em produção.

## Frente 1 — Acesso externo parcial ao vivo (`--documento`)

| Instalação | Processo / Documento | Prévia (`--documento`) | Confirmação + releitura | Limpeza (`cancelar-acesso-externo` + `concluir`) |
| --- | --- | --- | --- | --- |
| `pen1` | `043615/2026-78` / `0012723` | **PASS** (4 reqs) | **PASS** (`id=20`, 6 reqs) | **PASS** (`id=20` cancelado, processo concluído) |
| `pen2` | `98290.000192/2026-88` / `0002232` | **PASS** (6 reqs) | `BloqueioDeSegurancaDaInstalacao` (WAF Cloudflare `HTTP 403` no POST) | **PASS** (processo concluído) |
| `pen3` | `98390.000139/2026-59` / `0001125` | **PASS** (4 reqs) | **PASS** (`id=11`, 6 reqs) | **PASS** (`id=11` cancelado, processo concluído) |
| `pen4` | `98490.000159/2026-00` / `0000981` | **PASS** (4 reqs) | **PASS** (`id=4`, 6 reqs) | **PASS** (`id=4` cancelado, processo concluído) |
| `ufrj` | `99079.901870/2026-07` / `0003262` | **PASS** (4 reqs) | **PASS** (`id=96`, 6 reqs) | **PASS** (`id=96` cancelado, processo concluído) |
| `go` | `202611867000216` / `8449050` | `DocumentoNaoOferecidoParaAcessoExterno` (conta sem cargo de assinatura e sem tipo externo testado) | — | **PASS** (processo concluído) |
| `unb` | — | `NOT_RUN` (timeout de rede) | `NOT_RUN` | — |

## Frente 2 — Correspondência eletrônica ao vivo (`--para ... --cco --documento`)

| Instalação | Processo / Anexo | `processo enviar-email` | `documento enviar-email` (`--para` + `--cco`) | Limpeza (`concluir`) |
| --- | --- | --- | --- | --- |
| `pen1` | `043623/2026-14` / `0012735` | **PASS** (prévia + `correspondencia: 0012736`, com `--documento`) | **PASS** (prévia + `correspondencia: 0012737`) | **PASS** |
| `pen2` | `98290.000193/2026-22` / `0002233` | **PASS** (prévia + `correspondencia: 0002234`, com `--documento`) | **PASS** (prévia + `correspondencia: 0002235`) | **PASS** |
| `pen3` | `98390.000140/2026-83` / `0001127` | Prévia **PASS** (`--documento`); POST `EnvioDeEmailIncerto` (SMTP indisponível) | Prévia **PASS**; POST `EnvioDeEmailIncerto` (SMTP indisponível) | **PASS** |
| `pen4` | `98490.000161/2026-71` / `0000985` | **PASS** (prévia + `correspondencia: 0000986`, com `--documento`) | **PASS** (prévia + `correspondencia: 0000987`) | **PASS** |
| `ufrj` | `99079.901872/2026-98` / `0003266` | **PASS** (prévia + `correspondencia: 0003267`, com `--documento`) | **PASS** (prévia + `correspondencia: 0003268`) | **PASS** |
| `go` | `202611867000222` / sem doc assinado | **PASS** (prévia + `correspondencia: 8449067`, multi-`--para` + `--cco`) | `DocumentoNaoOferecidoParaEnvioDeEmail` em doc não assinado | **PASS** |
| `unb` | — | `NOT_RUN` (timeout de rede) | `NOT_RUN` | — |

## Frente 3 — Operações faltantes em blocos (`bloco anotar/retirar --tipo --processo`, `disponibilizar/cancelar-disponibilizacao/devolver --tipo`, `bloco assinar`)

### Resultado por instalação

| Instalação | Versão / Unidade | `bloco anotar` + `retirar` (`--tipo interno --processo`) | `bloco anotar` + `retirar` (`--tipo reuniao --processo`) e previews `--tipo reuniao` | `bloco assinar` (`rel_bloco_protocolo_listar`) | Limpeza final (`assinatura` / `interno` / `reuniao` / processo) |
| --- | --- | --- | --- | --- | --- |
| `pen1` | SEI 5.0 / `TESTE` | Aprovado (prévia, `--confirmar`, idempotência, retirada) | Aprovado (prévia, `--confirmar`, `BlocoNaoElegivel` / `EstadoNaoRecebido`, retirada) | Aprovado em lote (2 docs no bloco `88`: `0012752` e `0012753`, 7 req, releitura + idempotência `ja_assinado_pela_sessao: true`) | Sem blocos residuais (`[]`); processo `043634/2026-02` concluído |
| `pen2` | SEI 5.0 / `TESTE` | Aprovado (bloco `23`) | Aprovado (bloco `22`) | Aprovado (bloco `21`, doc `0002243`, 6 req, releitura + idempotência) | Sem blocos residuais (`[]`); processo `98290.000198/2026-55` concluído |
| `pen3` | SEI 5.0 / `TESTE` | Aprovado (bloco `30`) | Aprovado (bloco `29`) | Aprovado (bloco `28`, doc `0001135`, 6 req, releitura + idempotência) | Sem blocos residuais (`[]`); processo `98390.000145/2026-14` concluído |
| `pen4` | SEI 5.0 / `TESTE` | Aprovado (bloco `21`) | Aprovado (bloco `20`) | Aprovado (bloco `19`, doc `0000995`, 6 req, releitura + idempotência) | Sem blocos residuais (`[]`); processo `98490.000166/2026-01` concluído |
| `ufrj` | SEI 4.0 / `PR-P` | Aprovado (bloco `517`) | Aprovado (bloco `516`) | Aprovado após ajuste para isolar `function acaoAssinaturaMultipla()` de `function acaoAssinar(id)` no SEI 4.0 (bloco `515`, doc `0003277`, cargo `Assessor`, releitura + idempotência) | Sem blocos residuais (`[]`); processo `99079.901878/2026-65` concluído |
| `go` | SEI 4.1 / `CGE/GETEC-18153` | Aprovado (bloco `275431`) | Aprovado (bloco `275430`) | Prévia + leitura de pendentes e recusa limpa `CargoNaoOferecidoPelaTela` (`cargos: []` para o usuário de treino em `go`) | Sem blocos residuais (`[]`); processo `202611867000227` concluído |
| `unb` | `NOT_RUN` | `NOT_RUN` (host inacessível) | `NOT_RUN` (host inacessível) | `NOT_RUN` (host inacessível) | `N/A` |

### Observações técnicas registradas ao vivo

1. **Rejeição de `TipoBloco::Interno` nas operações interunidades**: `disponibilizar`, `cancelar-disponibilizacao` e `devolver` com `--tipo interno` falharam antes de rede em todas as 6 instalações (`BlocoInternoNaoDisponibilizavel`, `BlocoInternoNaoCancelavel`, `BlocoInternoNaoDevolvivel`).
2. **SEI 4.0 (`ufrj`) vs SEI 4.1/5.0 em `bloco assinar`**: no SEI 4.0 da UFRJ, `rel_bloco_protocolo_listar` publica duas funções JS com `frmRelBlocoProtocoloLista.action='controlador.php?acao=documento_assinar...'` (`acaoAssinar(id)` e `acaoAssinaturaMultipla()`). O extrator `extrair_action_modal` foi restrito ao corpo de `function acaoAssinaturaMultipla(...)`, eliminando a colisão e validando assinatura + releitura + idempotência em produção equivalente da UFRJ.
3. **Promoção**: `Escrita::BlocoAssinar` promovido em `src/origem_de_treinamento.rs::aprovada_em_treinamento()` após os ensaios acima; `bloco anotar`, `bloco retirar`, `bloco disponibilizar`, `bloco cancelar-disponibilizacao` e `bloco devolver` permanecem promovidos e agora cobrem `--tipo` e `--processo`.
