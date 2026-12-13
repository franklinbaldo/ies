---
type: CommandContract
title: Buscar processo pela pesquisa Web do SEI
operation: processo.buscar
command: ies processo buscar [TERMO] [--pagina N | --todas] [--tipo TIPO] [--descricao TEXTO] [--observacao TEXTO] [--interessado TEXTO] [--assunto TEXTO] [--de DD/MM/AAAA] [--ate DD/MM/AAAA] [--json]
effect: read
implementation: partial
source_commit: fffbc5abd07d44ccef79b3c0e6872e0bdc39c18b
---

# Busca de processo pela pesquisa Web (Refs #58, #56)

Para percorrer todas as páginas em uma chamada, consulte [--todas](processo-buscar-todas.md).

## Continuar uma pesquisa

```sh
ies processo buscar --descricao "Revisão de contrato"
ies processo buscar --continuar ID --pagina 2
```

Quando houver outra página e o ID estiver disponível, copie o comando
mostrado. Com `--json`, `continuacao` contém o ID da busca e
`proxima_pagina` indica o destino. A CLI omite os dois campos na última
página ou quando o índice não consegue fornecer um ID válido. Se o ID
expirar durante a operação, a página já obtida continua na saída.

O ID vale por 24 horas a partir da emissão no mesmo perfil, instalação,
unidade e tipo de pesquisa. A CLI usa a sessão ativa e os filtros do
índice privado. Com `--pagina N`, o comando consulta a página escolhida.
Sem `--pagina`, usa a próxima página guardada para o ID.
Se o índice estiver indisponível, repita os filtros com `--pagina`.
Continuações concorrentes compartilham o ID quando a próxima página
coincide. Quando as páginas seguintes divergem, a chamada que encontrou
a divergência recebe outro ID e preserva a página guardada no original.

Sem relogin automático e sem REST/SOAP, `ies processo buscar TERMO
[--pagina N] [--json]` executa a pesquisa Web por protocolo com a sessão
dos arquivos privados gravados por [`ies login`](sessao-login.md)
(`IES_ORIGEM_FILE`, `IES_COOKIE_FILE`, `IES_URL_CONTROLE_FILE` ou
`IES_CONFIG_FILE`). O recorte offline `ies processo NUP
--resultado-pesquisa-file` foi aposentado em 04/11/2026 (decisão do
proprietário, [processo.obter](processo-obter.md)); respostas capturadas
passam pelos mesmos leitores no replay do acervo `pesquisa_web::acervo`
(`scripts/replay pesquisa_web::acervo`; não há `ies replay`).

## Entrada

`TERMO`, quando informado, é texto opaco (NUP inteiro ou parte do número), com as regras de
`NumeroProcesso`: controles recusados antes de aparar espaços, vazio e
`sei://` recusados, saída 2 (erro do clap) **antes** de ler a
configuração. Sem `TERMO`, informe um critério como `--tipo`,
`--assunto`, `--unidade-geradora`, `--descricao` ou `--de`.
Uma consulta sem critério sai com código 2 antes da configuração. Sem
termo, o formulário e a chave JSON `termo` usam texto vazio.
`--pagina N` é inteiro ≥ 1. Opções de leitura de
`ies processo NUP` (`--sem-documentos`, `--andamentos-completos`…) junto com
`buscar` são `opcoes_incompativeis_com_busca` (saída 2). `--unidade` é
pré-condição conferida em uma tela servida pelo SEI.

## Fluxo e orçamento

1. Use o link `protocolo_pesquisar` do índice privado na mesma instalação,
   sessão e unidade. Se a entrada não servir, leia o Controle e siga o link
   que o menu publicar.
2. Faça o **GET** da tela de pesquisa e confira o formulário e a unidade.
3. **POST** derivado como na [decisão](../../docs/decisoes/processo-buscar.md):
   ocultos como servidos, `rdoPesquisarEm` = valor de `#optProcessos`,
   `selOrgaoPesquisa[]` = opções servidas selecionadas, `sbmPesquisar` com
   o valor servido e `txtProtocoloPesquisa=TERMO`.
4. Com `--pagina N` (N > 1) numa lista: **um POST** de `navegar(inicio)`
   derivado da tela de resultado (ver Paginação).

Sem filtros que usam autocomplete, a primeira página custa 2 requisições
com o índice ou 3 se precisar ler o Controle. Em uma nova busca, a
paginação acrescenta um POST. Com --continuar, a próxima página custa
um POST quando a sessão, a unidade e a oferta guardada ainda conferem.
Se a oferta falhar, a CLI refaz a busca e conta todas as tentativas.

