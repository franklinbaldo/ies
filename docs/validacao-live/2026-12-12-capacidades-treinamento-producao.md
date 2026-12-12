---
type: SEIObservation
title: Avanço de capacidades do IES nas instalações de treinamento e promoção para produção (12/12/2026)
description: Plano e registro vivo dos ensaios nas instalações públicas de treinamento (pen1, pen2, pen3, pen4, ufrj, go; unb em NOT_RUN por timeout de rede) para habilitar e promover capacidades ainda restritas
---

# Validação ao vivo — avanço de capacidades do IES (12/12/2026)

Ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões `0700` e arquivos `0600` fora do repositório: prévia explícita antes de cada escrita, no máximo um envio mutador por `--confirmar` (sem retry automático) e releitura independente antes da promoção em [src/origem_de_treinamento.rs](../../src/origem_de_treinamento.rs). Nenhum cookie, URL assinada, `infra_hash` ou senha é gravado ou publicado.

## Conectividade inicial das instalações

- `pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`: acessíveis (`HTTP 302` na raiz `/sei`).
- `unb` (`https://sei.treinamento.unb.br/sei`): **`NOT_RUN`** (timeout de conexão HTTPS externo ao IES).

## Capacidades em andamento e lotes promovidos

### Lote 1 — `ies grupo-envio alterar` e `ies grupo-envio excluir` (promovido)

Removida a trava exclusiva da bancada `https://sei.test/sei` mantendo o perfil sintético apenas quando a origem for `https://sei.test/sei`:

- `ies grupo-envio alterar ID [--nome N] [--descricao D] [--adicionar U] [--remover ID] --confirmar`: envia `frmGrupoCadastro` via `sbmAlterarGrupoUnidade` aceitando redirecionamento `302` para `grupo_unidade_listar` com ou sem fragmento `#ID-<id>`, e valida o estado alterado por releitura independente.
- `ies grupo-envio excluir ID --confirmar`: aciona `acaoExcluir` inline publicado em `frmGrupoUnidadeLista` nas instalações reais e valida o desaparecimento da identidade por releitura da lista.

Ciclo descartável executado com prévia + confirmação única + releitura (`obter` e `listar` sem resíduo) em 6 instalações (`unb` em `NOT_RUN` por timeout de rede):

| Instalação | Grupo criado (descartável) | `grupo-envio alterar --confirmar` | Releitura `obter` | `grupo-envio excluir --confirmar` | Resíduo em `listar` |
| --- | --- | --- | --- | --- | --- |
| `pen1` (`TESTE`) | `id=7` | `alterado` | `IES_B1_PEN1_MOD`, membro `110000003` | `excluido` | ausente |
| `pen2` (`TESTE`) | `id=6` | `alterado` | `IES_B1_PEN2_MOD`, membro `110000003` | `excluido` | ausente |
| `pen3` (`TESTE`) | `id=5` | `alterado` | `IES_B1_PEN3_MOD`, membro `110000003` | `excluido` | ausente |
| `pen4` (`TESTE`) | `id=3` | `alterado` | `IES_B1_PEN4_MOD`, membro `110000003` | `excluido` | ausente |
| `ufrj` (`ADCENTRAL`) | `id=30` | `alterado` | `IES_B1_UFRJ_MOD`, membro `110000934` | `excluido` | ausente |
| `go` (`ABC/ABC/ATE-06310`) | `id=1199` | `alterado` | `IES_B1_GO_MOD`, membro `5937` | `excluido` | ausente |
| `unb` | — | `NOT_RUN` (timeout HTTPS) | `NOT_RUN` | `NOT_RUN` | — |

### Lote 2 — `ies marcador criar|alterar|desativar|reativar|excluir` e `ies marcador listar-processos` (promovido)

Removida a trava exclusiva da bancada `https://sei.test/sei` (e de `go` em `listar-processos`), preservando o fluxo sintético em `https://sei.test/sei` e tratando as particularidades do SEI real:

