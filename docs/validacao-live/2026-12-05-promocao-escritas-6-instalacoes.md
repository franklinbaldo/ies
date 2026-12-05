---
type: SEIObservation
title: Validação ao vivo de 7 escritas em 6 instalações de treinamento (05/12/2026)
description: Ensaio ao vivo de bloco criar, grupo-envio criar, processo enviar múltiplos e --grupo, documento incluir-externo em lote, processo comentar e processo acompanhar --deixar em pen1, pen2, pen3, pen4, ufrj e go (unb em NOT_RUN por timeout de rede), promovendo essas escritas para produção
---

# Validação ao vivo — promoção de 7 escritas (05/12/2026)

Ensaio realizado após correções baseadas em cassettes oficiais e anti-IES para:
- `ies bloco criar --descricao ... --confirmar` (`Escrita::BlocoCriar`);
- `ies grupo-envio criar --nome ... --membro ... --confirmar` (`Escrita::GrupoEnvioCriar`);
- `ies processo enviar NUP --para SIGLA1 --para SIGLA2 [--manter-aberto] --confirmar` (`Escrita::ProcessoEnviarMultiplos`);
- `ies processo enviar NUP --grupo ID [--manter-aberto] --confirmar` (`Escrita::ProcessoEnviarGrupo`);
- `ies documento incluir-externo --processo NUP --arquivo A.pdf --arquivo B.pdf --tipo TIPO --confirmar` (`Escrita::DocumentoIncluirExternoLote`);
- `ies processo comentar NUP --texto ... --confirmar` (`Escrita::ProcessoComentar`, testado tanto com 0 comentários quanto com 1 comentário prévio);
- `ies processo acompanhar NUP --deixar --confirmar` (`Escrita::ProcessoAcompanharDeixar`, inclusive retirada do único acompanhamento com `302` para `acompanhamento_cadastrar`).

Protocolo: `login` por instalação em arquivos privados `0600` em pasta temporária removida ao final; prévia explícita antes de cada escrita; no máximo um `POST` mutador com `--confirmar` e sem retry automático; conferência independente por releitura (`bloco`, `grupo-envio obter`, `documento --saida` + SHA-256, `processo comentarios`, `processo acompanhar --deixar` e `aberto_em` em `processo enviar`). Nenhum cookie, URL assinada, `infra_hash` ou credencial foi gravado ou publicado.

## Disponibilidade de `unb`

- `https://sei.treinamento.unb.br/sei`: **`NOT_RUN`** por falha externa de rede (`000 Connection timed out after 15002 milliseconds`), registrada explicitamente conforme [src/origem_de_treinamento.rs](../../src/origem_de_treinamento.rs).

## Resultados por instalação alcançável

| Instalação | Unidade | Processos (NUPs) | `bloco criar` | `grupo-envio criar` | `enviar` múltiplos | `enviar --grupo` | `incluir-externo` lote | `comentar` (0 e 1) | `acompanhar --deixar` |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `pen1` | `TESTE` | `043518/2026-85`, `043519/2026-20` | **PASS** (bloco `65`) | **PASS** (grupo `6`) | **PASS** (`TESTE_1_1`, `TESTE_1_2`) | **PASS** (`--grupo 5`) | **PASS** (`0012555`, `0012556`; SHA-256 ok) | **PASS** (`72`, `73`) | **PASS** (id `40` retirado) |
| `pen2` | `TESTE` | `98290.000154/2026-25`, `98290.000155/2026-70` | **PASS** (bloco `8`) | **PASS** (grupo `5`) | **PASS** (`TESTE_1_1`, `TESTE_1_2`, 7 req) | **PASS** (`--grupo 5`, 11 req) | **PASS** (`0002177`, `0002178`; SHA-256 ok) | **PASS** (0→1 e 1→2; leitura ok) | **PASS** (retirado; prévia `ja_estava: true`) |
| `pen3` | `TESTE` | `98390.000104/2026-10`, `98390.000105/2026-64` | **PASS** (bloco `15`) | **PASS** (grupo `4`) | **PASS** (`TESTE_1_1`, `TESTE_1_2`, 7 req) | **PASS** (`--grupo 4`, 11 req) | **PASS** (`0001079`, `0001080`; SHA-256 ok) | **PASS** (0→1 e 1→2; leitura ok) | **PASS** (retirado) |
| `pen4` | `TESTE` | `98490.000127/2026-04`, `98490.000128/2026-41` | **PASS** (bloco `6`) | **PASS** (grupo `2`) | **PASS** (`TESTE_1_1`, `TESTE_1_2`, 7 req) | **PASS** (`--grupo 2`, 11 req) | **PASS** (`0000931`, `0000932`; SHA-256 ok) | **PASS** (0→1 e 1→2; leitura ok) | **PASS** (retirado) |
| `ufrj` | `FCC` | `99079.901818/2026-42`, `99079.901819/2026-97` | **PASS** (bloco `494`) | **PASS** (grupo `29`) | **PASS** (`ADCENTRAL`, `MACAE`, 7 req) | **PASS** (`--grupo 29`, 11 req) | **PASS** (`0003170`, `0003171`; SHA-256 ok) | **PASS** (0→1 e 1→2; leitura ok) | **PASS** (retirado) |
| `go` | `CGE/GETEC-18153` | `202611867000150`, `202611867000151` | **PASS** (bloco `275404`) | **PASS** (grupo `1198`) | **PASS** (`TESTE`, `CBM/GECONT-18149`, 7 req) | **PASS** (`--grupo 1198`, 11 req) | **PASS** (`8448606`, `8448640`; tipo `"Modelo para teste de numeração"`; SHA-256 ok) | **PASS** (0→1 e 1→2; leitura ok) | **PASS** (retirado) |

## Achados do SEI real corrigidos antes da promoção

1. `processo acompanhar --deixar` (`src/processo_acompanhar/exclusao.rs`, `fluxo/retirada.rs`): o `<script>` real inclui `function acaoExclusaoMultipla()` junto de `function acaoExcluir(...)`, além de `GET acompanhamento_gerenciar` retornar `302` para `acompanhamento_cadastrar` após a retirada do último item.
2. `processo comentar` (`src/processo_comentar_web.rs`): processos com 0 comentários redirecionam `GET comentario_listar` (`302`) para `comentario_cadastrar`; validando o destino assinado e o formulário, a inclusão do primeiro comentário passa e reconcilia pela releitura completa.
3. `grupo-envio criar` (`src/grupo_envio_cli/criar/identidade.rs`): `POST grupo_unidade_cadastrar` responde com `Location` contendo fragmento `#ID-<id>` (ex.: `...&id_grupo=6...#ID-6`); aceitar `#ID-<id>` consistente preserva a rejeição de fragmentos divergentes.

Com os 7 comandos validados em todas as instalações alcançáveis (`pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`), todas as variantes acima passam a `aprovada_em_treinamento() == true` em [src/origem_de_treinamento.rs](../../src/origem_de_treinamento.rs).
