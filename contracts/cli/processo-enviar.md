---
type: CommandContract
title: Enviar o processo a uma ou mais unidades de destino
operation: processo.enviar
command: ies processo enviar NUP --para SIGLA [--para SIGLA ...] [--manter-aberto] [--remover-anotacoes] [--confirmar]
effect: write-process-state
implementation: partial
---

# `ies processo enviar NUP --para SIGLA [--para SIGLA ...] [--manter-aberto] [--remover-anotacoes] [--confirmar]` (Refs #173, #333)

Envia (tramita) o processo da **unidade da sessão** a **uma ou mais** unidades de
destino, uma vez e por pedido explícito, pelo link "Enviar Processo" que a
barra do nó `PROCESSO` da árvore publica. Estrutura observada em
[envio do processo](../../docs/como-o-sei-funciona/envio-do-processo.md);
a verificação é a situação `aberto_em` que
[`ies processo NUP`](processo-obter-situacao.md) já lê.

Segue as invariantes de escrita do [contrato da CLI](../cli.md) e as peças
de [`processo concluir`](processo-concluir.md) (abertura, cookie, tela antes
da escrita, leitura de verificação). Saídas 0 sucesso, 1 falha, 2 uso
inválido, 3 escrita não confirmada. Só a Web, a mesma sessão; nenhuma URL montada:
o link da barra, o `action` da tela e a URL do autocomplete que o script
da tela declara.

## Entrada

- `NUP`: o de `ies processo NUP`; inválido sai com 2 (erro do clap)
  antes de qualquer arquivo ou requisição.
- `--para SIGLA`: uma ou mais ocorrências, como o autocomplete da tela a
  publica (`SIGLA - Nome`). Cada sigla vazia, com caractere de controle ou com mais
  de 100 caracteres: 2, antes de qualquer arquivo. A confirmação com múltiplas
  ocorrências permanece restrita ao treinamento até validação própria.
  Resolver todos os destinos antes de qualquer escrita; deduplicar por ID.
  Para dois ou mais destinos distintos, a saída usa `destinos` (lista);
  para um único destino, mantém `destino` (objeto) e o formato legado.
