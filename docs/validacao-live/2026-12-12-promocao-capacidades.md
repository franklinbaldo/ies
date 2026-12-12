---
type: SEIObservation
title: Validação ao vivo e promoção de capacidades nas instalações de treinamento (12/12/2026)
description: Ensaios ao vivo em pen1, pen2, pen3, pen4, ufrj e go (unb em NOT_RUN por timeout de rede), corrigindo divergências do SEI real e promovendo escritas verificadas para produção
---

# Validação ao vivo — promoção de capacidades (12/12/2026)

Ensaios realizados nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), em sessões `0700` com arquivos `0600` fora do repositório: prévia explícita antes de cada escrita, no máximo um envio mutador com `--confirmar` (sem retry automático) e releitura independente antes da promoção em [src/origem_de_treinamento.rs](../../src/origem_de_treinamento.rs). Nenhum cookie, URL assinada, `infra_hash` ou credencial foi gravado ou publicado.

## Disponibilidade de `unb`

- `https://sei.treinamento.unb.br/sei`: **`NOT_RUN`** por falha externa de rede (`Transporte(Rede)` / timeout no acesso HTTPS), registrada conforme [src/origem_de_treinamento.rs](../../src/origem_de_treinamento.rs).

## Lote 1 — Catálogos de unidade (`grupo-acompanhamento`, `grupo-email`, `texto-padrao`)

Ciclo completo `criar` -> `alterar` -> `excluir` (sem resíduo) nas 6 instalações alcançáveis:

| Instalação | Unidade | `grupo-acompanhamento` (`criar`/`alterar`/`excluir`) | `grupo-email` (`criar`/`alterar`/`excluir`) | `texto-padrao` (`criar`/`alterar`/`excluir`) |
| --- | --- | --- | --- | --- |
| `pen1` | `TESTE` | **PASS** (id `9`) | **PASS** (id `7`) | **PASS** (id `9`; `8` da rodada inicial excluído) |
| `pen2` | `TESTE` | **PASS** (id `3`) | **PASS** (id `2`) | **PASS** (id `5`) |
| `pen3` | `TESTE` | **PASS** (id `6`) | **PASS** (id `3`) | **PASS** (id `9`) |
| `pen4` | `TESTE` | **PASS** (id `3`) | **PASS** (id `2`) | **PASS** (id `10`) |
| `ufrj` | `PR-P` | **PASS** (id `56`) | **PASS** (id `15`) | **PASS** (id `166`) |
| `go` | `CGE/GETEC-18153` | **PASS** (id `11157`) | **PASS** (id `2235`) | **PASS** (id `100516`) |
| `unb` | — | `NOT_RUN` (rede) | `NOT_RUN` (rede) | `NOT_RUN` (rede) |

### Achado corrigido no SEI real (Lote 1)

1. `texto-padrao criar` / `alterar` (`src/unidade_textos_padrao/criacao.rs`, `conferir_releitura`): ao enviar arquivo HTML com `\n` final (`<p>Modelo de ensaio IES</p>\n`), o SEI real (`pen1`, `id: 8`) gravou e devolveu `<p>Modelo de ensaio IES</p>` (removendo espaços/quebras nas extremidades). A comparação passou a normalizar `\r\n`/`\r` e comparar com `.trim()` nos dois lados.

Com as 9 operações validadas nas 6 instalações alcançáveis, `GrupoAcompanhamentoCriar`, `GrupoAcompanhamentoAlterar`, `GrupoAcompanhamentoExcluir`, `GrupoEmailCriar`, `GrupoEmailAlterar`, `GrupoEmailExcluir`, `TextoPadraoCriar`, `TextoPadraoAlterar` e `TextoPadraoExcluir` foram promovidas a `aprovada_em_treinamento() == true`.

## Lote 2A — Operações em processos e documentos com infraestrutura local/própria

Ensaios em processos descartáveis criados durante a sessão (sem reenvio automático em falhas):