As linhas das páginas lidas podem alimentar o índice privado com o
NUP, o ID interno e o link assinado do próprio processo. O IES confere
a instalação e a unidade antes de guardar a oferta. Na mesma sessão,
`ies processo NUP` pode abrir esse link e confirmar o NUP na árvore,
sem repetir a pesquisa. O link permanece no índice privado.

## Saídas (JSON, saída 0)

Todas têm `resultado`, `termo` (como digitado, aparado), `unidade` (do
SEI), `origem: "web"` e `requisicoes`.

- **302** com `Location` para `procedimento_trabalhar` (interpretado,
  nunca seguido): `{"resultado":"processo_unico","processo":{"id":"…"}}`.
  O 302 só traz o `id_procedimento` interno; o número formatado **não** é
  inventado a partir do termo.
- **200 com `table.pesquisaResultado`**: `{"resultado":"lista",
  "total_declarado":N,"faixa_observada":{"inicio":I,"fim":F},
  "linhas_ausentes_da_faixa":A,"processos":[{"numero":"…"}]}`. Total e
  faixa vêm da barra `div.pesquisaBarraD` "Exibindo I - F de N" ou, quando a lista cabe numa
  página, "N resultados" (faixa `1 … N`, sem página 2); o singular não foi
  observado e falha fechado; o separador de milhar `.`
  só é aceito entre grupos de 3 dígitos (`1.234`), qualquer outra forma
  falha fechada. Com a faixa escrita na barra, as linhas lidas podem ser
  menos que `F - I + 1` (Goiás 5.0.3 omite registros do HTML): a lista
  publica as presentes e `linhas_ausentes_da_faixa` = `F - I + 1 -`
  lidas (0 quando completa), sem dizer que está completa. Mais linhas
  que a faixa, ou qualquer diferença com "N resultados", é
  `LinhasDaTabelaDiferentesDaFaixaDaBarra`. A paginação conta
  pela barra.
- **200 com `div.pesquisaSemResultado`** (sem tabela):
  `{"resultado":"sem_resultado","total_declarado":0,"processos":[]}`, sem a
  chave `faixa_observada` (nem `null`, nem `[]`). É uma **resposta observada**, não erro e **não**
  `processo_inexistente`: significa "a pesquisa não devolveu nada para esta
  conta/unidade", sujeito a permissões e restrições de acesso.

## Erros tipados (saída 1)

- `ValidacaoRecusadaPeloSei`: 200 com `txaInfraValidacao`; carrega
  `mensagem_do_servidor` saneada.
- `RespostaDaPesquisaNaoReconhecida`: 200 sem tabela, sem aviso de
  "sem resultado" e sem validação; também tabela e aviso juntos.
- `AvisoDeSemResultadoEBarraDeContagemNaMesmaResposta`: aviso de
  "sem resultado" com barra "Exibindo I - F de N" é ambíguo e não vira
  `sem_resultado`.
- Termo (antes de qualquer POST): `TermoAcimaDoMaxlengthDaTela`
  (mais unidades UTF-16 que o `maxlength` servido em
  `txtProtocoloPesquisa`), `MaxlengthDoTermoIlegivelNaTela`,
  `campos_do_termo_repetidos_na_tela`. Sem o campo `txtProtocoloPesquisa`
  ou sem `maxlength` publicado nele, a leitura falha antes do POST
  (`CampoDoTermoAusenteNaTela`, `MaxlengthDoTermoAusenteNaTela`): a tela
  deve publicar o limite, sem valor presumido.
- Link: `link_da_pesquisa_ausente_no_controle`,
  `links_da_pesquisa_repetidos_no_controle`,
  `LinkDaPesquisaComEnderecoAbsoluto`,
  `link_da_pesquisa_nao_reconhecido`.
- Barra: `barra_de_contagem_da_pesquisa_ausente`,
  `barras_de_contagem_da_pesquisa_repetidas`,
  `TextoDaBarraDeContagemForaDoFormato`,
  `NumeroDaBarraDeContagemForaDoFormato`,
  `FaixaDaBarraDeContagemImpossivel`,
  `LinhasDaTabelaDiferentesDaFaixaDaBarra`.
