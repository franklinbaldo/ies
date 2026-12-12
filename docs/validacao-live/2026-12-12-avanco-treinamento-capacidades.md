---
type: SEIObservation
title: Avanço e validação ao vivo de capacidades do IES em treinamento (12/12/2026)
description: Registro vivo dos ensaios nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb NOT_RUN por timeout externo) para validar capacidades pendentes e liberar uso em produção
---

# Avanço de capacidades do IES — treinamento para produção (12/12/2026)

Ensaios conduzidos com o binário `ies` compilado nesta branch contra as instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões descartáveis `0700`/`0600` fora do repositório, prévia explícita antes de cada escrita, confirmação única (`--confirmar`) sem retry automático e releitura independente do efeito. Todos os processos descartáveis foram concluídos ao final e o diretório temporário local removido.

## Conectividade inicial

- `pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`: acessíveis (`HTTP 301` na raiz `/sei`).
- `unb` (`https://sei.treinamento.unb.br/sei`): `NOT_RUN` por timeout de conexão HTTPS externo.

## Matriz de validação ao vivo (12/12/2026)

| Capacidade | `pen1` | `pen2` | `pen3` | `pen4` | `ufrj` (4.1.5) | `go` (5.0.3) | `unb` | Estado / Produção |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `documento cancelar --motivo ... --confirmar` | PASS (`0012640`) | PASS (`0002216`) | PASS (`0001114`) | PASS (`0000967`) | PASS (`0003248`) | PASS (`8449018`) | `NOT_RUN` | **Liberado para produção** |
| `documento criar --nivel restrito --hipotese-legal` | PASS (`0012681`) | PASS (`0002217`) | PASS (`0001115`) | PASS (`0000968`) | PASS (`0003249`) | PASS (`8449019`) | `NOT_RUN` | **Liberado para produção** |
| `processo juntar --acesso restrito --hipotese-legal` | PASS (`0012682`) | PASS (`0002218`) | PASS (`0001116`) | PASS (`0000969`) | PASS (`0003250`) | PASS (`8449060`) | `NOT_RUN` | **Liberado para produção** |
| `documento incluir-externo --nivel restrito --hipotese-legal` | PASS (`0012683`) | via `juntar` | via `juntar` | via `juntar` | PASS (`0003251`) | via `juntar` | `NOT_RUN` | **Liberado para produção** |
| `documento salvar --confirmar` | PASS (`0012679`, `0012680` ref., `0012681` LF) | PASS (`0002216`) | PASS (`0001114`) | PASS (`0000967`) | PASS (`0003248`) | PASS (`8449017`) | `NOT_RUN` | Confirmado CKEditor 5, Clássico e LF |
| `processo exportar --formato pdf\|zip` | PASS (integral e seletivo) | PASS | PASS | PASS | PASS | PASS | `NOT_RUN` | Confirmado integral e `--documentos` |
| `processo ciente --confirmar` | PASS | PASS | PASS | PASS | PASS | PASS | `NOT_RUN` | Confirmado com `verificado: true` |
| `documento ciente --confirmar` | PASS (`0012682`) | PASS (`0002218`) | PASS (`0001116`) | PASS (`0000969`) | PASS (`0003250`) | PASS (`8449060`) | `NOT_RUN` | Confirmado em PDFs externos |
| `processo sobrestar` / `retomar` | PASS (`043554/2026-49`) | esperado `NaoConfirmado` (multi-unidade) | esperado `NaoConfirmado` (multi-unidade) | esperado `NaoConfirmado` (multi-unidade) | esperado `NaoConfirmado` (multi-unidade) | esperado `NaoConfirmado` (multi-unidade) | `NOT_RUN` | Requer processo aberto só na unidade |
| `documento agendar-publicacao` / `cancelar-publicacao` | PASS (`0012638`) | `NOT_RUN` | `NOT_RUN` | `NOT_RUN` | `NOT_RUN` | `NOT_RUN` | `NOT_RUN` | Agendamento futuro limpo em seguida |
| `documento criar-relacionada` | `NOT_RUN` (`O documento não oferece criação relacionada`) | `NOT_RUN` | `NOT_RUN` | `NOT_RUN` | `NOT_RUN` | `NOT_RUN` | `NOT_RUN` | **Mantido restrito** (`aprovada_em_treinamento() == false`) |
| `unidade listar-lixeira` | PASS (34) | PASS (18) | PASS (17) | PASS (16) | `LixeiraNaoOferecida` | PASS (25) | `NOT_RUN` | Leitura validada |
| `unidade sobrestados` | PASS (1) | PASS (3) | PASS (1) | PASS (0) | PASS (0) | PASS (2) | `NOT_RUN` | Leitura validada |
| `unidade painel` / `bloco listar` | PASS | PASS | PASS | PASS | PASS | PASS | `NOT_RUN` | Leitura validada |
| `base-conhecimento buscar` | PASS (0) | PASS (0) | PASS (0) | PASS (0) | PASS (0) | sem link único | `NOT_RUN` | Leitura validada |