- `frmMarcadorCadastro`: ignora `<option value="null">&nbsp;</option>` em `selStaIcone`, vincula `hdnIdMarcador` na alteração real e aceita `302` para `marcador_listar` (sem fragmento `#ID-...`).
- Vista `S/N` (`hdnMarcadoresFiltro`): alterna quando necessário para a vista do estado esperado, aciona `acaoDesativar`/`acaoReativar`/`acaoExcluir` inline em `frmMarcadorLista`, reconhece vista `S/N` vazia em `GET` quando `div#divInfraAreaTabela` está vazia com `hdnInfraNroItens="0"` (SEI 4.1.5 UFRJ) e restaura a vista inicial da sessão.

Ciclo completo executado (prévia + confirmação única + releitura + limpeza sem resíduo) em 6 instalações (`unb` em `NOT_RUN` por timeout de rede):

| Instalação | `listar-processos` (id/proc) | Marcador criado | `alterar --confirmar` | `desativar` / `reativar` | `excluir --confirmar` | Resíduo (`listar` / `--inativos`) |
| --- | --- | --- | --- | --- | --- | --- |
| `pen1` (`TESTE`) | `id=22` (`1`) | `id=39` | `IES_B2_PEN1_MOD` / `Branco` | `inativo` -> `ativo` | `excluido=true` | ausente / ausente |
| `pen2` (`TESTE`) | `id=5` (`5`) | `id=23` | `IES_B2_PEN2_MOD` / `Branco` | `inativo` -> `ativo` | `excluido=true` | ausente / ausente |
| `pen3` (`TESTE`) | `id=1` (`1`) | `id=7` | `IES_B2_PEN3_MOD` / `Branco` | `inativo` -> `ativo` | `excluido=true` | ausente / ausente |
| `pen4` (`TESTE`) | `id=1` (`2`) | `id=7` | `IES_B2_PEN4_MOD` / `Branco` | `inativo` -> `ativo` | `excluido=true` | ausente / ausente |
| `ufrj` (`PR-P`) | `id=66` (`1`) | `id=91` | `IES_B2_UFRJ2_MOD` / `Branco` | `inativo` -> `ativo` | `excluido=true` | ausente / ausente |
| `go` (`CGE/GETEC-18153`) | `id=5822` (`10`) | `id=6624` | `IES_B2_GO_MOD` / `Branco` | `inativo` -> `ativo` | `excluido=true` | ausente / ausente |
| `unb` | `NOT_RUN` | — | `NOT_RUN` | `NOT_RUN` | `NOT_RUN` | — |

### Lote 3 — `ies bloco disponibilizar|cancelar-disponibilizacao|concluir|reabrir|excluir|devolver` (promovido)

Removida a trava exclusiva da bancada `https://sei.test/sei`, preservando o fluxo sintético em `https://sei.test/sei` e implementando a navegação inline/GET real em `frmBlocoLista`:

- `bloco disponibilizar|cancelar-disponibilizacao|concluir|excluir|devolver`: executam a ação inline publicada em `frmBlocoLista` (`acaoDisponibilizar`, `acaoCancelarDisponibilizacao`, `acaoConcluir`, `acaoExcluir`, `acaoRetornarBloco`), preservando os filtros e checkboxes da sessão (para evitar que o SEI limpe os estados e oculte os blocos), aceitando redirecionamento `302` para `bloco_assinatura_listar` com `acao_origem` da ação real (com ou sem fragmento `#ID-<id>`).
- `bloco concluir|reabrir|excluir`: quando ampliam o filtro para `chkSinEstadoConcluido`, restauram automaticamente o filtro padrão de quatro estados no SEI real para não quebrar leituras/criações subsequentes da sessão.
- `bloco disponibilizar|cancelar-disponibilizacao`: tratam a ausência do link `bloco_assinatura_alterar` na linha de blocos `Disponibilizado` no SEI real; `bloco devolver` aceita âncoras `acaoRetornarBloco` sem atributo `href` (UFRJ 4.1.5) ou com `#`/`javascript:void(0);`.