| Instalação | Unidade | `ponto-de-controle` (`--ponto` / `--retirar`) | `documento alterar` | `documento comentar` | `documento incluir` | `documento mover` | `processo duplicar` | `documento excluir` | `processo excluir` |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `pen1` | `TESTE` | `PontosDeControleNaoOferecidos` | **PASS** (`0012624`) | **PASS** (`76`) | **PASS** (`0012626`, `0012627`) | **PASS** (`0012623`) | **PASS** (`043548/2026-91`) | **PASS** (internos) | **PASS** (`043549/2026-36`) |
| `pen2` | `TESTE` | `PontosDeControleNaoOferecidos` | **PASS** (`0002183`) | **PASS** (`10`) | **PASS** (`0002185`, `0002186`) | **PASS** (`0002184`) | **PASS** (`98290.000160/2026-82`) | **PASS** (internos) | **PASS** (`98290.000159/2026-58`) |
| `pen3` | `TESTE` | `PontosDeControleNaoOferecidos` | **PASS** (`0001087`) | **PASS** (`6`) | **PASS** (`0001089`, `0001090`) | **PASS** (`0001088`) | **PASS** (`98390.000112/2026-66`) | **PASS** (internos) | **PASS** (`98390.000111/2026-11`) |
| `pen4` | `TESTE` | `PontosDeControleNaoOferecidos` | **PASS** (`0000935`) | **PASS** (`10`) | **PASS** (`0000937`, `0000938`) | `MovimentacaoNaoOferecidaOuAmbigua` | **PASS** (`98490.000133/2026-53`) | **PASS** (`0000935`, `0000937`, `0000939`) | **PASS** (`98490.000131/2026-64`) |
| `ufrj` | `PR-P` | **PASS** (`1 - Iniciado` / `--retirar`) | **PASS** (`0003211`) | **PASS** (`77`) | **PASS** (`0003213`, `0003214`) | `MovimentacaoNaoOferecidaOuAmbigua` | **PASS** (`99079.901838/2026-13`) | **PASS** (`0003211`, `0003213`, `0003215`) | **PASS** (`99079.901837/2026-79`) |
| `go` | `CGE/GETEC-18153` | `PontosDeControleNaoOferecidos` | **PASS** (`8449000`) | **PASS** (`291`) | **PASS** (`8449021`, `8449020`) | **PASS** (`8449001`) | **PASS** (`202611867000178`) | **PASS** (`8449000`, `8449020`, `8449021`, `8449023`, `8449024`) | **PASS** (`202611867000174`) |
| `unb` | — | `NOT_RUN` (rede) | `NOT_RUN` (rede) | `NOT_RUN` (rede) | `NOT_RUN` (rede) | `NOT_RUN` (rede) | `NOT_RUN` (rede) | `NOT_RUN` (rede) | `NOT_RUN` (rede) |

### Achados corrigidos no SEI real (Lote 2A)

1. `processo excluir` e `documento excluir` (`src/tela_html/javascript/confirmacao_exclusao.rs`, `src/arvore_processo/excluir.rs`, `src/documento_excluir/confirmacao.rs`): no SEI 4.1/5.0 (`pen1`–`pen4`, `ufrj`, `go`), `arvore_visualizar` publica a URL de exclusão em variável JS top-level (`var linkExcluirProcesso = '...';` / `var linkExcluirDocumento = '...';`) e delega `excluirProcesso()` / `excluirDocumento()` ao arquivo `.js` externo, em vez de declarar a função inline de 5 linhas do SEI 4.0. O extrator léxico passou a aceitar ambas as formas ativas de nível raiz, preservando a recusa de declarações comentadas, inertes ou ambíguas.
2. `processo duplicar` (`src/processo_duplicar/confirmacao.rs`, `conferir_copia`): em instalações com numeração sequencial por tipo de documento (`go`: `"Despacho 81"` -> `"Despacho 82"`, `"Despacho 82"` -> `"Despacho 83"`), o rótulo da cópia no processo duplicado recebe o próximo número da sequência da unidade. A conferência passou a aceitar a mesma base tipológica com sufixo numérico sequencial distinto, mantendo a recusa quando o tipo base diverge.

Com as 8 operações validadas nas instalações que oferecem cada ação (`6/6` em alterar/comentar/incluir/excluir documento, duplicar/excluir processo; `4/4` onde `documento mover` é oferecido; `1/1` onde `ponto-de-controle` é oferecido), `ProcessoPontoDeControle`, `ProcessoDuplicar`, `ProcessoExcluir`, `DocumentoAlterar`, `DocumentoComentar`, `DocumentoExcluir`, `DocumentoIncluir` e `DocumentoMover` foram promovidas a `aprovada_em_treinamento() == true`.

## Lote 2B — Correspondência eletrônica e acesso externo

Ensaios com prévia, um único `--confirmar` e releitura independente (combinando rodadas em `4ce8e35` e nesta entrega):

