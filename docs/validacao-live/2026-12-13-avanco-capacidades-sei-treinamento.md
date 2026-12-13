---
type: SEIObservation
title: Avanço e validação ao vivo de capacidades do IES em treinamento para produção (13/12/2026 — frente 2)
description: Validação ao vivo nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb NOT_RUN) de processo anexar, recusas Bootstrap SEI 5.0, documento alterar --numero e edição cadastral de documentos externos (documento_alterar_recebido)
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Ensaios conduzidos nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões privadas `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, no máximo uma confirmação mutadora (`--confirmar`, sem retry automático) e releitura independente antes da liberação para produção. Nenhum cookie, senha, `infra_hash` ou URL assinada é registrado.

> **Disponibilidade da UnB:** `https://sei.treinamento.unb.br/sei` apresentou timeout externo de conexão (`curl (28) Connection timed out after 8002 milliseconds`) durante toda a janela dos ensaios, permanecendo marcada como `NOT_RUN`.

## 1. `ies processo anexar --confirmar` (SEI 4 / SEI 5)

Testado com prévia explícita (`5 req`), confirmação (`8 req`, com documento assinado ou externo no processo anexado), releitura independente da lista `anexados` do processo principal e conclusão posterior (`processo concluir --confirmar`) de todos os processos descartáveis criados.

| Instalação | Processo principal | Processo anexado | Prévia / Confirmação | Resultado |
| --- | --- | --- | --- | --- |
| `pen1` | `043652/2026-86` | `043653/2026-21` (`Despacho` assinado `0012754`) | `5 req` / `8 req` | `PASS` |
| `pen2` | `98290.000199/2026-08` | `98290.000200/2026-96` | `5 req` / `8 req` | `PASS` |
| `pen3` | `98390.000146/2026-51` | `98390.000147/2026-03` | `5 req` / `8 req` | `PASS` |
| `pen4` | `98490.000167/2026-48` | `98490.000168/2026-92` | `5 req` / `8 req` | `PASS` |
| `ufrj` | `99079.901879/2026-18` | `99079.901880/2026-34` | `5 req` / `8 req` | `PASS` |
| `go` | `202611867000230` | `202611867000231` (externo `.txt` via `processo juntar`) | `5 req` / `8 req` | `PASS` |
| `unb` | — | — | — | `NOT_RUN` |

## 2. Recusas Bootstrap de validação no SEI 5.0 (`div#divInfraMsg*.alert-danger`)

Durante a investigação de recusa de anexação com processo vazio no `pen1` (`043661/2026-77`), observou-se que o SEI 5.0 devolve recusas de validação em `<div id="divInfraMsg0" class="alert alert-danger alert-dismissible show" role="alert"><button ...>...</button>MENSAGEM</div>` (em vez de apenas `#txaInfraValidacao`), o que antes levava a CLI a classificar a recusa como erro genérico de confirmação (`NaoConfirmado(RespostaDoPost)`).

- **Correção (`src/transporte/validacao_da_infra.rs`, `src/transporte/texto_de_recusa.rs`)**: extração de `div#divInfraMsg*.alert-danger` ignorando o `<button>` de fechamento após `#txaInfraValidacao`.
- **Reensaio ao vivo (`pen1`, `043661/2026-77`)**: passou a devolver saída `1` tipada `RecusadaPeloSei(ValidacaoRecusadaPeloSei("Processo 043661/2026-77 não contém documentos."))` e todos os processos descartáveis (`043661/2026-77` e `043662/2026-11`) foram concluídos em seguida.
- **Observação em `go` (`processo alterar`)**: quando um processo público recebe documento restrito, o SEI eleva `hdnStaNivelAcessoGlobal="1"` com `selHipoteseLegal=null` e recusa `procedimento_alterar` com `Hipótese Legal não informada.` via o mesmo alerta Bootstrap. Informar `--nivel restrito --hipotese-legal ID#NOME` (`8 req`) ou combinar com `--especificacao`/`--observacao` resolve diretamente.

