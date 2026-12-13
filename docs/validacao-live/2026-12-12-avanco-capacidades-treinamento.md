---
type: SEIObservation
title: Avanço de capacidades do IES em treinamento e liberação para produção (12/12/2026 — rodada 3)
description: Plano e registro vivo da investigação, implementação e validação ao vivo nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb NOT_RUN por timeout de rede) para habilitar capacidades pendentes e liberar uso em produção
---

# Avanço de capacidades do IES — treinamento para produção (12/12/2026)

Ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões descartáveis `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, confirmação única (`--confirmar`, sem retry automático) e releitura independente antes da liberação para produção. Nenhum cookie, senha, `infra_hash` ou URL assinada é registrado.

## Conectividade inicial das instalações

- `pen1` (`https://sei.orgao1.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen2` (`https://sei.orgao2.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen3` (`https://sei.orgao3.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen4` (`https://sei.orgao4.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `ufrj` (`https://teste.sei.tic.ufrj.br/sei`): acessível (`HTTP 301`).
- `go` (`https://seitreinamento.go.gov.br/sei`): acessível (`HTTP 301`).
- `unb` (`https://sei.treinamento.unb.br/sei`): `NOT_RUN` (timeout/erro de conexão HTTPS `000ERR`).

## Frentes planejadas

1. **Juntada de documentos externos (`ies processo juntar` e `ies documento incluir-externo`)**:
   - Suporte a digitalização (`--formato nato-digital|digitalizado` com `--conferencia` para `selTipoConferencia`).
   - Suporte a outros formatos/extensões permitidos por `arrExt` na tela de cadastro do SEI (além de PDF).
   - Metadados cadastrais adicionais oferecidos em `frmDocumentoCadastro` (`--numero`, `--nome-arvore`, `--observacao`, `--data`).
2. **Criação de documentos internos (`ies documento criar`)**:
   - Metadados cadastrais adicionais oferecidos em `frmDocumentoCadastro` (`--observacao`, `--nome-arvore`).
3. **Criação e limpeza de blocos por tipo (`ies bloco criar|concluir|excluir --tipo`)**:
   - Criação com `--tipo interno`, `--tipo reuniao` e `--tipo assinatura`, releitura independente sem índice (`listar` e detalhe `ies bloco N`), prévia de conclusão e exclusão confirmada para limpeza.
4. **Validação ao vivo nas instalações de treinamento e liberação para produção**:
   - Ensaio em `pen1..pen4`, `ufrj` e `go` com releitura independente e limpeza dos processos/documentos/blocos descartáveis.

## 1. Juntada externa com digitalização, metadados e múltiplos formatos (`PASS` nas 6 instalações alcançáveis)

Ensaios executados com processos descartáveis criados via `ies processo criar`, prévia de `selTipoConferencia` via `--formato digitalizado`, confirmação única via `ies processo juntar` / `ies documento incluir-externo`, releitura independente via `ies documento <SEI> --processo <NUP> --com-propriedades --sem-cache` e `ies processo <NUP>`, e encerramento por `ies processo concluir --confirmar`:

| Instalação | Processo descartável | Digitalizado + metadados (`--numero 123 --nome-arvore ArvPdf --data 10/12/2026 --observacao "Obs linha1"`) | Formatos extras (`arrExt`) | Releitura e limpeza |
| --- | --- | --- | --- | --- |
| `pen1` | `043605/2026-32` | `PASS` (`0012706`, conf. `1#Documento Original`, `9 req`) | `PASS`: `.txt` (`0012707`), `.html` (`0012708`), `.jpg` (`0012709`), `.zip` (`0012710`) | `PASS` (`Anexo 123 ArvPdf`, `5 docs`, concluído) |
| `pen2` | `98290.000186/2026-21` | `PASS` (`0002222`, conf. `1#Documento Original`, `9 req`) | `PASS`: `.txt` (`0002223`) | `PASS` (`2 docs`, concluído) |
| `pen3` | `98390.000134/2026-26` | `PASS` (`0001120`, conf. `1#Documento Original`, `9 req`) | `PASS`: `.txt` (`0001121`) | `PASS` (`2 docs`, concluído) |
| `pen4` | `98490.000154/2026-79` | `PASS` (`0000973`, conf. `1#Documento Original`, `9 req`) | `PASS`: `.txt` (`0000974`) | `PASS` (`2 docs`, concluído) |
| `ufrj` | `99079.901865/2026-96` | `PASS` (`0003258`, conf. `1#Documento original`, `9 req`) | `PASS`: `.html` (`0003259`); recusou `.txt` ausente de `arrExt` com `ExtensaoNaoOferecida` antes do upload | `PASS` (`2 docs`, concluído) |
| `go` | `202611867000212` | `PASS` (`8449047`, `Certidão de União Estável`, conf. `1#Documento original`, `9 req`) | `PASS`: `.txt` (`8449048`) | `PASS` (`2 docs`, concluído) |
| `unb` | — | `NOT_RUN` (`000ERR`) | `NOT_RUN` (`000ERR`) | `NOT_RUN` (`000ERR`) |

