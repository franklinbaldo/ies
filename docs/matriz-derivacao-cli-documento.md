---
type: Guide
title: Matriz de derivação dos comandos ies documento
description: Linhas da matriz de derivação para documento DOC, salvar, buscar e assinar, com a evidência live e o que falta em cada caminho
---

# Matriz de derivação — `ies documento *`

Parte da [matriz de capacidades](matriz-derivacao-cli.md), com evidências por cenário.
Veja também as [alterações de cadastro](matriz-derivacao-cli-documento-cadastro.md).

| Comando existente | Estado na main | Comportamento | Evidência e pendências | Referência |
| --- | --- | --- | --- | --- |
| `ies documento DOC [DOC ...]` | **PARCIAL WEB** (#60 fatias 1 a 3, #88), internos e externos; **PARCIAL LOCAL** com `--html-privado` | Pesquisa rápida do número SEI (4 req. com o `action` guardado, 5 pelo Controle) → tela → árvore conferida → GET do `Nos[i].src` assinado (`documento_visualizar`); texto (entidades decodificadas) e metadados (rótulo, tipo, ícone, processo, unidade); lote em sequência; `--saida` grava só a foto `DOC.vN.html` 0600, idempotente pelo SHA-256 (#207, substitui `DOC.txt`/`DOC.vN.txt` de #204 e a cópia com base e manifesto de #88), sem registro no índice; fatia 2: índice número SEI → processo/documento aprendido de toda árvore, caminho link da árvore (2) → link de trabalho (3) → entrada da lista branca com `id_documento` (4, aceite por instalação) → pesquisa rápida, palpite desmentido esquecido com uma queda, `--processo NUP`, pasta fechada aberta só se o documento não está à vista; fatia 3: externos pelo `.src` `documento_download_anexo` assinado (GET binário, PDF/TXT/HTML recebido, `IES_LIMITE_ANEXO_BYTES` 64 MiB, SHA-256, `--saida` → `DOC.pdf|txt|html` 0600 sem sobrescrever); `--versao N` pelo link assinado `documento_versao_listar` da barra do DOCUMENTO (G+2, conteúdo atual não pedido); `versao_atual` do rodapé servido "versão N" (0 GET a mais) ou da lista; foto sem rodapé pela lista (G+2), sem lista recusa tipada; `foto_local_divergente` antes da rede com `--versao N` e antes de gravar o lote; recusa tipada de sem acesso, cancelado, número diferente e inexistente | TXT ao vivo (HTML recebido PASS PEN1 e PEN4; PDF PASS UnB 4.0.9 com e sem `--saida`, 2 req., SHA-256 conferido, e PEN3/PEN4 frio e quente); outros tipos só depois de observados; parágrafos no texto; versões PASS PEN4 5.0.4 ([ensaio](validacao-live/2026-11-04-documento-versoes.md)); versões PASS [UnB 4.0.9](validacao-live/2026-11-04-varredura-unb-go.md) (`--versao 1` de 3, 4 req.; processo concluído ou aberto só em outra unidade não publica a lista → `lista_de_versoes_nao_publicada_na_arvore`), PEN3 e UFRJ 4.1.5; foto idempotente PASS [UnB 4.0.9](validacao-live/2026-11-05-documento-saida-idempotente.md) (segunda leitura sem gravação, mesmo SHA-256); foto de versão histórica e foto pela lista só sintéticas; PEN1 NOT_RUN. Live PASS UnB, UFRJ, PEN3, PEN4 ([varredura](validacao-live/2026-11-04-varredura-ufrj-pen3-pen4.md), [ensaio](validacao-live/2026-11-04-documento-obter.md), [replay](validacao-replay/2026-11-04-documento-obter-acervo.md)) | [contrato](../contracts/cli/documento-obter-web.md), [versões](../contracts/cli/documento-obter-versoes.md), [decisão](decisoes/documento-obter.md), [#60](https://github.com/franklinbaldo/ies/issues/60), [#88](https://github.com/franklinbaldo/ies/issues/88), [#207](https://github.com/franklinbaldo/ies/issues/207) |
| `ies documento salvar DOC` | **INTEGRADO** (#862, #978) | A CLI oferece prévia local e usa o editor clássico ou CKEditor 5 em origens autorizadas. Se a versão e a seção principal são comprovadas e uma seção vizinha diverge, a CLI informa `SecoesVizinhasNaoComprovadas` e sai com código 1. | O ensaio anterior da CLI passou nas sete instalações em 2026-11-20. Na sessão manual em GO de 2026-12-06, a releitura comprovou a versão 5 e a seção principal do POST original. Seis seções divergiram. O replay privado passou no Windows e classificou essa releitura como prova parcial. Falta comparar o HTML anterior à edição e rodar a CLI com a correção em treinamento. A edição de documento assinado é um cenário próprio. | [contrato](../contracts/cli/documento-salvar.md) · [ensaio anterior](validacao-live/2026-11-20-promocao-7-instalacoes.md) · [cassette GO e replay privado](validacao-live/2026-12-06-go-cassette-editor.md) · [PR #978](https://github.com/franklinbaldo/ies/pull/978) · [PR #980](https://github.com/franklinbaldo/ies/pull/980) |
| `ies documento buscar TERMO [--pagina N]` | **PARCIAL WEB** (#61) | Mesma Pesquisa de `processo buscar` em documentos (rádio D e caixas de tipo): GET+GET+POST, página N +1 POST; 302 com `id_documento` → `documento_unico` (só ids, "um acerto"); lista com `total_declarado`/`faixa_observada` e número SEI, rótulo, NUP, unidade, inclusão e anexo; `sem_resultado` saída 0. Replay do acervo: 28 respostas em documentos lidas (4 de GO com `linhas_ausentes_da_faixa`), 14/14 páginas conferidas | Live PASS PEN3 5.0.4 ([ensaio](validacao-live/2026-11-04-documento-buscar.md), [replay](validacao-replay/2026-11-04-documento-buscar-acervo.md)); número SEI exato só de dígitos ao vivo PASS na PEN3 (302 → `documento_unico`, zeros à esquerda opcionais); o bloqueio do Cloudflare não depende do termo; Live PASS UFRJ 4.1.5 e PEN4 5.0.4 (fragmento de NUP formatado e número SEI exato; [varredura](validacao-live/2026-11-04-varredura-ufrj-pen3-pen4.md)); Live PASS UnB 4.0.9 (pedaço de NUP, número SEI exato → `documento_unico`) e GO 5.0.3 (9 linhas na faixa 1–10, `linhas_ausentes_da_faixa: 1`; [varredura](validacao-live/2026-11-04-varredura-unb-go.md)); filtros (assunto, tipo, período) só com uso | [contrato](../contracts/cli/documento-buscar.md), [#61](https://github.com/franklinbaldo/ies/issues/61) |
| `ies documento buscar [TERMO]` com opções avançadas | **INTEGRADO** (#1004, #1018) | Filtra conteúdo, número próprio, nome na árvore, série, documentos gerados ou externos e critérios compartilhados com a pesquisa de processos. | A bancada reproduz o zero explícito, as duas páginas de gerados com órgão restrito em Goiás e as duas primeiras páginas de gerados no PEN3. Em Goiás, mantém a faixa das páginas parciais e publica o metadado `Data:` como `data`. Descrição e observação selecionam coortes independentes. A descrição por data de geração preserva a página 2 parcial em GO. No PEN3, descrição retorna lista e observação retorna zero na gravação. | [contrato](../contracts/cli/documento-buscar.md) · [formulários e ensaios](validacao-live/2026-12-06-pesquisa-avancada.md) · [POSTs gravados](validacao-live/2026-12-06-pesquisa-avancada-posts.md) · [HTML integral e paginação](validacao-live/2026-12-07-pesquisa-avancada-html.md) · [Descrição e observação](validacao-live/2026-12-07-pesquisa-descricao-observacao.md) |
| `ies documento buscar --tipo-documental gerados --tipo-data geracao --de DATA --ate DATA` | **INTEGRADO** na bancada (#1054) | O intervalo completo identifica a consulta sem exigir termo, descrição ou observação. A segunda página conserva o intervalo. | A CLI e o anti-IES conferem duas páginas e um zero explícito em outro intervalo sintético. As gravações examinadas de Goiás combinam as datas com critérios de texto. Replay e ensaio do período isolado seguem `NOT_RUN`. | [contrato](../contracts/cli/documento-buscar.md) · [PR #1054](https://github.com/franklinbaldo/ies/pull/1054) |
| `ies documento buscar --numero-documento NUMERO [--pagina N]` | **INTEGRADO** (#968), com captura no PEN3 | A CLI preenche o campo de número próprio publicado pelo formulário, preserva zeros iniciais e confere o valor na paginação. | Os testes da CLI contra o anti-IES cobrem a preservação do número, a segunda página e a diferença entre zero observado e consulta desconhecida. No PEN3, o número próprio `2` devolveu dois documentos em processos distintos. A CLI e o anti-IES reproduziram o cenário gravado. A segunda página continua coberta por teste sintético. | [contrato](../contracts/cli/documento-buscar.md) · [PR #968](https://github.com/franklinbaldo/ies/pull/968) · [replay geral](https://github.com/franklinbaldo/ies/actions/runs/47674579938) · [POSTs e HTML integrais](validacao-live/2026-12-07-pen3-numero-nome.md) |
| `ies documento buscar --nome-na-arvore TEXTO [--pagina N]` | **INTEGRADO** (#988), com gravações no PEN3 | A CLI usa o campo publicado de nome na árvore e preserva o critério na paginação. O anti-IES registra resultados por nome na árvore e por número próprio em campos independentes. | Os testes da CLI contra o anti-IES cobrem a segunda página, zero observado e consulta desconhecida. O POST por nome `2` em gerados retornou zero explícito no PEN3. A CLI e o anti-IES reproduziram a resposta. Em externos, `teste` retornou um documento por 302. A CLI confirmou o resultado em treinamento e contra o anti-IES. A paginação de listas por nome segue sem captura. | [contrato](../contracts/cli/documento-buscar.md) · [PR #988](https://github.com/franklinbaldo/ies/pull/988) · [replay geral](https://github.com/franklinbaldo/ies/actions/runs/47689071151) · [POSTs e HTML integrais](validacao-live/2026-12-07-pen3-numero-nome.md) |
| `ies documento assinar DOC [--cargo TEXTO] [--confirmar]` | **PARCIAL WEB** (#174); `--confirmar`: escrita remota | Prévia: árvore + tela do documento + tela de assinatura, sem POST (5 req. a frio com `--processo`); `ja_assinado_pela_sessao` sai 0 sem escrita; `--confirmar` com `--cargo` exato e senha de `IES_CREDENCIAIS_FILE`: um POST `frmAssinaturas` e verificação pela caneta ASSINATURA da árvore (7 req.); [replay](validacao-live/2026-11-04-documento-assinar.md) 77/77 assinaturas | Live: prévia PASS PEN1 5.0.4; escrita **PASS** PEN1 5.0.4 e UnB 4.0.9 (Despachos do ensaio 0012327 e 0012128: prévia, `--confirmar` com 5 req., caneta na leitura, `ja_assinado_pela_sessao` depois; [escrita](validacao-live/2026-11-04-documento-assinar-escrita.md)); saída 1 e senha recusada não provocadas; documento com dois assinantes nunca observado (recusado) | [contrato](../contracts/cli/documento-assinar.md), [decisão](decisoes/documento-assinar.md) |

| `ies documento criar --processo NUP --tipo TIPO [--descricao TEXTO] [--nivel publico] [--confirmar]` | **PARCIAL WEB** (#246, PR #248 integrada) | A CLI seleciona o tipo, oferece prévia e confirma com um POST e releitura da árvore. A bancada verifica o orçamento de cinco GETs na prévia e seis GETs mais um POST na confirmação. | O ensaio histórico de 2026-11-10 passou nas sete instalações de treinamento com releitura do documento criado. O replay usou o ZIP de GO. Demais níveis de acesso seguem pendentes. | [contrato](../contracts/cli/documento-criar.md) · [decisão](decisoes/documento-criar.md) · [ensaio em treinamento](validacao-live/2026-11-10-escritas-em-lote-7-instalacoes.md) · [#246](https://github.com/franklinbaldo/ies/issues/246) |
| `ies documento cancelar DOC --motivo TEXTO [--confirmar]` | **PARCIAL WEB** (#273; fatia da PR #282) | Ação assinada da barra específica do documento, prévia sem escrita, um único POST `frmDocumentoCancelar`, leitura nova de `documento_cancelado` e motivo; testes sintéticos de transporte (4 requisições prévia, 6 escrita a frio por `--processo`) | Replay do acervo e validação live em GO/UFRJ/PEN3 **NOT_RUN**; UnB não publicou ação observada; nunca produção | [contrato](../contracts/cli/documento-cancelar.md), [decisão](decisoes/documento-cancelar.md), [#273](https://github.com/franklinbaldo/ies/issues/273), [PR #282](https://github.com/franklinbaldo/ies/pull/282) |

## Papéis de contato na pesquisa documental

O replay do PEN3 confere a seleção de documentos, as três caixas de
papel e as respostas do autocomplete com sete opções e zero. O teste
deriva uma submissão com dois papéis a partir dos controles do
formulário. O anti-IES registra cada uma das sete combinações de
papéis separadamente. O teste da CLI confirma a segunda página com
dois papéis e o zero explícito com outro papel. Falta gravar a consulta
com o contato selecionado e a leitura dos resultados correspondentes.
[PR #1070](https://github.com/franklinbaldo/ies/pull/1070) ·
[PR #1071](https://github.com/franklinbaldo/ies/pull/1071) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47825383005) ·
[Replay do PEN3](https://github.com/franklinbaldo/ies/actions/runs/47827861658)

## Publicações de um documento

`ies documento listar-publicacoes DOC` abre a ação oferecida na
barra do nó pedido. A CLI confere as identidades na árvore, no
formulário e na tabela. O replay de uma publicação passou com o
HTML original da UFRJ. A CLI em treinamento segue `NOT_RUN`.
[Contrato](../contracts/cli/documento-listar-publicacoes.md) ·
[PR #1074](https://github.com/franklinbaldo/ies/pull/1074) ·
[Replay da UFRJ](https://github.com/franklinbaldo/ies/actions/runs/47825240697)

## Movimentação entre processos

`ies documento mover DOC --para NUP --motivo TEXTO --confirmar`
encontra o documento pela árvore ou pela pesquisa rápida. A confirmação
faz um POST e relê as árvores da origem e do destino. A bancada confirmou
a mudança de processo, o vínculo de saída e a preservação do ID, número
e bytes do PDF externo. Também verificou a recusa para documento nativo
e destino na própria origem, a reversão em caso de falha no SQLite e
a ausência de repetição do POST quando a releitura falha.

O replay de Goiás observou a movimentação de um TXT externo. A gravação
inclui o formulário e as releituras. O envio é derivado da tela, pois o
corpo original do POST está ausente. O teste do PDF usa dados sintéticos.
Ensaio da CLI em treinamento `NOT_RUN`.
[Contrato](../contracts/cli/documento-mover.md) ·
[PR #1073](https://github.com/franklinbaldo/ies/pull/1073) ·
[PR #1136](https://github.com/franklinbaldo/ies/pull/1136) ·
[Replays de Goiás](https://github.com/franklinbaldo/ies/actions/runs/47871624542) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47871635188)

## Cache local padrão (#236)

A leitura de cada documento grava representação integral por host,
número SEI, versão observada e SHA-256, independentemente de `--saida`.
Sem versão observada, usa `x-` e não faz GET adicional apenas para
construir o nome. `--sem-cache` e `IES_CACHE_DOCUMENTOS=0` desligam
a persistência. `--saida` é cópia opcional, com link físico ou
fallback privado. JSON inclui `cache` e `crc_rodape`.
A validação ao vivo segue NOT_RUN até ensaio autorizado.

## Histórico de assinaturas externas

`ies documento assinaturas-externas DOC` lê o gerenciamento ofertado
no nó da árvore. O replay da UFRJ confere a identidade do documento,
a mesma liberação antes e depois do cancelamento gravado e a recusa
da tela sem total publicado. O ensaio da CLI em treinamento segue
`NOT_RUN`.
[Contrato](../contracts/cli/documento-assinaturas-externas.md) ·
[PR #1084](https://github.com/franklinbaldo/ies/pull/1084) ·
[Replay da UFRJ](https://github.com/franklinbaldo/ies/actions/runs/47829228261)

## Comentários de um documento

`ies documento comentarios DOC` segue a oferta do nó documental
na árvore e valida a relação no formulário. O replay da UFRJ lê um
comentário da coleção ativa e também uma lista vazia. Na lista vazia,
a CLI segue o redirecionamento ao cadastro e confere a identidade
do processo e da relação sem enviar o formulário. O ensaio da CLI
em treinamento segue `NOT_RUN`.
[PR #1088](https://github.com/franklinbaldo/ies/pull/1088) ·
[PR #1094](https://github.com/franklinbaldo/ies/pull/1094) ·
[Replay da UFRJ](https://github.com/franklinbaldo/ies/actions/runs/47834556887)

## Cadastrar comentário documental

`ies documento --processo NUP comentar NUMERO --texto TEXTO` abre o formulário da relação documental. A confirmação envia um POST e relê o mesmo documento para conferir o ID do comentário, o texto e os itens anteriores. O replay de Goiás cobre oferta vazia, cadastro, aceite e releitura. O corpo original do POST está ausente. Na bancada, os comentários de outro documento permanecem iguais. Ensaio em treinamento `NOT_RUN`.

[PR #1147](https://github.com/franklinbaldo/ies/pull/1147) · [Replay de Goiás](https://github.com/franklinbaldo/ies/actions/runs/47864812942) · [Suíte Rust](https://github.com/franklinbaldo/ies/actions/runs/47864831272)

## Enviar documento por e-mail

`ies documento --processo NUP enviar-email DOC` oferece prévia e,
com `--confirmar`, envia o formulário e relê o histórico do processo.
O replay do PEN1 distingue a resposta recusada da aceita e identifica
um novo andamento de correspondência. A bancada registra esse
andamento em SQLite, com destinatário sintético.

O corpo original do POST, a entrega ao destinatário e o ensaio da CLI
em treinamento seguem sem verificação.
[Contrato](../contracts/cli/documento-enviar-email.md) ·
[PR #1178](https://github.com/franklinbaldo/ies/pull/1178) ·
[Replay PEN1](https://github.com/franklinbaldo/ies/actions/runs/47890508305) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47890521034)

## Cancelar agendamento de publicação

`ies documento cancelar-publicacao DOC --publicacao ID` oferece a
prévia do agendamento. A confirmação deriva um POST da oferta e
relê a árvore para verificar que o mesmo documento volta a oferecer
agendamento. O replay da UnB cobre o caso com um agendamento.
O corpo original do POST e o ensaio em treinamento seguem sem verificação.

A bancada verificou que o documento e o agendamento vizinho permanecem
no SQLite. Um novo agendamento recebe outro identificador.
[CLI #1175](https://github.com/franklinbaldo/ies/pull/1175) ·
[Bancada #1191](https://github.com/franklinbaldo/ies/pull/1191) ·
[Replay da UnB](https://github.com/franklinbaldo/ies/actions/runs/47896612909) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47896622815)

## Agendar publicação

`ies documento agendar-publicacao DOC --data DATA --resumo TEXTO` consulta
o formulário do documento. A confirmação usa o veículo inicial ofertado,
envia um POST e verifica a nova linha na lista de publicações.

O replay da UnB verifica a oferta, o redirecionamento e a releitura. O corpo
original do POST não foi preservado. A bancada verificou o ciclo completo
de agendar, cancelar e reagendar, com novo identificador. Ensaio da CLI em
treinamento `NOT_RUN`.
[CLI #1187](https://github.com/franklinbaldo/ies/pull/1187) ·
[Bancada #1203](https://github.com/franklinbaldo/ies/pull/1203) ·
[Replay UnB](https://github.com/franklinbaldo/ies/actions/runs/47900763909) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47897809347/job/146905191283)

## Excluir documento

`ies documento --processo NUP excluir DOC` consulta a oferta de exclusão.
Com `--confirmar`, a CLI confere a ação ativa do documento, envia um GET
e verifica a ausência na árvore relida. O replay da UnB verificou a URL
da oferta e a releitura. A bancada confirmou a preservação dos vizinhos
e a recusa de documentos cancelados ou com ciência registrada. Ensaio da
CLI em treinamento `NOT_RUN`.
[Contrato](../contracts/cli/documento-excluir.md) ·
[PR #1197](https://github.com/franklinbaldo/ies/pull/1197) ·
[Replay UnB](https://github.com/franklinbaldo/ies/actions/runs/47902642896) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47905117346/job/146927538418)
