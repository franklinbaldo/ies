---
type: SEIObservation
title: Validação ao vivo e promoção de capacidades pendentes nas instalações de treinamento (12/12/2026)
description: Plano e registro vivo da validação nas instalações públicas de treinamento (pen1, pen2, pen3, pen4, ufrj, go; unb conforme disponibilidade de rede) para promover marcadores, ciclo de blocos, processo alterar, grupo-envio e documento criar com texto padrão ou modelo
---

# Validação ao vivo — avanço e promoção de capacidades (12/12/2026)

Registro vivo dos ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), em sessões privadas `0700` com arquivos `0600` fora do repositório: prévia explícita antes de cada escrita, no máximo um envio mutador com `--confirmar` (sem retry automático) e releitura independente antes de liberar para produção em [src/origem_de_treinamento.rs](../../src/origem_de_treinamento.rs). Nenhum cookie, URL assinada, `infra_hash` ou credencial é gravado ou publicado.

## Alvos em investigação

1. **Marcadores da unidade (`ies marcador criar|alterar|desativar|reativar|excluir`)**: atualmente restritos a `https://sei.test/sei`; validar o ciclo completo com limpeza sem resíduo.
2. **Ciclo de blocos de assinatura (`ies bloco disponibilizar|cancelar-disponibilizacao|concluir|reabrir|excluir|devolver`)**: atualmente restritos a `https://sei.test/sei`; validar criação, inclusão, disponibilização/cancelamento, conclusão/reabertura e exclusão.
3. **Alteração cadastral de processo (`ies processo alterar`)**: atualmente restrita a `https://sei.test/sei` (e inclusão/retirada de assunto no `pen3`); validar especificação, observação, interessados, assuntos, nível/hipótese e tipo em processos descartáveis.
4. **Alteração e exclusão de grupos de envio (`ies grupo-envio alterar|excluir`)**: atualmente restritas a `https://sei.test/sei`.
5. **Documento com texto padrão ou modelo (`ies documento criar --texto-padrao|--modelo`)**: atualmente restritos ao treinamento na prévia e indisponíveis na confirmação.

## Status inicial

- `unb` (`https://sei.treinamento.unb.br/sei`): inacessível nesta rede no levantamento inicial (`000ERR`, timeout HTTPS; `NOT_RUN`).
- `pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`: acessíveis (`HTTP 302` na raiz `/sei`).

## 1. `ies processo alterar` (Promovida para produção: `Escrita::ProcessoAlterar`)

Correções identificadas na validação ao vivo:
- [interessados.rs](../../src/processo_criar/interessados.rs): `.trim()` na leitura da linha de declaração `objAutoCompletarInteressadoRI1225` para suportar indentação em `procedimento_alterar`.
- [alteracao_recarga.rs](../../src/propriedades_processo/alteracao_recarga.rs): `recarregado_compativel` preserva assuntos anteriores enquanto aceita novos assuntos sugeridos pelo tipo alvo no reload (`hdnFlagProcedimentoCadastro=1`).
- [alteracao.rs](../../src/propriedades_processo/alteracao.rs): removida a recusa de perfil sintético quando `observacoes`, `interessados` ou nível `restrito` estão preenchidos no PEN3 ou nas instalações promovidas.

Matriz observada em processos descartáveis (criação, prévia, `--confirmar`, releitura independente e limpeza integral sem resíduo via `ies processo excluir`):

| Operação | pen1 | pen2 | pen3 | pen4 | ufrj | go | unb |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `--especificacao` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `--observacao` e `--observacao ""` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `--especificacao --observacao` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `--incluir-assunto` e `--retirar-assunto` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `--incluir-interessado` e `--retirar-interessado` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `--nivel restrito --hipotese-legal` e `--nivel publico` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `--especificacao` em processo restrito | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `--tipo` e `--tipo --especificacao` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |

## 2. `ies marcador criar|alterar|desativar|reativar|excluir` (Promovidas para produção)

Escritas promovidas: `Escrita::MarcadorCriar`, `Escrita::MarcadorAlterar`, `Escrita::MarcadorDesativar`, `Escrita::MarcadorReativar` e `Escrita::MarcadorExcluir`.

