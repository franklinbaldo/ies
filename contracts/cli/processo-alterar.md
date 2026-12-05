---
type: CommandContract
title: Alteração experimental de campo cadastral do processo
description: Prévia sem escrita e confirmação restrita à bancada sintética
operation: processo.alterar
command: "ies processo alterar NUP (--especificacao TEXTO | --observacao TEXTO | --retirar-interessado ID) [--confirmar]"
effect: write-process-state
implementation: partial
---

# Processo alterar (#877)

A prévia é o padrão; a confirmação é experimental e restrita à bancada. A CLI exige o
link de alteração publicado na árvore, identifica o NUP e o ID na tela
de propriedades, e confere a action do formulário na mesma instalação e
processo. Tela apenas de consulta, cadastro individual ou sigiloso são
recusados nesta fatia.

Exige exatamente uma das flags `--especificacao`, `--observacao` e
`--retirar-interessado`; combinação ou nenhuma são erro de uso antes da rede. `--observacao ""` limpa o campo.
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
POST. A bancada aceita apenas a lista anterior menos esse ID; não há
inclusão, resolução de catálogo ou alteração de assuntos nesta fatia.
A saída JSON usa `interessado_id` (alvo) e `interessado_anterior`
(ID encontrado ou string vazia), sem nomes. Esta transição é hipótese
sintética, sem replay do POST original.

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