## Achados técnicos e correções aplicadas

1. **`documento cancelar` validado ao vivo (6/6):** em documentos elegíveis (assinado em processo enviado a outra unidade ou documento `E-mail` enviado), prévia (`confirmado: false`), confirmação única (`--confirmar`, `reconciliado_por_leitura: true`) e releitura independente com `processo NUP --sem-marcadores` (`cancelado: true`, `motivo_do_cancelamento`) passaram em `pen1`, `pen2`, `pen3`, `pen4`, `ufrj` e `go`. Contrato [documento-cancelar.md](../../contracts/cli/documento-cancelar.md) e [matriz-derivacao-cli-documento.md](../matriz-derivacao-cli-documento.md) atualizados para liberar produção.
2. **`documento criar --nivel restrito --hipotese-legal ID#NOME` (6/6):** implementado suporte a `--hipotese-legal` reutilizando [`processo_criar_hipotese::resolver`](../../src/processo_criar/hipotese.rs) contra `controlador_ajax.php?acao_ajax=hipotese_legal_select_nome_base_legal` e enviando `rdoNivelAcesso=1` + `selHipoteseLegal=ID`. Testado e validado nas 6 instalações (`pen1..4` hipótese `4`, `ufrj` hipótese `6`, `go` hipótese `19`; em `go`, a releitura de `202611867000202` comprovou a elevação de `propriedades.nivel_de_acesso` para `"restrito"`).
3. **`processo juntar --acesso restrito` e `documento incluir-externo --nivel restrito` com `--hipotese-legal ID#NOME` (6/6):** removida a recusa `AcessoRestritoNaJuntadaIndisponivel` após confirmar que `documento_receber` declara o mesmo AJAX `objAjaxHipoteseLegal`, validar `optRestrito` habilitado e pré-validar `selHipoteseLegal` antes do upload multipart. Validado em `pen1..4`, `ufrj` e `go`.
4. **`documento salvar` com equivalência `LF`/`CRLF` na moldura não editável:** durante os ensaios ao vivo, edições locais salvas com quebras `LF` (`\n`) sobre cópias `.v1.html` baixadas com `CRLF` (`\r\n`) falhavam com `RegiaoNaoEditavelAlterada`. Corrigido em [`copia_renderizada.rs`](../../src/documento_salvar_cli/copia_renderizada.rs) e [`remoto.rs`](../../src/documento_salvar_cli/remoto.rs) para aceitar `LF`/`CRLF` equivalentes apenas no prefixo e sufixo da moldura fixa, preservando os bytes editados do corpo. Validado ao vivo em `pen1` (`0012681`, versão 2 confirmada com `LF`), além de `--vincular-referencias` (`0012680` vinculando `0012637`).
5. **`documento criar-relacionada` mantido restrito (`NOT_RUN`):** `pen1` (`043554/2026-49`, `0012638`) permitiu `agendar-publicacao` no `Boletim de Serviço Eletrônico` para o próximo dia útil (`14/12/2026`, seguido de `cancelar-publicacao` limpo), mas nenhuma instalação tinha publicação já efetivada oferecendo `publicacao_gerar_relacionada` (`O documento não oferece criação relacionada.`). `Escrita::DocumentoCriarRelacionada` permanece retornando `false` em [origem_de_treinamento.rs](../../src/origem_de_treinamento.rs).
6. **Observação em processo concluído e ciência:** em `pen1` (`043554/2026-49` concluído), `processo NUP` sem `--sem-marcadores` devolve `MarcadoresNaoPublicadosNaBarra` conforme o contrato; com `--sem-marcadores` lê normalmente. `documento ciente` não é oferecido em `Despacho` interno não assinado (`CienciaNaoOferecida`), mas funcionou em todas as 6 instalações sobre documentos externos PDF.
