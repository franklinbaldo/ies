---
type: SEIObservation
title: Avanço e promoção de criação documental com texto inicial/relacionada e inclusão de processo em bloco (12/12/2026)
description: Plano e registro vivo da validação ao vivo nas instalações públicas de treinamento (pen1, pen2, pen3, pen4, ufrj, go; unb conforme disponibilidade) para habilitar e promover documento criar --texto-padrao, documento criar --modelo, documento criar-relacionada e bloco incluir --processo
---

# Validação ao vivo — criação documental e inclusão processual em bloco (12/12/2026)

Ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), em sessões privadas (`0700` / `0600`) fora do repositório, com prévia explícita, no máximo um envio mutador com `--confirmar` (sem retry automático) e releitura independente antes de liberar para produção em [src/origem_de_treinamento.rs](../../src/origem_de_treinamento.rs). Nenhum cookie, URL assinada, `infra_hash` ou senha é gravado ou publicado.

## Alvos desta frente

1. `ies documento criar --texto-padrao NOME [--confirmar]` (`src/documento_criar/texto_padrao.rs`, `src/documento_criar/fluxo.rs`, `src/documento_criar_cli.rs`): habilitar confirmação com texto padrão e validar prévia/confirmação nas instalações de treinamento antes de liberar para produção.
2. `ies documento criar --modelo NUMERO [--confirmar]` (`src/documento_criar/modelo.rs`, `src/documento_criar/fluxo.rs`, `src/documento_criar_cli.rs`): habilitar confirmação com documento modelo e validar prévia/confirmação nas instalações de treinamento antes de liberar para produção.
3. `ies documento criar-relacionada NUMERO --processo NUP [--confirmar]` (`src/documento_criar/relacionada.rs`): validar em documento efetivamente publicado nas instalações de treinamento e promover `Escrita::DocumentoCriarRelacionada` para produção.
4. `ies bloco incluir BLOCO --processo NUP [--confirmar]` (`src/bloco_incluir_cli.rs`, `src/bloco_incluir/processo_sintetico.rs`): substituir a trava exclusivamente sintética (`https://sei.test/sei`), adaptar ao formulário real observado no SEI (ex.: `bloco_interno_processos_pen1`, `bloco_reuniao_ciclo_pen1`), validar ao vivo nas instalações de treinamento e promover para produção.

## Adaptações necessárias e alinhamento do simulador

1. `ies documento criar --modelo NUMERO`: em `pen1` (`SEI 5.0`), `go` (`SEI 5.0`) e `ufrj` (`SEI 4.1.5`), o campo `txtProtocoloDocumentoTextoBase` é publicado sem o atributo `maxlength` (presente apenas na referência SEI 4.0.9); [src/documento_criar/modelo.rs](../../src/documento_criar/modelo.rs) aceita a ausência do atributo mantendo a conferência quando presente.
2. `ies documento criar --texto-padrao NOME [--confirmar]` e `--modelo NUMERO [--confirmar]`: `rdoTextoInicial=T|D`, `txtTextoPadrao`, `hdnIdTextoPadrao` e `txtProtocoloDocumentoTextoBase` no cadastro e no simulador ([crates/anti-ies/src/documentos.rs](../../crates/anti-ies/src/documentos.rs), [crates/anti-ies/src/documentos/trabalho.rs](../../crates/anti-ies/src/documentos/trabalho.rs)), com cobertura E2E em [tests/aies_documento_criar_cli/recusas.rs](../../tests/aies_documento_criar_cli/recusas.rs).
3. `ies bloco incluir BLOCO --processo NUP`: em `pen1`, `ufrj` e `go`, o `arvore_visualizar` envolve `objLupaBloco` em `function inicializar(){...}` e o `bloco_selecionar_processo` publica os radios em `name="chkInfraItem"`; o simulador [crates/anti-ies/src/bloco_detalhe.rs](../../crates/anti-ies/src/bloco_detalhe.rs) passou a emitir `chkInfraItem` como o SEI real.

## Resultados ao vivo por instalação

| Instalação | Origem / Unidade | `--texto-padrao` | `--modelo` | `bloco incluir --processo` | Status |
| --- | --- | --- | --- | --- | --- |
| `pen1` | `TESTE` (`043585/2026-08`) | PASS: prévia (6 req, id `10`) + confirm (9 req, SEI `0012672`), HTML conferido e texto padrão `10` excluído; negativo inexistente `TextoPadrao(NaoOferecido)` (6 req) | PASS: prévia (5 req) + confirm (8 req, SEI `0012673`); negativo `9999999` `NaoAplicado` (7 req) | PASS: interno `62` (4 prévia, 10 confirm, releitura OK, idemp 3 req) e reunião `64` (4 prévia, 10 confirm, releitura OK) | `PASS` |
| `pen2` | `TESTE` (`98290.000181/2026-06`) | PASS: id `6`, SEI `0002212`, HTML conferido, texto padrão `6` excluído | PASS: base `0002211` -> SEI `0002213` | PASS: interno `5` (4 prévia, 10 confirm, releitura OK, idemp 3 req) | `PASS` |
| `pen3` | `TESTE` (`98390.000129/2026-13`) | PASS: id `10`, SEI `0001110`, HTML conferido, texto padrão `10` excluído | PASS: base `0001109` -> SEI `0001111` | PASS: interno `8` (4 prévia, 10 confirm, releitura OK, idemp 3 req) | `PASS` |
| `pen4` | `TESTE` (`98490.000149/2026-66`) | PASS: id `11`, SEI `0000963`, HTML conferido, texto padrão `11` excluído | PASS: base `0000962` -> SEI `0000964` | PASS: interno `4` e reunião `5` + releitura + idemp (3 req) | `PASS` |
| `ufrj` | `PR-P` (`99079.901855/2026-51`) | PASS: id `167`, SEI `0003240`, HTML conferido, texto padrão `167` excluído | PASS: base `0003239` -> SEI `0003241` | PASS: interno `368` (`confirmado: true`, `alterado: true`, 10 req) + releitura `ies bloco 368` + idemp (3 req) | `PASS` |
| `go` | `CGE/GETEC-18153` (`202611867000200`) | PASS: id `100517`, SEI `8449042`, HTML conferido, texto padrão `100517` excluído | PASS: base `8449041` -> SEI `8449015` | PASS: interno `275413` e reunião `275407` + releitura + idemp (3 req) | `PASS` |
| `unb` | `https://sei.treinamento.unb.br/sei` | `NOT_RUN` | `NOT_RUN` | `NOT_RUN` | `NOT_RUN` (`Transporte(Rede)` no login) |

Observações adicionais:
- `ies documento criar-relacionada`: em sábado (`12/12/2026`), nenhuma das 6 instalações alcançáveis possuía documento pré-publicado com `publicacao_gerar_relacionada` e agendamentos só gravam datas futuras; a operação permaneceu restrita em `aprovada_em_treinamento() == false`.
- Em `src/origem_de_treinamento.rs`, `Escrita::DocumentoCriarTextoPadrao`, `Escrita::DocumentoCriarModelo` e `Escrita::BlocoIncluirProcesso` foram promovidas para uso em produção (`aprovada_em_treinamento() => true`).