Ciclo completo validado ao vivo (`prévia` + `--confirmar` único + releitura + limpeza sem resíduo de bloco):

| Instalação | Bloco | `disponibilizar` / `cancelar-disp.` | `devolver` | `concluir` / `reabrir` | `excluir` |
| --- | --- | --- | --- | --- | --- |
| `pen1` (`TESTE`) | `72`/`74` | OK / OK | `NOT_RUN` (usuário só em `TESTE`) | OK / OK | OK |
| `pen2` (`TESTE`) | `13` | OK / OK | `NOT_RUN` (usuário só em `TESTE`) | OK / OK | OK |
| `pen3` (`TESTE`) | `20` | OK / OK | `NOT_RUN` (usuário só em `TESTE`) | OK / OK | OK |
| `pen4` (`TESTE`) | `11` | OK / OK | `NOT_RUN` (usuário só em `TESTE`) | OK / OK | OK |
| `ufrj` (`PR-P` / `ADCENTRAL`) | `504` | OK / OK | OK (`ADCENTRAL` -> `PR-P`) | OK / OK | OK |
| `go` (`CGE/GETEC-18153` / `UEG/CDH-16442`) | `275420` | OK / OK | OK (`UEG/CDH-16442` -> `CGE/GETEC-18153`) | OK / OK | OK |
| `unb` | — | `NOT_RUN` | `NOT_RUN` | `NOT_RUN` | `NOT_RUN` |

### Lote 4 — `ies documento criar --texto-padrao | --modelo` (promovido)

Habilitada a confirmação `--confirmar` no envio de `frmDocumentoCadastro` com `rdoTextoInicial=T` (`txtTextoPadrao` + `hdnIdTextoPadrao`) e `rdoTextoInicial=D` (`txtProtocoloDocumentoTextoBase`), tolerando ausência de `maxlength` no SEI 5.0 (`modelo.rs`) e incluindo fallback único pelo maior trecho ASCII alfanumérico em `texto_padrao_auto_completar` quando termos acentuados retornam `<itens></itens>` mantendo igualdade exata na seleção (`Comunicação` PEN4, `APARECIDA DE GOIÂNIA - maiusculo` GO). Promovidos `Escrita::DocumentoCriarTextoPadrao` e `Escrita::DocumentoCriarModelo` em [src/origem_de_treinamento.rs](../../src/origem_de_treinamento.rs).

| Instalação | Processo descartável | Texto padrão (`--texto-padrao --confirmar`) | Modelo (`--modelo --confirmar`) | Limpeza |
| --- | --- | --- | --- | --- |
| `pen1` (`TESTE`) | `043583/2026-19` | `CARTA DE AGRADECIMENTO` -> `0012666` | `0012667` | doc/proc excluídos |
| `pen2` (`TESTE`) | `98290.000177/2026-30` | `TESTES` -> `0002202` | `0002203` | doc/proc excluídos |
| `pen3` (`TESTE`) | `98390.000126/2026-80` | `123` -> `0001104` | `0001105` | doc/proc excluídos |
| `pen4` (`TESTE`) | `98490.000145/2026-88` | `Comunicação` -> `0000954` | `0000955` | doc/proc excluídos |
| `ufrj` (`PR-P`) | `99079.901851/2026-72` | `solicitar afastamento de servidor` -> `0003230` | `0003231` | doc/proc excluídos |
| `go` (`CGE/GETEC-18153`) | `202611867000193` | `EDSON SOARES` -> `8449009` | `8449010` | doc/proc excluídos |
| `unb` | — | `NOT_RUN` | `NOT_RUN` | — |

### Restante mantido em treinamento (`NOT_RUN` em publicação efetivada)

- `ies documento criar-relacionada`: busca por `Portaria` nas instalações de treinamento (`pen1..4`, `ufrj`) não encontrou documentos com publicação já efetivada oferecendo `publicacao_gerar_relacionada` (`O documento não oferece criação relacionada`); mantido restrito a treinamento em [src/origem_de_treinamento.rs](../../src/origem_de_treinamento.rs).