- `--grupo ID` (confirmação em treinamento, #875): ID lexical publicado na página
  observada de grupos da unidade atual. Aceita grupo sem `--para` ou união
  com destinos explícitos; `--confirmar` exige treinamento antes da rede
  (saída 1 fora dele, mesmo sem `--para`). Usa o leitor de `grupo-envio obter`, sem paginação automática;
  exige membros não vazios com sigla reconhecível em `SIGLA - Nome`.
  Resolve membros antes dos destinos explícitos e exige cada par ID/sigla
  no autocomplete antes de limpeza/envio, preservando zeros e deduplicação por ID.
  A unidade do grupo deve ser a do processo. JSON acrescenta `grupo_id`;
  prévia sugere confirmação só em treinamento. A abertura segue o passo 1.
  A prévia não congela a composição; a confirmação consulta o grupo novamente.
  A releitura preserva unidades preexistentes (exceto a origem se fechada);
  perda implica `UnidadesPreexistentesAusentesAposEnvio`. E2E sintético não atesta produção.
- `--manter-aberto`: marca "Manter processo aberto na unidade atual"
  (`chkSinManterAberto=on`). Sem ele, a caixa vai como servida (desmarcada).
- `--remover-anotacoes`: na **prévia**, escolhe o checkbox real
  `chkSinRemoverAnotacoes`, quando habilitado na tela de envio. Se ausente,
  mas a barra oferecer `anotacao_registrar` e o formulário do mesmo processo
  for legível, planeja limpar `txaDescricao` antes do envio; sem ambos os
  caminhos, recusa com `RemocaoDeAnotacoesNaoOferecida`.
  `--confirmar` com checkbox é admitido somente quando a tela de anotações
  da mesma origem foi oferecida e lida, permitindo releitura independente.
  A alternativa `limpar_anotacao` salva `txaDescricao=""` uma única vez
  se houver anotação, exige releitura independente do texto vazio **antes**
  de enviar, e só então tramita. Com texto já vazio, dispensa a gravação da
  anotação. A leitura de `aberto_em` comprova tramitação, não exclusão
  de anotações. PASS nas sete instalações, sem anotação preexistente:
  [cobertura de 10/11/2026](../../docs/validacao-live/2026-11-10-cobertura-7-instalacoes.md).
  A prévia consulta o formulário `anotacao_registrar` da própria origem
  e expõe `anotacao_antes` como `true` (texto presente) ou `false` (campo
  vazio). Sem o link de `anotacao_registrar` na barra, a remoção é recusada
  (`RemocaoDeAnotacoesNaoOferecida` na prévia, `RemocaoDeAnotacoesSemVerificacao`
  com `--confirmar`), pois a presença antes não pode ser lida. Essa primeira
  leitura **não prova a remoção posterior**.
- `--unidade SIGLA` (global): conferida na tela do processo.
- `--confirmar`: envia. Sem ele, só prévia.

## Comportamento

1. **Abre o processo** como [`processo concluir`](processo-concluir.md)
   (sem o link guardado da árvore, que não publica a unidade).
   Mesmo na prévia, pode revalidar a sessão (POST) ou registrar recebimento no SEI.
2. **Lê a situação** (`aberto_em`) e o **link da barra**
   (`<a href="controlador.php?acao=procedimento_enviar&…">`, conferido
   como endereço assinado do mesmo processo).
3. **Decide antes de pedir a tela**:

| Situação lida | Barra | Resultado |
| --- | --- | --- |
| não lida | qualquer | 1, `SituacaoDoProcessoNaoLidaAntesDeEnviar` (`motivo`) |
| sem a unidade da sessão | sem enviar | 1, `ProcessoNaoAbertoNaUnidadeDaSessao` |
| sem a unidade da sessão | com enviar | 1, `UnidadeDaSessaoAusenteDaSituacao` |
| com a unidade da sessão | sem enviar | 1, `EnvioNaoPublicadoNaBarra` |
| com a unidade da sessão | link recusado | 1, subcódigo da barra |
| com a unidade da sessão | link | segue |

4. **GET da tela "Enviar Processo"** (o link da barra). Mostrar a tela não
   grava nada (observado: o histórico depois de duas telas e duas
   consultas só tem a criação e o "Processo remetido"). A tela é conferida
   (abaixo); fora da forma, 1 sem POST.
4a. Com `--remover-anotacoes`, se a barra publicar o link assinado
   `anotacao_registrar` do mesmo processo, faz **um GET de leitura** do
   `frmAnotacaoCadastro`, confere o `hdnIdProtocolo` contra o processo
   aberto e lê a presença do texto de `txaDescricao`. Link não publicado
   não equivale a anotação ausente. Tela de outro processo, campos
   ambíguos ou GET recusado interrompem a prévia antes do autocomplete.
5. **Consulta do autocomplete** (`unidade_auto_completar_envio_processo`,
   POST ao `controlador_ajax.php`, URL do `infraAjaxAutoCompletar` da
   tela): o corpo do `prepararExecucao` servido, `palavras_pesquisa=TERMO`,
   `id_orgao=ÓRGÃO` e, quando o script o traz, `unidade_atual=0`. É
   leitura (`ConsultaSemEfeitoObservado`). Cada resposta precisa ser XML
   200 `<itens><item id descricao/>…</itens>`, senão 1 e a busca para (sem
   repetir nem seguir para a próxima consulta).
6. **Busca e escolha de cada destino**: para cada sigla pedida, em cada resposta valem só os itens
   cuja sigla (o texto de `descricao` antes de ` - `) é igual a `SIGLA`,
   sem distinguir maiúsculas ASCII; vale também para o termo alargado, que
   só amplia a busca. A ordem é a do Todos, no máximo quatro consultas,
   cada uma uma vez; a seguinte só sai se a anterior veio vazia ou sem a
   sigla exata. Um item exato decide; vários recusam.

| # | Quando | Termo | Órgão |
| --- | --- | --- | --- |
| 1 | `SIGLA` tem `/` e o prefixo antes da primeira `/` é o rótulo de uma única opção do `selOrgao` (espaços colapsados, sem caixa; fora `""` e `null`), diferente do órgão da tela | `SIGLA` | o `value` dessa opção |
| 2 | como 1, e há termo alargado | o último segmento sem o sufixo `-<dígitos>` (`GECONT` de `ABC/GECONT-18141`), se não vazio | o mesmo de 1 |
| 3 | sempre | `SIGLA` | o efetivo do `selOrgao` |
| 4 | `SIGLA` tem `/` e há termo alargado | o termo alargado | o efetivo |

   Nenhum item exato: 1, `DestinoNaoOferecidoPeloSei` (`oferecidos`:
   as descrições da **última** resposta lida); mais de um: 1,
   `VariosDestinosComASigla` (`candidatos`). Sem `/` só há a consulta
   3, como antes. Destino já em `aberto_em`: 1,
   `ProcessoJaAbertoNoDestino` (a leitura não distinguiria o efeito).
   Todos os destinos devem estar resolvidos e ser novos antes do POST de
   envio ou de eventual limpeza da anotação.
7. **Sem `--confirmar`**: publica `destino` (singular) ou `destinos` (plural),
   `aberto_em`, `depois_esperado`
   e o plano. Com `--remover-anotacoes`, publica `remover_anotacoes: true`
   e `metodo_remocao: "checkbox_no_envio" | "limpar_anotacao"`, conforme
   os controles observados. Sem a flag, não altera a saída legada.
   Quando a anotação foi lida, `anotacao_antes: true/false` aparece na
   prévia; se o link não foi oferecido, o campo é omitido.
   Sem POST de envio ou limpeza.
8. **Com `--confirmar`**, o método `CheckboxNoEnvio` só prossegue
   quando a origem oferece a tela `anotacao_registrar`, previamente lida.
   Um único POST de envio com `chkSinRemoverAnotacoes=on`, sem retry,
   é derivado pelo formulário (`ENVIAR_PROCESSO`). No método
   `limpar_anotacao`, se `txaDescricao` possui texto e a mesma tela oferece
   `sbmRegistrarAnotacao`, um POST de salvamento com descrição vazia
   é derivado do formulário, seguido por GET independente da anotação.
   Falha em comprovar o texto vazio interrompe antes do envio; não há
   repetição da limpeza. Se o campo já estava vazio, não há POST de
   salvamento. Após comprovar ausência, há **um único POST de envio**.
9. **Verifica** por uma leitura nova (a de `ies processo NUP`, em geral
   1 GET pelo link da árvore guardado na abertura): todos os destinos têm de estar
   em `aberto_em`; a unidade da sessão, só com `--manter-aberto`.
   Com checkbox, outro GET de `anotacao_registrar` exige `txaDescricao`
   vazio e a mesma identidade de processo. Presença de texto após o
   envio é alteração parcial (saída 1); releitura indisponível ou
   inconclusiva é escrita não confirmada (saída 1), sem retry. No fallback,
   a limpeza e a releitura acontecem antes do envio: anotação ainda
   preenchida recusa o envio (1); leitura inconclusiva da limpeza recusa
   o envio com saída 1. O envio posterior continua sujeito à
   reconciliação de todos os destinos pedidos.

## Conferência da tela "Enviar Processo"

Formulário `frmAtividadeListar` (`method="post"`). Todo controle enviável
precisa ser um destes, senão `campo_nao_previsto_na_tela_de_envio`:
ocultos `hdnInfraTipoPagina`, `hdnIdProtocolos` (igual ao id aberto, senão
`TelaDeEnvioDeOutroProcesso`), `hdnIdAtividades`, `hdnIdUnidade` e
`hdnUnidades`; `sbmEnviar`; `selProcedimentos`, `selOrgao`, `selUnidades`;
`txtUnidade`; caixas `chkSinManterAberto`, `chkSinRemoverAnotacoes`,
`chkSinEnviarEmailNotificacao`, `chkSinDiasUteis`,
`chkSinDiasUteisRetornoProgramado`, `chkSinDiasUteisReaberturaProgramada`;
rádios `rdoPrazo`, `rdoPrazoRetornoProgramado`,
`rdoPrazoReaberturaProgramada`; textos `txtPrazo`, `txtDias`,
`txtPrazoRetornoProgramado`, `txtDiasRetornoProgramado`,
`txtPrazoReaberturaProgramada`, `txtDiasReaberturaProgramada` (4.0 serve
`rdoPrazo`/`txtPrazo`/`txtDias`; 4.1 e 5.0, as de retorno e reabertura
programados).

| Fato | Erro (stderr) |
| --- | --- |
| Sem o formulário | `ErroTelaDeEnvio::FormularioDeEnvioAusente` |
| Caixa ou rádio marcado, texto ou `hdnUnidades`/`hdnIdUnidade` não vazio, opção em `selUnidades`, opção `selected` em `selProcedimentos` | `TelaDeEnvioComOpcoesPreenchidas` |
| Órgão efetivo do `selOrgao` (a última opção `selected`, como o navegador) ausente ou `null` | `OrgaoDaTelaDeEnvioNaoSelecionado` |
| Sem a linha `objAutoCompletarUnidade = new infraAjaxAutoCompletar('hdnIdUnidade','txtUnidade','…');` única | `AutocompletarDeUnidadeNaoDeclarado` |
| `prepararExecucao` fora das duas formas observadas, ou repetido | `ErroTelaDeEnvio::ConsultaDoAutocompletarForaDaFormaObservada` |

O POST **sem `--remover-anotacoes`** leva, na ordem do documento: os ocultos como servidos, salvo
`hdnUnidades` = `ID±DESCRIÇÃO` do item escolhido (a forma do
`infraLupaSelect`); para múltiplos destinos, `ID±DESCRIÇÃO¥ID±DESCRIÇÃO`
  é a hipótese de serialização exercitada no simulador e apoiada pelo Todos,
  não um corpo POST plural original capturado; `sbmEnviar`; `selOrgao` = o órgão efetivo;
`txtUnidade=`; `chkSinManterAberto=on` só com `--manter-aberto`; cada texto
servido, vazio. Nenhuma opção de `selProcedimentos`/`selUnidades`, nenhuma
outra caixa nem rádio. O `action` é o servido (conferido pelo primitivo);
a janela não publica `lnkInfraUnidade` (`NaTelaDeOrigemDoLink`).

## Leitura independente da anotação na origem (#333)

Só na prévia com `--remover-anotacoes`, se a barra servir um link
`anotacao_registrar` para o mesmo `id_procedimento`, o IES consulta a tela
`frmAnotacaoCadastro` sem escrever. O campo oculto `hdnIdProtocolo`
identifica o processo; `txaDescricao` com texto não vazio indica anotação
presente na unidade de origem. A tela só permite comprovar o **antes**.
A prévia publica `anotacao_antes` sem converter falha de leitura em ausência
de anotação. Sem o link da tela de anotações, a remoção é recusada antes do
autocomplete. Leitura recusada é falha tipada, antes do autocomplete.

| Falha de leitura | Erro (stderr) |
| --- | --- |
| Barra ilegível | `ErroLinkDasAnotacoes::BarraDeAnotacoesNaoInterpretada` |
| Endereço de anotação inválido | `ErroLinkDasAnotacoes::EnderecoDeAnotacoesNaoReconhecido` |
| Links de anotação repetidos | `ErroLinkDasAnotacoes::LinksDeAnotacoesRepetidos` |
| HTML de anotação ilegível | `ErroLeituraDaAnotacao::TelaDeAnotacoesNaoInterpretada` |
| Formulário ausente | `ErroLeituraDaAnotacao::FormularioDeAnotacoesAusente` |
| Campo não publicado | `ErroLeituraDaAnotacao::AnotacaoNaoPublicada` |
| Identidade divergente | `ErroLeituraDaAnotacao::AnotacaoDeOutroProcesso` |
| Campos repetidos | `ErroLeituraDaAnotacao::CamposDeAnotacaoRepetidos` |

## Resposta e escrita não confirmada

**Esperada**: 302 (não seguido) com `Location`
`controlador.php?acao=arvore_visualizar…`, `acao_origem=procedimento_enviar`
e o `id_procedimento` aberto (27 de 27 envios gravados, todos relativos).
O `Location` é dado: relativo, ou `http(s)://` no host e na pasta do POST
(o Todos mediu `http://` no mesmo host no GO); outro host, porta ou pasta
não é o esperado. Qualquer outra
(rede, tempo, status, outro destino, HTML 200, login, validação da Infra)
é `falha_do_envio` e **não** repete a escrita.

| Resposta | Leitura depois | Saída | Resultado |
| --- | --- | --- | --- |
| Esperada | todos os destinos em `aberto_em` e unidade da sessão como pedido | 0 | `alterado: true` |
| Não esperada | idem | 0 | `alterado: true`, `reconciliado_por_leitura: true`, `falha_do_envio` |
| Qualquer | falta qualquer destino (inclusive efeito parcial) | 1 | `EnvioNaoAplicado` |
| Qualquer | todos os destinos, mas a unidade da sessão diferente do pedido | 1 | `SituacaoDaOrigemDiferenteDaPedidaAposEnvio` |
| Qualquer | leitura falhou ou situação não lida | 1 | `NaoConfirmadoNoEnvio` |

Quando o fallback já comprovou a limpeza e a releitura da tramitação falha,
continua sendo saída 1, mas a saída humana e o JSON preservam o fato
`anotacao_depois: false` (ausência relida antes de tentar enviar). Isso
**não** significa que a tramitação tenha sido comprovada.

Falha antes do POST de envio: saída 1; não desfaz abertura ou limpeza anterior.
Antes de repetir à mão, conferir com
`ies processo NUP`.

## Efeito

`EfeitoAvaliado::AlteraEstadoDoProcesso { UnidadesComOProcessoAberto }`:
abre o processo em cada unidade de destino; sem `--manter-aberto`, o fecha na
da sessão. **Não se desfaz da sessão de origem**: sem manter aberto, o
processo sai da unidade; voltar exige uma sessão na unidade de destino
(enviar de volta ou concluir lá).

## Saída

```json
{"nup": "00001.000001/2026-01", "id_procedimento": "10", "unidade": "TESTE",
 "origem": "web", "confirmado": false, "alterado": false,
 "manter_aberto": false,
 "destino": {"sigla": "TESTE_1_1", "descricao": "TESTE_1_1 - Unidade 1.1", "id_unidade": "110000002"},
 "aberto_em": ["TESTE"], "depois_esperado": ["TESTE_1_1"],
 "reconciliado_por_leitura": false, "requisicoes": 5}
```

Na prévia não existe "depois": as chaves `depois` e `anotacao_depois` são
omitidas. `alterado: false` refere-se ao envio. Após escrita confirmada
(ou reconciliada por leitura) saem com valor.

Nunca URL, `infra_hash` ou cookie. Falhas: saída 1, stdout vazio e
`Error: <ErroEnviar::…>` em stderr; `aberto_em`, `oferecidos`,
`candidatos`, `depois`, `falha_do_envio` e `verificacao` são campos dos
erros que os observaram. Somente para pedido singular, destino recusado pelo SEI sobe com o contexto
`SugestoesGuardadas` quando o índice local tem siglas parecidas. A saída humana da prévia sem grupo termina com "Para
enviar, repita com --confirmar"; com grupo, informa "Para enviar em treinamento,
repita com --confirmar".

## Sequência e orçamento

Abertura = a de `processo concluir` (3 GET a frio pela linha do Controle,
2 pelo link de trabalho guardado). Verificação = 1 GET (link da árvore).

| Caso | Requisições |
| --- | --- |
| Uso inválido | 0 |
| Recusa pela situação ou pela barra | abertura |
| Tela recusada | abertura + 1 GET |
| Prévia, ou recusa da consulta ou do destino | abertura + 1 GET + C POST (consultas); +1 GET se anotação publicada e a flag pedida |
| `--confirmar` (qualquer resultado da verificação) | abertura + 1 GET + C POST + 1 POST + verificação; com remoção via checkbox, +2 GET da anotação (antes/depois) |
| `--confirmar --remover-anotacoes` com fallback | mesma base, +1 GET da anotação antes; se há texto, +1 POST de limpeza e +1 GET de conferência **antes** do envio. Sem texto, nenhum POST de limpeza |

C é a soma das consultas da busca (passo 6) por sigla pedida, interrompida
na primeira recusa. Por sigla:

| `SIGLA` | C |
| --- | --- |
| sem `/` | 1 |
| com `/`, sem órgão do prefixo | 1 (a consulta 3 decide) ou 2 (mais a 4) |
| com `/` e órgão do prefixo | 1 a 4, a primeira com a sigla exata (ou vários) encerra |

Para envio por grupo, acrescentam-se três GETs de leitura
(Controle, lista e consulta do grupo) ao caminho de envio plural, sem POST
de paginação. `requisicoes` inclui essas leituras e satura em 255.

Para um destino, a frio e sem `/`, sem leitura extra: prévia 4 GET + 1 POST; `--confirmar` 5 GET + 2 POST. Os
testes conferem a sequência exata de cada caminho.

## Fora do escopo

Confirmação por grupo fora do treinamento,
"Enviar e-mail
de notificação", retorno e reabertura
programados, a lupa de unidades, enviar vários processos.

## Evidência

Plural: replay PEN1 observa duas novas unidades no primeiro envio e nenhuma
no reenvio; não registra o corpo POST plural. A CLI com múltiplos destinos
é exercitada por E2E sintético CLI/HTTPS/anti-IES/SQLite, sem prova de
compatibilidade ou atomicidade no SEI real; confirmação plural restrita a treinamento.

[Evidência da operação](../evidencias/processo-enviar.md) (Todos, sete
instalações), [observação](../../docs/como-o-sei-funciona/envio-do-processo.md)
e [decisão](../../docs/decisoes/processo-enviar.md). Live: prévia **PASS** na UFRJ
4.1.5; GO 5.0.3: `CBM/GECONT-18149` e `DETRAN/GECONT-18166` achados na consulta 1
(**PASS**), `ABC/GECONT-18141`, inexistente, recusado (**PASS**,
[relatório](../../docs/validacao-live/2026-11-04-processo-enviar-go.md)); escrita **PASS** na UFRJ 4.1.5 em 04/11/2026: com `--manter-aberto` o processo fica
aberto no destino e na origem; sem ele, só no destino (a caixa desmarcada tira o
processo da origem), 6 requisições cada
([relatório](../../docs/validacao-live/2026-11-04-processo-enviar-escrita.md)); escrita **PASS** na UnB
4.0.9 (Unidade1 → Unidade2) e no PEN1 5.0.4 (TESTE → TESTE_1_1) em 04/11/2026, o mesmo
padrão, prévia a frio 5 e `--confirmar` 6 requisições
([relatório](../../docs/validacao-live/2026-11-05-processo-enviar-escrita-unb-pen1.md)).