- Paginação: `pagina_da_pesquisa_fora_do_intervalo` (antes do POST de página),
  `HtmlDaRespostaParaPaginarAusente`, `RegraDeNavegacaoAusenteNoHtml`,
  `PaginadorDaPesquisaNaoPublicado`,
  `link_de_paginacao_da_pesquisa_fora_da_regra`,
  `ProtocoloDaTelaDeResultadoDiferenteDoPesquisado`,
  `RedirecionamentoAoPaginarAPesquisa`,
  `PaginaDaPesquisaSemResultadoAposPaginar`,
  `TotalDaPesquisaAlteradoAposPaginar`,
  `FaixaDaPesquisaDiferenteDaPaginaSolicitada`.
- Além das recusas existentes do formulário (`regras_formulario`,
  `ErroSubmissaoFormulario`), do 302 (`ErroRedirecionamentoDaPesquisa`),
  das linhas (`ErroResultadoPesquisa`) e do transporte (`status_http`).

### Bancada do NUP exato

O anti-IES modela o 302 por NUP integral formatado, quando há uma única
identidade no estado sintético da instalação e do cenário, pertencente à
unidade da sessão, com a seleção padrão de órgãos e sem filtros adicionais.
A CLI lê apenas o ID interno, sem seguir o redirecionamento (três
requisições). A ausência de registro, termo parcial, identidade ambígua,
outra unidade e combinação de filtros não constituem zero observado: a
bancada devolve dados insuficientes. Esta hipótese não simula o índice
ou as permissões do SEI real. O 302 original foi observado na
[UnB em 03/11/2026](../../docs/como-o-sei-funciona/pesquisa-de-protocolo.md).

## Paginação (regra observada)

O resultado publica `function navegar(inicio)`, que faz
`document.getElementById('hdnInicio').value = inicio;`, chama
`onSubmitForm()` e `document.getElementById('frmPesquisaProtocolo').submit();`
(sem botão no corpo), e links `javascript:navegar('K')` com K múltiplo do
tamanho da página. O IES exige essas duas linhas literais e todo link
`navegar('K')` com K decimal, múltiplo do tamanho e menor que o total.

- Tamanho da página = `F - I + 1` da barra da página 1 quando `F < N`
  (observado: 10). Páginas = ⌈N / tamanho⌉; com `F = N`, uma página.
- `--pagina 1` não envia POST extra. N > páginas (inclusive em
  `sem_resultado`, 0 páginas, e `processo_unico`, 1 página) é
  `pagina_da_pesquisa_fora_do_intervalo` **antes** do POST de página.
- O POST de página deriva da tela de resultado (mesmo formulário, termo
  servido igual ao pesquisado), sem `sbmPesquisar`, com
  `hdnInicio = (N - 1) × tamanho`. A resposta precisa ser lista com o
  mesmo total e faixa `inicio = hdnInicio + 1`,
  `fim = min(hdnInicio + tamanho, N)`.

## Links das linhas do resultado

Em cada página, cada linha da tabela tem um `a.protocoloNormal` com
`procedimento_trabalhar`; a UnB 4.0.9 publica também um `a.arvore` com o
**mesmo** `href` e repete o atributo `class` idêntico no
`a.protocoloNormal`. O processo já visitado pela sessão vem, na PEN3 e na
PEN4 5.0.4, com `class="protocoloNormal processoVisitado" …
class="protocoloNormal"` (visto ao vivo na PEN4 em 04/11/2026, que antes
saía `html_de_pesquisa_nao_interpretado`). O `class` repetido é aceito
quando **todas** as ocorrências contêm a classe procurada; `href`
diferente, mais de um `a.arvore` por linha ou uma ocorrência sem a classe
falham fechado.

Em Goiás, a linha cujo acerto é um **documento** do processo leva
`id_documento` no link do processo e mais dois `a.protocoloNormal`
(nome e número SEI do documento) que abrem `documento_visualizar`. Esses
links são aceitos só com uma `acao=documento_visualizar` e o **mesmo**
`id_documento` decimal do link do processo; senão,
`LinkDoDocumentoDaLinhaDiferenteDoProcesso`. A linha publica só o
número do processo; o documento não sai.

## Evidência e validação

- [Matriz Todos](../evidencias/processo-buscar.md) e ensaio estrutural da
  UnB 4.0.9 de 03/11/2026 (capturas privadas, só estrutura).
- [Parser e fluxo](../../src/pesquisa_web.rs), com testes de sequência de
  requisições por transporte injetável e
  [superfície da CLI](../../tests/processo_buscar_web.rs).
- [Replay do acervo](../../docs/validacao-replay/2026-11-04-processo-buscar-acervo.md)
  (04/11/2026): Controle, tela, envio e plano da página 2 das 52
  cassettes com a Pesquisa, nas sete instalações, pelas peças do comando.