Adaptações implementadas mantendo compatibilidade com a bancada sintética:
- [lista_acao.rs](../../src/marcadores_unidade_cli/lista_acao.rs): leitura da vista ativa/inativa sob `hdnMarcadoresFiltro` (incluindo vista `N` vazia no GET após reativação/exclusão do último inativo), troca/restauração S/N e derivação das ações JavaScript `acaoDesativar`, `acaoReativar` e `acaoExcluir` em `frmMarcadorLista`.
- [criar_confirmado.rs](../../src/marcadores_unidade_cli/criar_confirmado.rs) e [alterar_confirmado.rs](../../src/marcadores_unidade_cli/alterar_confirmado.rs): aceitação de `hdnInfraTipoPagina`, `hdnIdMarcador`, opção nula de `selStaIcone` e redirecionamentos `marcador_listar?...#ID-...` do SEI real.
- [estado_confirmado.rs](../../src/marcadores_unidade_cli/estado_confirmado.rs) e [excluir_confirmado.rs](../../src/marcadores_unidade_cli/excluir_confirmado.rs): execução e releitura independente em filtro S/N com restauração do filtro original.

| Operação | pen1 | pen2 | pen3 | pen4 | ufrj | go | unb |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `marcador criar` (prévia e `--confirmar`) | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `marcador alterar` (prévia e `--confirmar`) | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `marcador desativar` (prévia e `--confirmar`) | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `marcador reativar` (prévia e `--confirmar`) | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `marcador excluir` (prévia e `--confirmar`) | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |

## `ies bloco disponibilizar | cancelar-disponibilizacao | devolver | concluir | reabrir | excluir`

### Ajustes implementados
- **Submissões inline via `frmBlocoLista` (`src/bloco_cli/oferta_lista.rs`, `src/bloco.rs`, `src/bloco/escopo.rs`)**: extração da função JS declarada (`acaoDisponibilizar`, `acaoCancelarDisponibilizacao`, `acaoRetornarBloco`, `acaoConcluir`, `acaoExcluir`) sem `href`, validação de oferta lexical na linha, envio único com filtros padrão e aceite de `Location` real (`acao=bloco_assinatura_listar&acao_origem=bloco_*`, com `#ID-<bloco>` opcional).
- **Disponibilização / Cancelamento (`src/bloco_cli/disponibilizar.rs`, `src/bloco_cli/cancelar_disponibilizacao.rs`)**: no SEI real, blocos no estado `Disponibilizado` ocultam o link `bloco_assinatura_alterar`, então a releitura pós-disponibilização trata `cadastro` como opcional no estado `Disponibilizado` e o cancelamento exige o retorno do link `bloco_assinatura_alterar` e dos destinos no estado `Gerado`.
- **Reabertura e restauração de filtro (`src/bloco_cli/reabrir.rs`, `src/bloco_cli/concluir/filtro.rs`, `src/bloco_cli/concluir/confirmacao.rs`, `src/bloco_cli/excluir.rs`)**: aceita a query de `bloco_reabrir` do SEI real com 7 parâmetros e restaura automaticamente `chkSinEstadoConcluido` desmarcado ao final das consultas/escritas no SEI real para preservar o perfil padrão da sessão.
- **Devolução paginada (`src/bloco_cli/devolver.rs`, `src/bloco_cli/devolver/confirmacao.rs`)**: suporta caixas receptoras paginadas acima de 50 blocos no SEI real (como `SEAD/CDE-09516` no `GO`, com 3.055 blocos), conferindo redução do total declarado e preservação do prefixo visível sem o bloco devolvido.
- **Promoção (`src/origem_de_treinamento.rs`)**: promovidas `BlocoDisponibilizar`, `BlocoCancelarDisponibilizacao`, `BlocoDevolver`, `BlocoConcluir`, `BlocoReabrir`, `BlocoExcluir`.

### Resultados ao vivo (prévia + `--confirmar` + releitura, resíduo zero)

