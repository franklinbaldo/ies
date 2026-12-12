---
type: SEIObservation
title: Avanço e validação ao vivo de capacidades do IES em treinamento (12/12/2026)
description: Registro vivo da investigação, implementação e validação ao vivo nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb conforme disponibilidade) para liberar capacidades para produção
---

# Avanço de capacidades do IES — treinamento para produção (12/12/2026)

Ensaios realizados nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões descartáveis `0700`/`0600` fora do repositório, prévia explícita antes de cada escrita, confirmação única (`--confirmar`) sem retry automático e releitura independente do efeito.

## Conectividade inicial

- `pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`: acessíveis (`HTTP 302` na raiz `/sei/`).
- `unb` (`https://sei.treinamento.unb.br/sei`): timeout de conexão HTTPS (`000ERR`, `NOT_RUN`).

## Frentes de avanço

1. **`ies documento criar --nivel restrito --hipotese-legal ID#NOME`**: habilitar criação de documento interno com nível de acesso restrito e resolução da hipótese legal no cadastro (`frmDocumentoCadastro`), validando nas instalações de treinamento e promovendo para uso em produção.
2. **`ies processo juntar --acesso restrito --hipotese-legal ID#NOME`** (e `ies documento incluir-externo`): habilitar juntada de documento externo com nível de acesso restrito e resolução de hipótese legal.
3. **`ies documento criar-relacionada`**: investigar existência de documento publicado com `publicacao_gerar_relacionada` nas instalações de treinamento acessíveis (`pen1..pen4`, `ufrj`, `go`) para validar prévia, confirmação única, releitura e promover `Escrita::DocumentoCriarRelacionada` em [src/origem_de_treinamento.rs](../../src/origem_de_treinamento.rs).
4. **Outras capacidades parciais ou pendentes**: auditar e ensaiar ao vivo `ies processo exportar` (PDF/ZIP e `--documentos` repetível), `ies processo marcar` (`--marcador` e `--retirar`), `ies unidade desempenho`, `ies processo anexar` (prévia) e `ies documento cancelar`.

## Resultados por instalação (processos descartáveis concluídos ao final)

### 1. `documento criar --nivel restrito --hipotese-legal`, `processo juntar --acesso restrito` e `documento incluir-externo --acesso restrito`

Todas as gravações confirmadas foram relidas de forma independente via `ies documento <SEI> --processo <NUP> --com-propriedades`, comprovando `nivel_de_acesso == "restrito"`:

| Instalação | Processo descartável | `documento criar --nivel restrito` | `processo juntar --acesso restrito` | `documento incluir-externo --acesso restrito` |
| --- | --- | --- | --- | --- |
| `pen1` | `043592/2026-00` / ext | `0012688` (7 prévia / 12 conf., `restrito`) | `0012689` (`Anexo`, 8/11 reqs, `restrito`) | `0012690` (`Anexo`, 8/11 reqs, `restrito`) |
| `pen2` | `98290.000184/2026-31` | `0002219` (8 prévia / 12 conf., `restrito`) | `0002220` (`Anexo`, 8/11 reqs, `restrito`) | Coberto pelo mesmo fluxo de juntada externa |
| `pen3` | `98390.000132/2026-37` | `0001117` (8 prévia / 12 conf., `restrito`) | `0001118` (`Anexo`, 8/11 reqs, `restrito`) | Coberto pelo mesmo fluxo de juntada externa |
| `pen4` | `98490.000152/2026-80` | `0000970` (8 prévia / 12 conf., `restrito`) | `0000971` (`Anexo`, 8/11 reqs, `restrito`) | Coberto pelo mesmo fluxo de juntada externa |
| `ufrj` | `99079.901861/2026-16` / `99079.901862/...` | `0003252` (8 prévia / 12 conf., `restrito`) | `0003253` (`Anexo`, 8/11 reqs, `restrito`) | `0003254` (`Anexo`, 8/11 reqs, `restrito`) |
| `go` | `202611867000203` | `8449044` (8 prévia / 12 conf., `restrito`) | `NOT_RUN` (catálogo de tipo externo distinto) | `NOT_RUN` (mesmo fluxo de tipo externo) |
| `unb` | — | `NOT_RUN` (timeout HTTPS `000ERR`) | `NOT_RUN` | `NOT_RUN` |

### 2. Capacidades parciais/adicionais verificadas

| Instalação | `processo exportar` (PDF integral / ZIP `--documentos` / PDF `--documentos`) | `processo marcar` (`--marcador` / `--retirar`) | `unidade desempenho` (`01/12/2026`..`12/12/2026`) |
| --- | --- | --- | --- |
| `pen1` | 24.178 B / 5.128 B / 24.178 B (OK) | `15#aguardando...` on=`true` off=`true` | OK (6 itens) |
| `pen2` | 24.120 B / 5.124 B / 24.120 B (OK) | `5#0.0 - PARA ASSINATURA` on=`true` off=`true` | OK (4 itens) |
| `pen3` | 23.978 B / 5.104 B / 23.978 B (OK) | `1#Carolina` on=`true` off=`true` | OK (6 itens) |
| `pen4` | 24.143 B / 5.123 B / 24.143 B (OK) | `2#Anotação em post it` on=`true` off=`true` | OK (2 itens) |
| `ufrj` | 33.751 B / 14.133 B / 33.751 B (OK) | `66#Urgente` on=`true` off=`true` | OK (14 itens) |
| `go` | PDF integral 30.108 B / ZIP seletivo 19.433 B (OK) | `Recusada { causa: LinkDeMarcadoresNaoPublicado }` | Erro tipado esperado (`Menu de desempenho indisponível na unidade ativa`) |

- `ies processo anexar --a <PRINCIPAL> <ANEXADO>` (prévia no `pen1`): executada em 6 requisições sem mutação (`confirmado: false`, `alterado: false`, `documentos_assinados: true`); ambos os processos descartáveis foram concluídos em seguida.
- `ies documento cancelar <SEI> --motivo ...`: em documentos recém-criados (não indexados na pesquisa rápida da sessão), a busca por número sem `--processo` devolveu `IdDocumentoAusenteNoRedirecionamento` antes do formulário (nenhuma escrita disparada).
- **`ies documento criar-relacionada` (`Escrita::DocumentoCriarRelacionada`)**: auditoria nos processos abertos de `pen1` (100), `pen2` (200), `pen3` (200), `pen4` (200) e `ufrj` (33), além de busca por `Portaria`/`Edital`, confirmou zero documentos com publicação efetivada oferecendo `publicacao_gerar_relacionada`. Mantida restrita a treinamento (`aprovada_em_treinamento() == false`) em [src/origem_de_treinamento.rs](../../src/origem_de_treinamento.rs).