- Ensaio live do comando IES: PASS na UnB e em GO
  ([03/11/2026](../../docs/validacao-live/2026-11-03-processo-buscar.md))
  e na PEN3 ([04/11/2026](../../docs/validacao-live/2026-11-04-processo-buscar.md));
  PEN1 responde `sem_resultado` até para NUP da unidade; PEN2: **NOT_RUN**.
- [Varredura de 04/11/2026](../../docs/validacao-live/2026-11-04-varredura-ufrj-pen3-pen4.md):
  UFRJ 4.1.5 PASS (dentro e fora da caixa, lista, `--pagina 2`; NUP
  gerado no dia sai `sem_resultado`); PEN4 PASS em NUP dentro e fora da
  caixa e `sem_resultado`, lista **FAIL → corrigido offline** (processo
  visitado), lista ao vivo depois da correção NOT_RUN.


## Filtros experimentais (#247)

`ies processo buscar [TERMO] [--pagina N] [--tipo TIPO] [--descricao TEXTO] [--observacao TEXTO] [--interessado TEXTO] [--assunto TEXTO]
[--de DD/MM/AAAA] [--ate DD/MM/AAAA]` preserva o termo e o fluxo
Web anterior. `--tipo` procura o texto **exato** de uma opção de
`selTipoProcedimentoPesquisa`, usando o seu `value` servido no mesmo
POST. `--de` e `--ate` usam `txtDataInicio` e `txtDataFim`, somente
quando presentes na tela. Datas inválidas e período invertido são entrada
inválida antes da rede. O preenchimento do formulário mantém o
[orçamento da busca](#fluxo-e-orçamento).

A CLI resolve `--assunto` pelo autocomplete publicado, com uma
requisição adicional, e envia o rótulo e o ID retornados.
Campos ausentes na tela são recusados. Tipo sem opção exata é
`TipoNaoOferecidoPelaTela`; controles repetidos ou valor diferente
na página seguinte são recusados. O ensaio live UnB/PEN3 para os novos
filtros está **NOT_RUN** nessas instalações.

### Opções compartilhadas da pesquisa Web

| Controle da Web | Opção da CLI |
| --- | --- |
| Órgão gerador | `--orgao-gerador ORGAO`, repetível, com nome exato ou ID da lista |
| Restringir por órgão | `--restringir-orgao` |
| Pesquisar em tramitações | `--em-tramitacoes` |
| Unidade geradora | `--unidade-geradora UNIDADE` |
| Assunto | `--assunto TEXTO` |
| Assinante | `--assinante PESSOA` |
| Contato e papel | `--contato PESSOA` e `--papel-contato interessado\|remetente\|destinatario`, repetível. Por padrão inclui os três papéis. `--interessado` seleciona apenas esse papel. |
| Usuários geradores | `--gerador USUARIO`, até três vezes |
| Data de inclusão ou data do processo/documento | `--tipo-data inclusao\|geracao`, com `--de` e `--ate` |
| Faixa de valor | `--valor-minimo 100,00` e, opcionalmente, `--valor-maximo 200,00`, quando a instalação oferece o campo |

Em processos, `--considerar-documentos` habilita `--texto`,
`--serie-documento`, `--numero-documento`, `--nome-na-arvore`,
`--assinante` e os valores mínimo e máximo.

Para buscar uma frase exata no conteúdo dos documentos do processo, use
`ies processo buscar --considerar-documentos --texto '"plano de trabalho"'`.
O IES transmite as aspas duplas ao SEI. Veja a
[sintaxe para Windows PowerShell 5.1](documento-buscar.md#extensão-em-desenvolvimento-879).

Cada autocomplete solicitado faz um POST de consulta. A primeira
página e a paginação reutilizam as mesmas identidades selecionadas. Para órgãos
explicitamente pedidos, os IDs lexicais da primeira tela são fixados e
comparados aos selecionados em cada resposta HTML, sem depender da ordem ou
do rótulo posterior. Um redirecionamento 302 não fornece esse eco.
Os formulários das sete instalações do acervo publicam os controles
de autocomplete. PEN1 e UnB omitem a faixa de valor nas gravações.
[Cassette de Goiás](../../cassettes/go/pesquisa-paginas-go--c4018448aa04.md) ·
[Cassette da UnB com autocomplete](../../cassettes/unb/documento-busca-autocompletar-unb--3dfc2c884999.md)

O anti-IES retorna 503 para combinações que as coortes sintéticas
existentes ainda não representam.

Na pesquisa processual com `--contato`, após conferir o eco de uma
resposta HTML, o JSON inclui `contato: {id, rotulo, papeis}` (ID lexical,
papéis em ordem interessado, remetente, destinatario, sem duplicatas).
A saída humana identifica o contato e seus papéis. Não há essa chave
em 302 sem eco; `--interessado` mantém sua chave legada e exclusiva.
A mudança não acrescenta consultas ao SEI.

### Recusas próprias dos filtros

- `CriterioNaoOferecidoPelaTela`: controle inexistente ou assunto sem ID resolvido.
- `TipoNaoOferecidoPelaTela`: lista sem a opção exata solicitada.
- `ControleDeFiltroAmbiguo`: campos ou opções repetidos.
- `AtributoDoFiltroIlegivel`: atributo HTML do filtro inválido.
- `valor_do_filtro_diferente_do_solicitado`: incompatibilidade na página seguinte (reservado à verificação de consistência).
- `data_da_pesquisa_invalida` e `periodo_da_pesquisa_invertido`: falhas de uso antes da configuração.

Busca exclusivamente por tipo/período (#874): hipótese sintética enquanto não houver captura original pertinente. A paginação reutiliza os critérios pedidos no mesmo formulário, sem novo caminho de transporte. O teste de compatibilidade externa depende de replay e validação próprios.

No anti-IES, hipótese de resultado negativo processual por tipo e/ou período: o catálogo de tipos da pesquisa é registrado separadamente do resultado e do cadastro. Somente uma chave explicitamente registrada (origem, cenário, unidade, ID do tipo e limites) devolve zero; combinação desconhecida permanece insuficiente, inclusive quando o tipo foi oferecido. Os testes TLS/CLI são sintéticos. Listas positivas e paginação usam faixas explícitas e identidades processuais do mesmo SQLite; uma página não registrada permanece desconhecida. O E2E sintético de página parcial e página ausente está escrito, mas ainda precisa ser executado; não comprova paridade externa.

### Descrição e observação (fatia experimental #874)

`--descricao` e `--observacao` são critérios textuais independentes do protocolo e de `q`. Recusam texto branco ou caracteres de controle antes da sessão, preservam espaços significativos e usam o `maxlength` UTF-16 publicado pelo formulário em cada POST. No anti-IES, a coorte persistida distingue descrição e observação exatas, inclusive espaços, dos demais critérios. Uma chave não registrada não herda resultado de período; páginas e zero explícito usam a chave integral. A hipótese sintética não comprova paridade externa. A fixture TLS positiva do cliente usa o formulário do anti-IES e um POST conferido com resposta 302 sintética; não representa uma coorte persistida. O controle negativo usa o anti-IES sem interceptar o POST. Ambos aguardam execução no CI. Não há captura POST original nem demonstração de paridade externa.

### Interessado (fatia experimental #874)

`--interessado TEXTO` é critério processual efetivo, inclusive sem TERMO.
Texto branco ou com controles é recusado antes da configuração (saída 2).
Na tela de pesquisa publicada pelo Controle, resolver o contato uma vez por
POST consultivo AJAX derivado da declaração servida, sem URL inventada.
Selecionar candidato único ou correspondência exata única de nome/código/sigla;
ambiguidade e ausência de sugestões são erros (saída 1), não pesquisa vazia.
O ID é textual, preservando zeros à esquerda. O candidato seleciona somente
o papel interessado, não remetente nem destinatário.

A resolução por AJAX acrescenta uma requisição à busca.
O POST de busca e o de paginação carregam o mesmo ID, rótulo e papel.
Toda resposta HTML precisa ecoar essa identidade antes de publicar resultados;
302 sem eco é recusado para esse filtro (o comportamento sem filtro não muda).
No JSON bem-sucedido, acrescentar `interessado: {id, rotulo, papel}`, com
`papel: "interessado"`; sem filtro, omitir a chave. A saída humana mostra o
rótulo resolvido. Zero processos é resposta observada, não inexistência.

Erros específicos: `ContatoNaoDeclarado`, `ContatoConsultaRecusada`,
`ContatoRespostaNaoReconhecida`, `ContatoNaoOferecido`, `ContatoAmbiguo`,
`ContatoEcoDivergente`; falhas de transporte e formulário continuam tipadas.

No simulador, consultas de autocomplete registradas e coortes processuais são
independentes. Consulta desconhecida ou coorte não registrada não significam
zero observado. IDs 007 e 7 são distintos. Forma do script, MIME, papel exclusivo,
eco estrito e unicidade do rótulo são hipóteses sintéticas, não confirmadas por
captura filtrada original. E2E TLS e replay ainda NOT_RUN no candidato.