| Instalação | `disponibilizar` | `cancelar-disponibilizacao` | `devolver` | `concluir` | `reabrir` | `excluir` |
| --- | --- | --- | --- | --- | --- | --- |
| `UNB` | `NOT_RUN` (rede `000ERR`) | `NOT_RUN` (rede `000ERR`) | `NOT_RUN` (rede `000ERR`) | `NOT_RUN` (rede `000ERR`) | `NOT_RUN` (rede `000ERR`) | `NOT_RUN` (rede `000ERR`) |
| `PEN1` | **PASS** (bloco `73`) | **PASS** (bloco `73`) | `N/A` (usuário monounidade `TESTE`) | **PASS** (bloco `73`) | **PASS** (bloco `73`) | **PASS** (bloco `73`) |
| `PEN2` | **PASS** (bloco `12`) | **PASS** (bloco `12`) | `N/A` (usuário monounidade `TESTE`) | **PASS** (bloco `12`) | **PASS** (bloco `12`) | **PASS** (bloco `12`) |
| `PEN3` | **PASS** (bloco `19`) | **PASS** (bloco `19`) | `N/A` (usuário monounidade `TESTE`) | **PASS** (bloco `19`) | **PASS** (bloco `19`) | **PASS** (bloco `19`) |
| `PEN4` | **PASS** (bloco `10`) | **PASS** (bloco `10`) | `N/A` (usuário monounidade `TESTE`) | **PASS** (bloco `10`) | **PASS** (bloco `10`) | **PASS** (bloco `10`) |
| `UFRJ` | **PASS** (bloco `503`) | **PASS** (bloco `503`) | **PASS** (`PR-P` → `ADCENTRAL`, bloco `503`) | **PASS** (bloco `503`) | **PASS** (bloco `503`) | **PASS** (bloco `503`) |
| `GO` | **PASS** (bloco `275417`) | **PASS** (bloco `275417`) | **PASS** (`CGE/GETEC-18153` → `SEAD/CDE-09516`, bloco `275418`) | **PASS** (bloco `275417`) | **PASS** (bloco `275417`) | **PASS** (bloco `275417`) |

Todos os blocos, documentos e processos temporários usados nos testes foram excluídos ao término.

## `ies grupo-envio alterar | excluir`

### Ajustes implementados
- **`ies grupo-envio alterar` (`src/grupo_envio_cli/alterar.rs`)**: seleção de operação real `ALTERAR_SEI` (controles `hdnIdGrupoUnidade`, `hdnIdUnidade`, `hdnUnidades`, `txtNome`, `txaDescricao`, `sbmAlterarGrupoUnidade`), sem `aiesFotoGrupoAnterior`, preservando a bancada sintética e aceitando sufixo `#ID-<id>` no `Location` real.
- **`ies grupo-envio excluir` (`src/grupo_envio_cli.rs`, `src/grupo_envio_cli/excluir.rs`)**: leitura de `onclick="acaoExcluir('<id>', ...)"` na tabela `frmGrupoUnidadeLista`, extração da ação inline `grupo_unidade_excluir`, leitura de `antes` via `grupo_unidade_alterar`, comparação de prévia com comparador derivado do grupo literal e submissão única em `frmGrupoUnidadeLista` com releitura integral.
- **Promoção (`src/origem_de_treinamento.rs`)**: promovidas `GrupoEnvioAlterar` e `GrupoEnvioExcluir`.

### Resultados ao vivo (prévia + `--confirmar-previa` + releitura, resíduo zero)

| Instalação | `grupo-envio alterar` | `grupo-envio excluir` |
| --- | --- | --- |
| `UNB` | `NOT_RUN` (rede `000ERR`) | `NOT_RUN` (rede `000ERR`) |
| `PEN1` | **PASS** (grupo `9`) | **PASS** (grupos `8`, `9`) |
| `PEN2` | **PASS** (grupo `7`) | **PASS** (grupo `7`) |
| `PEN3` | **PASS** (grupo `6`) | **PASS** (grupo `6`) |
| `PEN4` | **PASS** (grupo `4`) | **PASS** (grupo `4`) |
| `UFRJ` | **PASS** (grupo `31`) | **PASS** (grupo `31`) |
| `GO` | **PASS** (grupo `1200`) | **PASS** (grupo `1200`) |

Todos os grupos temporários criados nos testes foram excluídos ao término.