## 2. Criação de documento interno com metadados cadastrais (`PASS` nas 6 instalações alcançáveis)

Ensaios em processos descartáveis via `ies documento criar` (prévia + `--confirmar`), releitura independente via `ies documento <SEI> --processo <NUP> --com-propriedades --sem-cache` e encerramento via `ies processo concluir --confirmar`:

| Instalação | Processo descartável | `Despacho --nome-arvore ArvInt --observacao "Obs interna 1"` | `Ofício --numero 77 --nome-arvore ArvOfi --observacao "Obs ofi"` | Releitura e limpeza |
| --- | --- | --- | --- | --- |
| `pen1` | `043608/2026-76` | `PASS` (`0012714`, `Despacho ArvInt (0012714)`, `8 req`) | `PASS` (`0012715`, `Ofício 77 ArvOfi (0012715)`, `8 req`) | `PASS` (`nome_na_arvore`, `observacoes` conferidos; concluído) |
| `pen2` | `98290.000187/2026-75` | `PASS` (`0002224`, `Despacho ArvInt (0002224)`, `8 req`) | `PASS` (`0002225`, `Ofício 77 ArvOfi (0002225)`, `8 req`) | `PASS` (`nome_na_arvore`, `observacoes` conferidos; concluído) |
| `pen3` | `98390.000135/2026-71` | `PASS` (`0001122`, `Despacho ArvInt (0001122)`, `8 req`) | `PASS` (`0001123`, `Ofício 77 ArvOfi (0001123)`, `8 req`) | `PASS` (`nome_na_arvore`, `observacoes` conferidos; concluído) |
| `pen4` | `98490.000155/2026-13` | `PASS` (`0000975`, `Despacho ArvInt (0000975)`, `8 req`) | `PASS` (`0000976`, `Ofício 77 ArvOfi (0000976)`, `8 req`) | `PASS` (`nome_na_arvore`, `observacoes` conferidos; concluído) |
| `ufrj` | `99079.901867/2026-85` | `PASS` (`0003260`, `Despacho ArvInt (0003260)`, `8 req`) | — | `PASS` (`nome_na_arvore`, `observacoes` conferidos; concluído) |
| `go` | `202611867000213` | `PASS` (`8449049`, `Despacho 116 ArvInt (8449049)`, `8 req`) | — | `PASS` (`nome_na_arvore`, `observacoes` conferidos; concluído) |
| `unb` | — | `NOT_RUN` (`000ERR`) | `NOT_RUN` (`000ERR`) | `NOT_RUN` (`000ERR`) |

## 3. Blocos por tipo (`interno`, `reuniao` e `assinatura`) (`PASS` nas 6 instalações alcançáveis)

Ensaios executados com `ies bloco criar --tipo <tipo> --descricao ...` (prévia + `--confirmar`), releitura independente sem índice via `IES_SEM_INDICE=1 ies bloco listar --tipo <tipo>` e `ies bloco <N>`, prévia de `ies bloco concluir <N> --tipo <tipo>` e limpeza por `ies bloco excluir <N> --tipo <tipo> --confirmar`:

| Instalação | `--tipo interno` | `--tipo reuniao` | `--tipo assinatura` | Releitura e limpeza |
| --- | --- | --- | --- | --- |
| `pen1` | `PASS` (`78`, `Gerado`) | `PASS` (`79`, `Gerado`) | `PASS` (`80`, `Gerado`) | `PASS` (lista/detalhe conferidos; `78..80` excluídos) |
| `pen2` | `PASS` (`15`, `Gerado`) | `PASS` (`16`, `Gerado`) | `PASS` (`17`, `Gerado`) | `PASS` (lista/detalhe/concluir prévia; `15..17` excluídos) |
| `pen3` | `PASS` (`22`, `Gerado`) | `PASS` (`23`, `Gerado`) | `PASS` (`24`, `Gerado`) | `PASS` (lista/detalhe/concluir prévia; `22..24` excluídos) |
| `pen4` | `PASS` (`13`, `Gerado`) | `PASS` (`14`, `Gerado`) | `PASS` (`15`, `Gerado`) | `PASS` (lista/detalhe/concluir prévia; `13..15` excluídos) |
| `ufrj` | `PASS` (`506`, `Gerado`) | `PASS` (`507`, `Gerado`) | `PASS` (`508`, `Gerado`) | `PASS` (lista/detalhe/concluir prévia; `506..508` excluídos) |
| `go` | `PASS` (`275423`, `Gerado`) | `PASS` (`275424`, `Gerado`) | `PASS` (`275425`, `Gerado`) | `PASS` (lista/detalhe/concluir prévia; `275423..275425` excluídos) |
| `unb` | `NOT_RUN` (`000ERR`) | `NOT_RUN` (`000ERR`) | `NOT_RUN` (`000ERR`) | `NOT_RUN` (`000ERR`) |
