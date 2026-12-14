---
type: CommandContract
title: Alteração cadastral do processo
description: Prévia e alteração confirmada de especificação, observação, interessados, assuntos, nível/hipótese e tipo em processos públicos e restritos
operation: processo.alterar
command: "ies processo alterar NUP [--especificacao TEXTO] [--observacao TEXTO] [--retirar-interessado ID]... [--incluir-interessado NOME]... [--incluir-assunto CODIGO]... [--retirar-assunto ID]... [--nivel publico|restrito [--hipotese-legal ID#NOME]] [--tipo TIPO] [--prioridade VALOR | --sem-prioridade] [--confirmar]"
effect: write-process-state
implementation: full
---

# Processo alterar (#877)

A prévia é o padrão. A CLI exige o link de alteração publicado na
árvore, identifica o NUP e o ID na tela
de propriedades, e confere a action do formulário na mesma instalação e
processo. Tela apenas de consulta, cadastro individual ou sigiloso são
recusados nesta fatia.

Exige ao menos uma das flags `--especificacao`, `--observacao`,
`--retirar-interessado`, `--incluir-interessado`, `--incluir-assunto`,
`--retirar-assunto`, `--nivel`, `--tipo`, `--prioridade` ou `--sem-prioridade`.
Todas podem ser combinadas livremente na mesma chamada (`--prioridade` e
`--sem-prioridade` são mutuamente exclusivas), e `--incluir-assunto`,
`--retirar-assunto`, `--incluir-interessado` e `--retirar-interessado` são repetíveis.
Nenhuma flag, `--prioridade` junto com `--sem-prioridade`, ou `--hipotese-legal` fora de `--nivel restrito` (ou
ausente com `--nivel restrito`) são erro de uso antes da rede. `--observacao ""` limpa o campo.
A comparação usa o campo lido e o texto solicitado; na observação, CRLF e
CR são normalizados para LF, sem trim. A prévia
não envia o formulário cadastral e não atesta que o SEI aceitaria o
texto, nem que os demais campos seriam preservados por uma futura escrita.
Se os textos forem iguais, informa que nenhuma alteração é necessária.
A abertura de processo segue os efeitos já documentados da leitura Web.