| Operação / Instalação | `pen1` | `pen2` | `pen3` | `pen4` | `ufrj` | `go` | `unb` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `processo enviar-email` | **PASS** (`0012632`) | **PASS** (`0002191`) | Prévia **PASS** (`EnvioDeEmailIncerto` no POST) | **PASS** (`0000943`) | **PASS** (`0003218`/`0003220`) | **PASS** (`8449026`/`8449029`) | `NOT_RUN` (rede) |
| `documento enviar-email` | **PASS** (`0012633`) | **PASS** (`0002193`) | Prévia **PASS** (`EnvioDeEmailIncerto` no POST) | **PASS** (`0000945`) | **PASS** (`0003222`) | `CargoNaoOferecidoPelaTela` | `NOT_RUN` (rede) |
| `processo liberar-acesso-externo` | **PASS** (`id=18`) | **PASS** (`id=6`) | **PASS** (`id=10`, 200 HTML; `id=8` em erro SMTP posterior) | **PASS** (`id=2`/`id=3`) | **PASS** (`id=91`/`id=93`) | **PASS** (`id=526760`/`526761`) | `NOT_RUN` (rede) |
| `processo cancelar-acesso-externo` | **PASS** (`id=18`) | **PASS** (`id=6`) | **PASS** (`id=10`/`id=8`) | **PASS** (`id=2`/`id=3`) | **PASS** (`id=91`–`93`) | **PASS** (`id=526760`/`526761`) | `NOT_RUN` (rede) |
| `documento assinaturas-externas` (leitura) | **PASS** (`total: 0`) | **PASS** (`total: 0`) | **PASS** (`total: 0`) | **PASS** (`total: 0`) | **PASS** (`total: 0`) | **PASS** (`total: 0`) | `NOT_RUN` (rede) |

### Achados corrigidos no SEI real (Lote 2B)

1. `processo enviar-email` e `documento enviar-email` (`src/documento_email/web.rs`): no SEI 5.0 (`pen1`–`pen4`, `ufrj`, `go`), o `<select id="selDe">` publica `<option value="ORGAO/Nome <email@dom>">` e a Cloudflare ofusca apenas o texto visível; além disso, `arvore_visualizar` publica `var linkDocumentoEnviarEmail = '...';` em vez de `function enviarEmailDocumento(){`. A CLI passou a aceitar remetente por e-mail puro ou valor completo, enviar o `value` exato da `<option>` e reconhecer ambas as formas de link documental.
2. `documento assinaturas-externas` (`src/documento_assinaturas_externas.rs`): quando não há liberações, o SEI 5.0 omite `hdnInfraNroItens` e a `<table>` dentro de `divInfraAreaTabela` vazia; a leitura passou a devolver `total: 0` sem quebrar a exigência do total quando há tabela.
3. `processo acessos-externos` / `liberar-acesso-externo` (`src/processo_acessos_externos.rs` e `src/processo_acessos_externos/liberacao.rs`):
   - quando o nome do contato no SEI contém `@` (`ufrj`: `anderson.unir.cc@gmail.com<br/>teste@teste.gov.br`), a leitura confundia o nome com o e-mail da disponibilização (`destinatario()` passou a separar pelo `<br/>`/último token com `@`);
   - aceita resposta HTTP 200 HTML de `acesso_externo_disponibilizar` observada no `pen3` validando formulário/escopo antes da releitura independente.

Promovidas em `src/origem_de_treinamento.rs`: `ProcessoEnviarEmail`, `DocumentoEnviarEmail`, `ProcessoLiberarAcessoExterno` e `ProcessoCancelarAcessoExterno`.

## Lote 3 — Blocos, grupos de bloco e grupos de contatos (`grupo-bloco`, `grupo-contato`, `bloco anotar/retirar/alterar --para`)

| Instalação | `grupo-bloco` (`criar`/`alterar`/`excluir`) | `grupo-contato` (`criar`/`alterar`/`excluir`) | `bloco anotar` | `bloco alterar --para` | `bloco retirar` |
| --- | --- | --- | --- | --- | --- |
| `pen1` | **PASS** (id `9`) | **PASS** (id `2`) | **PASS** (`68`) | **PASS** (`68`, `TESTE_1_1`) | **PASS** (`68`) |
| `pen2` | **PASS** (id `3`) | **PASS** (id `1`) | **PASS** (`10`) | **PASS** (`10`, `TESTE_1_1`) | **PASS** (`10`) |
| `pen3` | **PASS** (id `2`) | **PASS** (id `6`) | **PASS** (`17`) | **PASS** (`17`, `TESTE_1_1`) | **PASS** (`17`) |
| `pen4` | **PASS** (id `2`) | **PASS** (id `2`) | **PASS** (`8`) | **PASS** (`8`, `TESTE_1_1`) | **PASS** (`8`) |
| `ufrj` | **PASS** (id `20`) | **PASS** (id `3`) | **PASS** (`501`) | **PASS** (`501`, `ADCENTRAL`) | **PASS** (`501`) |
| `go` | **PASS** (id `75`) | `MenuNaoOferecido` | **PASS** (`275414`) | **PASS** (`275414`, `ABC/ADG-05937`) | **PASS** (`275414`) |
| `unb` | `NOT_RUN` (rede) | `NOT_RUN` (rede) | `NOT_RUN` (rede) | `NOT_RUN` (rede) | `NOT_RUN` (rede) |

