---
type: CommandContract
title: Alteração experimental de campo cadastral do processo
description: Prévia sem escrita e confirmação restrita à bancada sintética
operation: processo.alterar
command: "ies processo alterar NUP (--especificacao TEXTO | --observacao TEXTO | --retirar-interessado ID | --incluir-interessado NOME | --incluir-assunto CODIGO | --retirar-assunto ID | --nivel publico|restrito [--hipotese-legal ID#NOME]) [--confirmar]"
effect: write-process-state
implementation: partial
---

# Processo alterar (#877)

A prévia é o padrão; a confirmação é experimental e restrita à bancada. A CLI exige o
link de alteração publicado na árvore, identifica o NUP e o ID na tela
de propriedades, e confere a action do formulário na mesma instalação e
processo. Tela apenas de consulta, cadastro individual ou sigiloso são
recusados nesta fatia.

Exige exatamente uma das flags `--especificacao`, `--observacao`,
`--retirar-interessado`, `--incluir-interessado`, `--incluir-assunto` e
`--retirar-assunto` ou `--nivel`. Combinação ou nenhuma
são erro de uso antes da rede. `--observacao ""` limpa o campo.
A comparação usa o campo lido e o texto solicitado; na observação, CRLF e
CR são normalizados para LF, sem trim. A prévia
não envia o formulário cadastral e não atesta que o SEI aceitaria o
texto, nem que os demais campos seriam preservados por uma futura escrita.
Se os textos forem iguais, informa que nenhuma alteração é necessária.
A abertura de processo segue os efeitos já documentados da leitura Web.

A flag `--confirmar` recusa qualquer origem diferente da bancada
`https://sei.test/sei` antes da rede, com saída 1 e
`EscritaAindaNaoValidada`. Não há promoção a treinamento ou produção.
A confirmação exige cadastro público, sem hipótese legal. Na bancada,
interessados (IDs lexicais, ordem e duplicatas) e observações preenchidas
devem ser preservados quando não são o campo alvo. O corpo derivado usa
CRLF no textarea; a transição SQLite altera somente a coluna alvo e
conserva o texto bruto da observação nas alterações de especificação. Na
alteração de observação, grava CRLF e relê LF; a bancada recusa alterações
simultâneas dos dois campos.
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
termina sem POST cadastral. Na bancada, a confirmação acrescenta somente
a nova associação no fim de `hdnAssuntos` e relê o cadastro. O resultado
informa `assunto_id` e `assunto_anterior` (ID existente ou vazio).
Na [cassette UnB](../../cassettes/unb/processo-alterar-unb--01a51d712e73.md),
os índices 32 a 37 registram cadastro anterior, autocomplete, POST cadastral
com HTTP 302 e duas releituras do mesmo processo com o assunto oferecido
acrescentado ao fim. Os índices 39 a 41 registram a retirada e a volta ao
cadastro anterior. O replay confronta o estado lido antes e depois. A
gravação omite o corpo das requisições. A confirmação da CLI continua
restrita à bancada, que testa o formulário derivado.

`--retirar-assunto ID` usa o ID lexical exato já exibido por `--ids-propriedades`,
sem autocomplete. Retira todas as ocorrências do ID, preserva os outros
assuntos e não permite esvaziar a lista. ID ausente é erro sem POST; a
presença de declaração de bloqueio de assunto também é recusada até
interpretar as proteções publicadas individualmente. A saída usa
`assunto_id` e `assunto_anterior`. O replay UnB acima demonstra a transição
lida, não o corpo da escrita. A confirmação continua restrita à bancada.

## Prévia do nível de acesso

`--nivel publico` ou `--nivel restrito --hipotese-legal ID#NOME`
prepara a alteração, verificando a opção de rádio habilitada na tela.
Na escolha restrita, consulta uma vez o AJAX de hipóteses publicado no
cadastro e exige o ID lexical e o nome exatos. O AJAX é consulta,
não gravação cadastral. A prévia deriva os pares do mesmo formulário,
preservando os demais campos e listas. A saída usa `nivel_anterior`
e `nivel_pedido`, com `publico` ou `restrito#ID#NOME`.
A confirmação de alteração de nível ainda não foi implementada e
recusa antes da rede. O banco sintético possui a restrição histórica
`CHECK(nivel = 0)`; o catálogo AJAX sintético não é prova de escrita.
A [cassette UnB](../../cassettes/unb/processo-alterar-unb--01a51d712e73.md)
inventaria duas consultas à hipótese legal; os corpos originais não
foram confrontados nesta fatia.

Texto igual confirma sem POST. Texto diferente usa a submissão derivada uma vez e exige
releitura do NUP, ID e igualdade do cadastro lido, exceto o campo solicitado.
Resposta 302/200 ou perdida não prova efeito nem rollback; sem retry.
Divergência ou falha de releitura sai 1 sem JSON de sucesso.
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

## Evidência e limite

Os [cards da operação](../evidencias/processo-alterar.md) são evidência
de demonstração do Todos, não de escrita do IES. A preparação do corpo
é hipótese; não foi comprovada a semântica dos rótulos do JavaScript
original (NBSP e espaços). A confirmação sintética não equivale a replay do POST original.
A: tela/rota catalogadas; B: corpo inferido; C: transição hipotética
SQLite. Replay do POST original e live NOT_RUN. Replays de outras
operações não comprovam esta transição.