## 3. `ies documento alterar --numero`, `PropriedadesLidas.numero` e documentos externos (`documento_alterar_recebido`)

- **Leitura (`ies documento --com-propriedades`)**: expõe `numero` (lido de `#txtNumero` em `frmDocumentoCadastro`, omitido no JSON quando ausente em fixtures mínimas):
  - `pen1` `Ofício` (`0012757`, interno auto-numerado): `"numero": "97"`; `Despacho` (`0012758`): `"numero": ""`; externo `Anexo` (`0012763`): `"fonte": "documento_alterar_recebido"`, `"numero": ""`.
  - `go` `Despacho` (`8449057`, interno auto-numerado): `"numero": "135"`.
  - `ufrj` `Ofício` (`0003280`): `"numero": ""`.
- **Recusa tipada em séries internas auto-numeradas**: ao tentar `--numero` em `Ofício`/`Despacho` internos com numeração automática (`pen1`, `ufrj`, `go`), o SEI responde via alerta de validação e a CLI retorna `ValidacaoRecusadaPeloSei("Não é possível alterar o número do documento.")`.
- **Edição cadastral completa em documentos externos (`documento_alterar_recebido`)**: estendido `ies documento alterar` (prévia, confirmação, limpeza `""` e cache no índice local) para `documento_alterar_recebido` e adicionado `--numero TEXTO` (`txtNumero`), com `0095_documento_numero_cadastro.sql` no `iesei` e suporte no `anti-ies`.

| Instalação | Processo | Doc externo | Operação testada | Prévia / Confirmação / Limpeza | Releitura (`--com-propriedades`) | Resultado |
| --- | --- | --- | --- | --- | --- | --- |
| `pen1` | `043670/2026-68` | `0012764` (`Anexo`) | `--numero EXT-42/2026 --descricao "Externo editado" --nome-arvore "Anexo 42" --observacao "Obs ext"` + limpeza `""` + `concluir` | `3 req` / `3 req` / `3 req` | `numero: "EXT-42/2026"` (`fonte: documento_alterar_recebido`) | `PASS` |
| `pen2` | `98290.000202/2026-85` | `0002245` (`Anexo`) | idem (`EXT-pen2-42`) + limpeza `""` + `concluir` | `3 req` / `3 req` / `3 req` | `numero: "EXT-pen2-42"` | `PASS` |
| `pen3` | `98390.000150/2026-19` | `0001137` (`Anexo`) | idem (`EXT-pen3-42`) + limpeza `""` + `concluir` | `3 req` / `3 req` / `3 req` | `numero: "EXT-pen3-42"` | `PASS` |
| `pen4` | `98490.000171/2026-14` | `0000997` (`Anexo`) | idem (`EXT-pen4-42`) + limpeza `""` + `concluir` | `3 req` / `3 req` / `3 req` | `numero: "EXT-pen4-42"` | `PASS` |
| `ufrj` | `99079.901888/2026-09` | `0003281` (`Anexo` `.pdf`) | idem (`EXT-ufrj-42`) + limpeza `""` + `concluir` | `3 req` / `3 req` / `3 req` | Confirmado pela releitura da própria confirmação e `numero_documento_anterior: "EXT-ufrj-42"` na limpeza (leitura `--com-propriedades` intermediária sofreu falha de rede transitória) | `PASS` |
| `go` | `202611867000237` | `8449077` (`Despacho` `.txt`) | idem (`EXT-go-42`) + limpeza `""` + `concluir` | `3 req` / `3 req` / `3 req` | `numero: "EXT-go-42"` (`fonte: documento_alterar_recebido`) | `PASS` |
| `unb` | — | — | — | — | — | `NOT_RUN` |

## 4. Liberação em produção (`src/origem_de_treinamento.rs`)

Todas as operações validadas (`Escrita::ProcessoAnexar`, `Escrita::ProcessoAlterar`, `Escrita::DocumentoAlterar` — agora cobrindo `--numero` e `documento_alterar_recebido` — e demais variantes aprovadas) já estão habilitadas para uso em produção em `src/origem_de_treinamento.rs` (`aprovada_em_treinamento`).
