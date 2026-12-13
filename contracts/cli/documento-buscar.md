---
type: CommandContract
title: Buscar documento pela pesquisa Web do SEI
operation: documento.buscar
command: ies documento buscar [TERMO] [--texto TEXTO] [--numero-documento NUMERO] [--nome-na-arvore TEXTO] [--tipo-documental GERADOS|EXTERNOS|AMBOS] [--pagina N] [--tipo TIPO] [--assunto TEXTO] [--de DD/MM/AAAA] [--ate DD/MM/AAAA] [--json]
effect: read
implementation: partial
source_commit: db34008
---

# Busca de documento pela pesquisa Web (Refs #61, #56)

Quando houver outra página e o ID estiver disponível, a saída mostra o comando para abri-la,
como `ies documento buscar --continuar ID --pagina 2`. O ID recupera os
critérios da consulta, inclusive o escopo documental.
[Contrato de continuação de pesquisa](processo-buscar.md#continuar-uma-pesquisa)

`ies documento buscar [TERMO] [--texto TEXTO] [--numero-documento NUMERO] [--nome-na-arvore TEXTO] [--tipo-documental GERADOS|EXTERNOS|AMBOS] [--pagina N] [--json]` executa a mesma
pesquisa Web de [`ies processo buscar`](processo-buscar.md) (tela
`frmPesquisaProtocolo`, sessão de [`ies login`](sessao-login.md), sem
relogin, sem REST/SOAP), com a pesquisa **em documentos**. Sintaxe
aprovada pelo proprietário em 04/11/2026.

## Entrada

`TERMO` é texto opaco digitado no campo Protocolo (número SEI exato ou
parcial). Controles (CR, LF, tab…) são recusados **antes** de aparar
espaços (`termo_de_documento_contem_controle`); vazio é
`termo_de_documento_vazio`; os dois saem com 2 (erro do clap)
**antes** de ler a configuração. O termo não é normalizado (zeros à
esquerda e pontuação vão como digitados). `--pagina N` é inteiro ≥ 1.
Os argumentos de leitura de `ies documento DOC` (`--processo`,
`--versao`, `--saida`…) junto com `buscar` são
`opcoes_incompativeis_com_busca` (saída 2). `--unidade` é pré-condição
conferida no Controle.

## Extensão em desenvolvimento (#879)

O argumento posicional permanece protocolo. `--texto TEXTO` usa o
controle independente `q`, sem converter texto em número SEI. Sem
protocolo, envia-se o protocolo vazio, desde que exista texto, tipo ou
período efetivo. Um filtro de autocomplete, como `--assunto`, também
permite omitir o protocolo. Paginação isolada sai com código 2 antes da
configuração. Texto
vazio ou com controles também é recusado na borda. JSON conserva `termo`
(vazio se omitido) e acrescenta `texto` quando solicitado.

Para buscar uma frase exata, inclua aspas duplas no valor de `--texto`.
O IES envia as aspas no campo `q`, como na pesquisa Web do SEI. O campo
`texto` do JSON mostra o valor enviado.

No Bash e no PowerShell com passagem de argumentos moderna, envolva o
valor inteiro em aspas simples para preservar as aspas duplas.

```sh
ies documento buscar --texto '"plano de trabalho"'
```

No Windows PowerShell 5.1, use esta forma.

```powershell
ies documento buscar --% --texto "\"plano de trabalho\""
```

A derivação reutiliza o mesmo formulário e os filtros na paginação.
O replay do formulário e da resposta original GO (dois resultados) passou
na CI diagnóstica do SHA `42c84338`. O corpo original do POST não foi
preservado. O [manifesto histórico Todos](https://github.com/franklinbaldo/todos/blob/caabe699bcf13b61b12dc5863638c8d90c0155c1/tests/cassettes/sei/manifest.json)
registra o argumento da API histórica, com identidade do membro vinculada
por hash LF e commit de captura ao card GO; não registra os bytes de `q`
no POST. Os testes com `q` e paginação usam critérios sintéticos; não
demonstram paridade do POST real.

No anti-IES, a migração 0047 distingue as coortes por protocolo e `q`,
conservando os registros legados com `q` vazio. O perfil textual sintético
representado é `q` não vazio, com ou sem protocolo, documentos gerados e
recebidos e sem filtros adicionais. Uma página registrada nessa coorte
pode retornar suas identidades e faixa; zero explicitamente registrado
retorna `sem_resultado`. Coorte ou página desconhecida retorna 503, sem
inferir ausência nem reutilizar observações de protocolo ou de outro texto.
A combinação de texto com protocolo usa a mesma chave literal
`(termo, q)` da migração 0047: só observações dessa combinação
são usadas, sem fallback para número exato. Texto com série, período
ou outros filtros adicionais continua sem representação nesse perfil.
A extensão combinada tem E2E sintético próprio; não é replay do POST
original nem validação live.

O candidato inclui E2E sintético da CLI real com HTTPS, anti-IES e SQLite,
com oráculo independente dos campos enviados e do deslocamento de página,
textos distintos de mesmo total, zero explícito e observações ausentes.
A [CI oficial 47511331919](https://github.com/franklinbaldo/ies/actions/runs/47511331919)
no HEAD `f3d0fd60e8fec6eaece9c8cea05975739a50b77c` passou (7/7 jobs,
três testes nominais documentais); a [PR #949](https://github.com/franklinbaldo/ies/pull/949)
foi integrada em `687e146446896a8df71eefe41dc8828f0d1bfcf1` e a CI rápida
pós-merge passou. A base avançou materialmente antes da integração; a
validação oficial combinada da nova main é separada. Replay dos bytes do
POST original e validação live textual: NOT_RUN.

### Número próprio do documento (#879)

`--numero-documento NUMERO` preenche exclusivamente `txtNumeroDocumentoPesquisa`
quando o controle único editável de texto estiver publicado. É critério independente
do `TERMO` (protocolo SEI) e de `--texto` (`q`), inclusive sozinho. Preserva zeros,
pontuação e espaços significativos, recusa vazio e controles na CLI e respeita o
`maxlength` da tela em unidades UTF-16. O valor vai também no POST da página
seguinte. JSON acrescenta `numero_documento` somente quando solicitado; não
interpreta número próprio como identidade SEI.

No perfil sintético anti-IES, coortes positivas e negativas são identificadas
por `(termo, q, numero_proprio)` na mesma origem/cenário/unidade. Legados mantêm
número próprio vazio. Somente observação dessa chave exata, com os demais
critérios representados, pode sustentar resultado ou zero; coorte/página
não observada retorna 503, sem fallback por protocolo exato se houver número
próprio. Não há inferência sobre correspondência parcial ou exata no SEI real.

### Nome na árvore (#879)

`--nome-na-arvore TEXTO` é um critério documental independente que usa
`txtNomeArvoreDocumentoPesquisa`, inclusive sem protocolo, quando a tela
publica o controle editável. Preserva o texto, valida `maxlength` UTF-16 e
repete o critério no POST de paginação. JSON acrescenta `nome_na_arvore`.
A [tela histórica do Todos](https://github.com/franklinbaldo/todos/blob/caabe699bcf13b61b12dc5863638c8d90c0155c1/tests/paginas_reais/pesquisa_formulario.html)
publica o controle com `maxlength=50`; a referência de runtime o mantém
separado de protocolo, número e q. Testes de formulário são sintéticos.
No anti-IES a coorte inclui nome na árvore, número próprio, q e protocolo
como dimensões independentes, além da instalação, cenário e unidade. A
migração preserva registros anteriores com nome vazio. Coorte desconhecida
ou página não observada não é zero e não permite fallback por protocolo.
O PEN3 devolveu dois documentos para o número próprio `2` e zero
explícito para nome na árvore `2`. A gravação cobre a primeira
página dessas consultas. Em documentos externos, a busca por
nome na árvore `teste` retornou `documento_unico` em treinamento.
A bancada reproduz o 302 para o nome observado em externos,
na primeira busca e com os demais filtros vazios. Os pares de
IDs vêm do destino gravado. A mesma chave com uma lista ou
um zero registrado é recusada como contraditória.
[Captura e replay](../../docs/validacao-live/2026-12-07-pen3-numero-nome.md)

### Gerados e externos (#879, em desenvolvimento)

`--tipo-documental gerados|externos|ambos` seleciona as caixas
`chkSinDocumentosGerados` e `chkSinDocumentosRecebidos`, separadas de
`--tipo` (série). Sem a opção, preserva-se a seleção servida.
A opção isolada não constitui critério de busca. Quando explícita,
exige os dois controles checkbox únicos, habilitados e com valor S;
a página seguinte precisa repetir a seleção observada. JSON registra
`tipo_documental` quando solicitado. Derivação sintética, não replay
do POST original. A coorte SQLite inclui o escopo: registros legados
ficam em `ambos` por compatibilidade; nenhum subconjunto herda a coorte
ampla, zero ou fallback por protocolo. E2E sintético escrito para escopos
com o mesmo termo e total, página 2, zero e desconhecido; não é replay.

### Descrição e observação

`--descricao` e `--observacao` preenchem, respectivamente,
`txtDescricaoPesquisa` e `txtObservacaoPesquisa`. Eles permanecem
na combinação enviada ao avançar de página. Cada controle precisa
estar habilitado no formulário e respeitar o limite publicado.

O anti-IES usa as duas opções como partes distintas da chave de
cada consulta gravada. A busca combinada exige observação daquela
combinação. Isso inclui o recorte gravado de documentos gerados
por data de geração e órgão em Goiás. A página 2 por descrição
mantém a faixa observada mesmo sem linhas.
[Gravações e verificação](../../docs/validacao-live/2026-12-07-pesquisa-descricao-observacao.md)

## Fluxo e orçamento

Igual a `processo buscar` (mesmo link do menu, mesmas telas, mesmo
primitivo de formulário e transporte), com a derivação do POST em
documentos:

- `rdoPesquisarEm` = valor de `#optDocumentos` (nome `rdoPesquisarEm`);
- `chkSinDocumentosGerados` e `chkSinDocumentosRecebidos`: os servidos
  com `checked`, com o valor servido (as duas vêm marcadas nas sete
  instalações). `onSubmitForm()` exige ao menos uma: sem nenhuma marcada
  é `NenhumTipoDeDocumentoMarcadoNaTela`, sem POST;
- ocultos como servidos (`hdnIdAssinante` servido preenchido filtraria
  em silêncio: `AssinanteOcultoPreenchidoNaPesquisaEmDocumentos`),
  `selOrgaoPesquisa[]` com as opções servidas selecionadas,
  `sbmPesquisar` e `txtProtocoloPesquisa=TERMO`.

Sem autocomplete, a primeira página custa **2 requisições** com o link
guardado no índice ou **3** se a CLI precisar ler o Controle.
A página seguinte acrescenta um POST de `navegar(inicio)`.
O SEI pode conservar a página e os filtros na sessão.

## Saídas (JSON, saída 0)

Todas têm `resultado`, `termo` (aparado), `unidade` (do Controle),
`origem: "web"` e `requisicoes`.

- **302** para `procedimento_trabalhar` com `id_documento` decimal
  (observado nas sete instalações para o número SEI exato), conferido
  como em `processo buscar` e **nunca seguido**:
  `{"resultado":"documento_unico","documento":{"id":"…"},"processo":{"id":"…"}}`.
  Só os ids internos: número SEI e NUP não são inventados a partir do
  termo. 302 sem `id_documento` (a forma do processo) é
  `IdDocumentoAusenteNoRedirecionamento`.
- **200 com `table.pesquisaResultado`**: `{"resultado":"lista",
  "total_declarado":N,"faixa_observada":{"inicio":I,"fim":F},
  "linhas_ausentes_da_faixa":A,"documentos":[{"numero_sei":"…",
  "rotulo":"…","processo":"…","unidade":"…","inclusao":"dd/mm/aaaa",
  "anexo":false}]}`. Barra, faixa e
  contagem de linhas com as mesmas regras de `processo buscar`, inclusive
  `linhas_ausentes_da_faixa` (A) quando a tabela tem menos registros
  que a faixa escrita na barra.
  `numero_sei` e `processo` são opacos, como servidos; `rotulo` é o
  texto do link do documento (tipo e número na árvore). A linha exige uma
  unidade e uma data. O campo `inclusao` corresponde a "Inclusão:". Se a
  linha publica "Data:", a CLI retorna `data` no mesmo formato
  `dd/mm/aaaa`. O erro `InclusaoDoDocumentoAusente` indica que nenhum
  desses rótulos estava presente. O campo `anexo` identifica links
  `documento_download_anexo`.
- **200 com `div.pesquisaSemResultado`**: `{"resultado":"sem_resultado",
  "total_declarado":0,"documentos":[]}` (sem `faixa_observada`). Resposta
  observada para esta conta/unidade, **não** prova de inexistência.

## Linha de documento (forma observada)

Cada `tr.pesquisaTituloRegistro` tem `td.pesquisaTituloEsquerda` com o
`a.protocoloNormal` do processo (`procedimento_trabalhar` com
`id_procedimento` e `id_documento` decimais; `a.arvore` opcional com o
**mesmo** `href`) e um `a.protocoloNormal` do documento
(`documento_visualizar` com o mesmo `id_documento`, ou
`documento_download_anexo` com `id_anexo` decimal), e
`td.pesquisaTituloDireita` com um `a.protocoloNormal` de `href` idêntico
ao do documento, cujo texto é o número SEI. As linhas seguintes até o
próximo título trazem `td.pesquisaMetatag` para unidade, usuário e data.
O PEN3 mostra "Inclusão:". Em Goiás, a pesquisa por data de geração
mostrou "Data:". O usuário fica fora do JSON.

## Erros tipados (saída 1)

Os de `processo buscar` (link, tela, termo e `maxlength`, envio,
validação, 302, barra, paginação, transporte e
`BloqueioDeSegurancaDaInstalacao`), mais:

- tela: `opcao_de_documentos_ausente_na_tela`,
  `opcoes_de_documentos_repetidas_na_tela`,
  `opcao_de_documentos_sem_valor_na_tela`,
  `OpcaoDeDocumentosComNomeDiferenteDeRdoPesquisarEm`,
  `caixa_de_tipo_de_documento_ausente_na_tela`,
  `caixas_de_tipo_de_documento_repetidas_na_tela`,
  `caixa_de_tipo_de_documento_sem_valor_na_tela`,
  `NenhumTipoDeDocumentoMarcadoNaTela`,
  `AssinanteOcultoPreenchidoNaPesquisaEmDocumentos`;
- 302: `IdDocumentoAusenteNoRedirecionamento`,
  `IdDocumentoRepetidoNoRedirecionamento`,
  `IdDocumentoNaoDecimalNoRedirecionamento`;
- linha: `celula_do_titulo_do_documento_ausente_ou_repetida`,
  `LinhaDeDocumentoSemIdDocumentoNoLinkDoProcesso`,
  `link_do_documento_ausente_na_linha`,
  `links_do_documento_repetidos_na_linha`,
  `link_da_linha_de_documento_nao_reconhecido`,
  `LinkDoDocumentoDiferenteDoProcesso`,
  `NumeroSeiComLinkDiferenteDoDocumento`,
  `numero_sei_ausente_na_linha`, `rotulo_do_documento_ausente`,
  `metadado_do_documento_repetido`,
  `data_de_inclusao_fora_da_forma_observada`,
  `UnidadeDoDocumentoAusente` (sem "Unidade:" ou com valor vazio),
  `DataDoDocumentoForaDaFormaObservada`,
  `InclusaoDoDocumentoAusente` (sem "Inclusão:" nem "Data:"),
  `LinhaDaPesquisaForaDeUmRegistro`,
  `numero_sei_repetido_na_pesquisa`.

## Evidência e validação

- 26 respostas de pesquisa em documentos do acervo público (sete
  instalações) e as páginas de `pesquisa-paginas-*`; Todos
  (`documento.buscar` envia `rdoPesquisarEm=D` com o protocolo):
  [matriz](../evidencias/documento-buscar.md) e
  [decisão](../../docs/decisoes/documento-buscar.md).
- [Replay do acervo](../../docs/validacao-replay/2026-11-04-documento-buscar-acervo.md).
- [Superfície da CLI](../../tests/documento_buscar_web.rs).
- [Ensaio live na PEN3](../../docs/validacao-live/2026-11-04-documento-buscar.md),
  inclusive número SEI exato só de dígitos (302 → `documento_unico`).
- Live **PASS** na UnB 4.0.9 (pedaço de NUP e número SEI exato) e em GO
  5.0.3 (página de 9 linhas na faixa 1–10, `linhas_ausentes_da_faixa: 1`):
  [varredura UnB e GO](../../docs/validacao-live/2026-11-04-varredura-unb-go.md).
- [Varredura de 04/11/2026](../../docs/validacao-live/2026-11-04-varredura-ufrj-pen3-pen4.md):
  fragmento de NUP formatado (`lista`) e número SEI exato
  (`documento_unico`) **PASS** na UFRJ 4.1.5 e na PEN4; fragmento na PEN3.


## Filtros experimentais (#247)

As flags `--tipo TIPO`, `--assunto TEXTO`, `--de DD/MM/AAAA` e
`--ate DD/MM/AAAA` também são aceitas por `documento buscar`. O tipo
é o nome **exato** da série na lista `selSeriePesquisa` da própria tela;
período deriva de `txtDataInicio` e `txtDataFim`. A ausência de controle
é `CriterioNaoOferecidoPelaTela` sem POST; nome sem opção exata é
`TipoNaoOferecidoPelaTela`. A primeira página custa 2 requisições quando
o link da pesquisa já está no índice ou 3 quando a CLI lê o Controle.
Paginar ou consultar um autocomplete acrescenta uma requisição.

`--assunto` resolve e envia o ID publicado pelo autocomplete. A pesquisa
em documentos também aceita `--descricao`, `--observacao`, órgão e
unidade geradora, assinante, contato com papéis, até três geradores,
tramitações, tipo de data e faixa de valor quando servida.
[Opções compartilhadas](processo-buscar.md#opções-compartilhadas-da-pesquisa-web)

Na pesquisa documental com `--contato`, após conferir o eco da resposta
HTML, o JSON inclui `contato: {id, rotulo, papeis}`: ID lexical e papéis
em ordem interessado, remetente, destinatario, sem duplicatas. A saída
humana também identifica o contato e seus papéis. A chave é omitida em
302 sem eco e em pesquisas sem contato. A paginação mantém a conferência
do eco; não há requisições adicionais para publicar esses metadados.

### Recusas próprias dos filtros

- `CriterioNaoOferecidoPelaTela`: controle inexistente ou assunto sem ID resolvido.
- `TipoNaoOferecidoPelaTela`: lista sem a opção exata solicitada.
- `ControleDeFiltroAmbiguo`: campos ou opções repetidos.
- `AtributoDoFiltroIlegivel`: atributo HTML do filtro inválido.
- `valor_do_filtro_diferente_do_solicitado`: incompatibilidade na página seguinte (reservado à verificação de consistência).
- `data_da_pesquisa_invalida` e `periodo_da_pesquisa_invertido`: falhas de uso antes da configuração.

## Leitura completa (`--todas`)

`ies documento buscar ... --todas` (incompatível com `--pagina` e
`--continuar`) percorre todas as páginas sequencialmente preservando os
filtros solicitados, conferindo estabilidade de `total_declarado` e
continuidade da faixa, e devolve a lista completa com `faixa_observada`
de `1` até `total_declarado`, omitindo `continuacao` e `proxima_pagina`.
Consulte o detalhamento em [processo-buscar-todas.md](processo-buscar-todas.md).