### Achados corrigidos no SEI real (Lote 3)

1. `bloco alterar --para` (`src/bloco_cli/destinos/cadastro.rs`, `src/bloco_cli/destinos/submissao.rs`): no SEI real (`frmBlocoCadastro`), o campo de descrição é `<textarea name="txaDescricao">` (além de `txtDescricao` em versões/fixtures anteriores), o formulário inclui `hdnInfraTipoPagina` e `action` não repete `id_bloco=` na query (enviado via `hdnIdBloco`). Ambos os módulos foram ajustados preservando a recusa quando `id_bloco` estiver presente e divergir.

Promovidas em `src/origem_de_treinamento.rs`: `GrupoBlocoCriar`, `GrupoBlocoAlterar`, `GrupoBlocoExcluir`, `GrupoContatoCriar`, `GrupoContatoAlterar`, `GrupoContatoExcluir`, `BlocoAnotar`, `BlocoRetirar` e `BlocoAlterarDestino`.

## Lote 4 — Assinatura externa documental, publicações e e-mail em documento externo (`liberar-assinatura-externa`, `cancelar-assinatura-externa`, `agendar-publicacao`, `cancelar-publicacao`)

| Operação | `pen1` | `pen2` | `pen3` | `pen4` | `ufrj` | `go` | `unb` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `documento assinar` | **PASS** (`0012628`, 5 req) | **PASS** (`0002188`, 5 req) | **PASS** (`0001092`, 5 req) | **PASS** (`0000940`, 5 req) | **PASS** (`0003216`, 5 req) | Prévia **PASS** (`selCargoFuncao` sem cargos na conta de treino) | `NOT_RUN` |
| `documento liberar-assinatura-externa` | Sem usuário externo cadastrado | Sem usuário externo cadastrado | Sem usuário externo cadastrado | Sem usuário externo cadastrado | **PASS** (`id=94`, 4 req + releitura) | **PASS** (`id=526762`, 4 req + releitura) | `NOT_RUN` |
| `documento cancelar-assinatura-externa` | — | — | — | — | **PASS** (`id=94`, 4 req + releitura) | **PASS** (`id=526762`, 4 req + releitura) | `NOT_RUN` |
| `documento enviar-email` | **PASS** (`0012635`, 5 req + releitura) | **PASS** (`0002195`, 5 req + releitura) | Prévia **PASS**; POST 403 WAF Cloudflare (`EnvioDeEmailIncerto`, 0 resíduo) | **PASS** (`0000947`, 5 req + releitura) | **PASS** (`0003224`, 5 req + releitura) | **PASS** no externo `8449031` (`8449032`, 5 req + releitura) | `NOT_RUN` |
| `documento agendar-publicacao` | `Portaria` `0012636` recusada por Imprensa Nacional | `ListaDePublicacoesNaoOferecida` (`Despacho`) | `ListaDePublicacoesNaoOferecida` (`Despacho`) | `ListaDePublicacoesNaoOferecida` (`Despacho`) | **PASS** (`0003216` em `15/12/2026`, 5 req + `listar-publicacoes`) | `ListaDePublicacoesNaoOferecida` (`Despacho` sem assinatura) | `NOT_RUN` |
| `documento cancelar-publicacao` | — | — | — | — | **PASS** (`id=23`, 3 req + releitura) | — | `NOT_RUN` |
| `documento criar-relacionada` | — | — | — | — | `O documento não oferece criação relacionada.` (apenas agendado) | — | `NOT_RUN` |

Promovidas em `src/origem_de_treinamento.rs`: `DocumentoLiberarAssinaturaExterna`, `DocumentoCancelarAssinaturaExterna`, `DocumentoAgendarPublicacao` e `DocumentoCancelarPublicacao`.

- **Permanece restrito ao treinamento (`exigir_origem`)**:
  - `documento criar-relacionada`: sem documento já efetivamente publicado nas instalações de treinamento durante o ensaio (`agendar-publicacao` em `12/12/2026`, sábado, também não publica de imediato).
  - `documento criar --texto-padrao` / `--modelo`: confirmação segue marcada como não implementada (`ConfirmacaoDeTextoPadraoAindaNaoDisponivel` / `ConfirmacaoDeModeloAindaNaoDisponivel`).