A flag `--confirmar` está liberada para produção após ensaios ao vivo
aprovados em `pen1`, `pen2`, `pen3`, `pen4`, `ufrj` e `go` (`unb`
registrada como `NOT_RUN` por timeout de rede externo ao IES; ver
[registro vivo](../../docs/validacao-live/2026-12-12-promocao-capacidades-treinamento.md)).
Aceita cadastros públicos (sem hipótese legal) e restritos com hipótese
legal identificada, preservando nível, hipótese, tipo e listas não alteradas. Os
interessados (IDs lexicais, ordem e duplicatas) e observações preenchidas
devem ser preservados quando não são o campo alvo. O corpo derivado usa
CRLF no textarea; a transição SQLite altera somente as colunas efetivamente modificadas e
conserva o texto bruto da observação nas alterações de especificação. Na
alteração de observação, grava CRLF e relê LF. Na bancada, os dois textos
podem ser alterados juntos (`--especificacao TEXTO --observacao TEXTO`):
prévia conjunta, uma única atualização SQLite e um único POST se pelo
menos um texto mudou, seguidos de releitura integral independente.
Se ambos já coincidem, não há POST. O JSON reúne as quatro chaves de
textos anteriores/pedidos, mantendo o formato singular. A combinação é
hipótese sintética quanto à transição HTTP/SQLite do IES, apoiada pelo
teste comportamental do Todos e pelos [roteiros históricos registrados em
seis instalações](https://github.com/franklinbaldo/todos/blob/3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd/tests/cassettes/sei/manifest.json).
Esses roteiros registram a prévia e a confirmação conjunta verificadas,
mas não demonstram POST único nem seus corpos. Sem replay original
combinado ou ampliação da origem de confirmação.
A retirada experimental de interessado usa `--retirar-interessado ID`.
Compara o ID lexical exato da opção, sem converter para número ou comparar
nomes. Retira todas as ocorrências desse ID, preserva a ordem, os homônimos
de IDs distintos, os assuntos e os demais campos. ID ausente confirma sem
POST. A retirada aceita apenas a lista anterior menos esse ID.

A inclusão experimental `--incluir-interessado NOME` consulta o autocomplete
publicado pela tela de alteração, sem enviar o formulário de cadastro.
Exige uma correspondência exata e unívoca (normalização de espaços e caixa)
e usa o ID lexical e o nome oferecidos, não um ID inferido. Ausência ou
ambiguidade recusa antes da escrita cadastral. Se o ID já está presente,
confirma sem POST cadastral. Caso contrário, a confirmação acrescenta um
interessado ao fim da lista, preserva os anteriores, os assuntos e os demais
campos e exige releitura integral independente. A consulta AJAX por POST não
é escrita de cadastro. O catálogo fixo do anti-IES e a transição de inclusão
são hipóteses sintéticas.
Ambas as flags de interessados usam `interessado_id` (ID alvo lexical)
e `interessado_anterior` (ID encontrado ou string vazia), sem nomes.
Estas transições são hipóteses sintéticas, sem replay do POST original.

`--incluir-assunto CODIGO` consulta o autocomplete de assuntos publicado
no cadastro. Exige um código idêntico e unívoco na resposta e preserva
o ID lexical, incluindo zeros iniciais. Se o ID já existe, a confirmação
termina sem POST cadastral. A confirmação acrescenta a nova associação
no fim de `hdnAssuntos` e relê o cadastro. O resultado
informa `assunto_id` e `assunto_anterior` (ID existente ou vazio).
Na [cassette UnB](../../cassettes/unb/processo-alterar-unb--01a51d712e73.md),
os índices 32 a 37 registram cadastro anterior, autocomplete, POST cadastral
com HTTP 302 e duas releituras do mesmo processo com o assunto oferecido
acrescentado ao fim. Os índices 39 a 41 registram a retirada e a volta ao
cadastro anterior. O replay confronta o estado lido antes e depois. A
gravação da UnB omite o corpo das requisições.

`--retirar-assunto ID` usa o ID lexical exato já exibido por `--ids-propriedades`,
sem autocomplete. Retira todas as ocorrências do ID, preserva os outros
assuntos e não permite esvaziar a lista. ID ausente é erro sem POST; a
presença de declaração de bloqueio de assunto também é recusada até
interpretar as proteções publicadas individualmente. A saída usa
`assunto_id` e `assunto_anterior`.

## Tipo de processo

`--tipo TIPO` aceita o nome exato e unívoco de uma opção habilitada no
select do cadastro identificado. A saída usa `tipo_anterior` e
`tipo_pedido` (ID#NOME, sem conversão numérica). A prévia não faz POST.
A confirmação recarrega o formulário (flag 1) sem gravar, exige a
identidade do tipo alvo, a preservação dos assuntos anteriores (aceitando
eventuais assuntos sugeridos pelo novo tipo na recarga) e igualdade dos
demais campos, deriva o salvar (flag 2) da nova tela e relê o cadastro
independentemente. Tipo já igual não envia POST.
O [card PEN1](../../cassettes/pen1/processo-alterar-tipo-pen1--ffba49819352.md)
inventaria 23 interações; a recarga e o salvar são descritos pelo Todos,
e o replay focal da #1032 confrontou as respostas gravadas de recarga,
redirecionamento e releitura, além dos ensaios ao vivo em seis instalações.

`--tipo TIPO --especificacao TEXTO` combina os dois alvos. A prévia lê ambos
sem POST. Quando o tipo muda, a recarga preserva a especificação anterior;
somente o salvar derivado da tela recarregada envia a nova especificação.
A bancada e o SEI real persistem tipo e especificação seguidos de releitura
integral. Se só a especificação muda, não recarrega o tipo; se nada muda,
nenhum POST. O JSON acrescenta `especificacao_anterior` e
`especificacao_pedida` às chaves de tipo.

## Nível de acesso

`--nivel publico` ou `--nivel restrito --hipotese-legal ID#NOME`
prepara a alteração, verificando a opção de rádio habilitada na tela.
Na escolha restrita, consulta uma vez o AJAX de hipóteses publicado no
cadastro e exige o ID lexical e o nome exatos. O AJAX é consulta,
não gravação cadastral. A prévia deriva os pares do mesmo formulário,
preservando os demais campos e listas. A saída usa `nivel_anterior`
e `nivel_pedido`, com `publico` ou `restrito#ID#NOME`.
Permite público → restrito, troca da hipótese, alterações em processo
restrito e retorno a público, com uma única alteração cadastral e
releitura integral. A hipótese é removida no retorno a público.
A [cassette UnB](../../cassettes/unb/processo-alterar-unb--01a51d712e73.md)
inventaria duas consultas à hipótese legal; o comportamento foi validado
ao vivo nas seis instalações de treinamento acessíveis.

Texto igual confirma sem POST. Texto diferente usa a submissão derivada uma vez e exige
releitura do NUP, ID e igualdade do cadastro lido, exceto os campos solicitados.
Resposta 302/200 ou perdida não prova efeito nem rollback; sem retry.
Divergência ou falha de releitura sai 1 sem JSON de sucesso.
Se o 302 publicar `arvore_visualizar` do mesmo processo, com hash e sistema/unidade
iguais à action submetida, a confirmação lê essa árvore e o cadastro nela publicado.
Oferta inválida, árvore recusada ou cadastro ausente usa a releitura anterior por
`procedimento_trabalhar`; a unidade conferida antes do POST e o POST único permanecem.
Quando uma falha de resposta é reconciliada pela releitura,
`reconciliado_por_leitura` é true. A prévia conserva false em
`alterado` e `confirmado`.

## Saída JSON da prévia

```json
{"numero":"00000.000001/2026-01","id_procedimento":"91",
 "especificacao_anterior":"Anterior","especificacao_pedida":"Nova",
 "alteracao_necessaria":true,"alterado":false,"confirmado":false,
 "origem":"web","requisicoes":4}
```

Para `--observacao`, as duas chaves específicas passam a ser `observacao_anterior` e `observacao_pedida`, ambas com LF. As demais chaves têm o mesmo significado.

`requisicoes` é a contagem observada, não um número fixo. A saída
textual distingue alteração necessária e no-op. Nenhuma URL assinada
ou credencial é publicada.

## Edição composta e associações múltiplas

Quando a chamada repete `--incluir-assunto`, `--retirar-assunto`,
`--incluir-interessado` ou `--retirar-interessado`, ou combina campos fora
dos dez formatos singulares/em par preservados (`especificacao`,
`observacao`, `especificacao`+`observacao`, retiradas/inclusões unitárias,
`nivel` e `tipo` isolado ou com `especificacao`), a CLI executa o fluxo
composto:

- **Conflito de IDs na mesma chamada**: incluir e retirar o mesmo ID de
  assunto ou interessado na mesma execução falha antes de qualquer POST
  cadastral (`AssuntoEmInclusaoERetirada` / `InteressadoEmInclusaoERetirada`).
- **Um único POST de salvamento**: a prévia não grava (`confirmado: false`).
  Com `--confirmar`, se `--tipo` mudar, a CLI envia a recarga de tipo
  (`hdnFlagProcedimentoCadastro=1`), preserva eventuais assuntos sugeridos
  pelo novo tipo antes de aplicar inclusões/retiradas sobre a tela
  recarregada, deriva um único POST salvador (`hdnFlagProcedimentoCadastro=2`)
  e executa releitura integral independente. Quando `--tipo` não muda, envia
  diretamente um único POST `hdnFlagProcedimentoCadastro=2`.
- **Saída JSON composta**: preserva `numero`, `id_procedimento`,
  `alteracao_necessaria`, `alterado`, `confirmado`,
  `reconciliado_por_leitura`, `origem` e `requisicoes`, substituindo as
  chaves singulares por `anterior` e `pedido` com `tipo` (`ID#NOME`),
  `especificacao`, `observacao` (LF), `nivel` (`publico` ou
  `restrito#ID#NOME`), `prioridade` (`ID#NOME`, omitida quando sem prioridade),
  `interessados` (`ID#NOME`) e `assuntos`
  (`ID#CODIGO - DESCRICAO`). Os dez formatos legados mantêm exatamente suas
  chaves JSON e saídas textuais anteriores. `--prioridade VALOR` e
  `--sem-prioridade` (este exige `<option value="null">` ativa em
  `selTipoPrioridade`) sempre despacham para o fluxo composto, aceitando
  combinação livre e preservando a prioridade atual quando nenhuma das duas
  flags é passada.

## Evidência e limite

Os [cards da operação](../evidencias/processo-alterar.md) registram as
sessões do Todos.
O caso de inclusão e retirada de assunto no PEN3 tem os dois corpos de
POST e as releituras gravados. O teste da bancada compara a ordem e os
bytes dos corpos após substituir os identificadores e a especificação.
As demais alterações cadastrais usam corpo derivado das telas reais do SEI,
validação E2E no anti-IES e ensaios ao vivo aprovados em `pen1`, `pen2`,
`pen3`, `pen4`, `ufrj` e `go` ([registro vivo de 13/12/2026](../../docs/validacao-live/2026-12-13-avanco-capacidades-alteracao-prod.md);
`unb` `NOT_RUN` por falha de resolução DNS externa).
