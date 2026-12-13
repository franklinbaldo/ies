---
type: Contract
title: Catálogo de marcadores da unidade
description: Leitura da página publicada de marcadores da unidade por GET, distinta da atribuição ao processo
---

# `ies marcador listar [--inativos] [--pagina N | --todas]` (#880)

Lê o catálogo publicado pelo menu da unidade ativa.
Ativos por padrão; `--inativos` seleciona inativos na página mista ou
na vista S/N solicitada. Quando a vista persistente é oposta, usa o
formulário publicado para trocar temporariamente o filtro e restaurá-lo.
Sem alcance explícito, devolve a página exibida; com `--pagina N`, abre a página
pedida (tratando listas de página única sem `hdnInfraPaginaAtual`); com
`--todas`, percorre todas as páginas sequencialmente e restaura a posição
inicial antes de devolver o filtro S/N ao estado anterior. Não cria, altera,
desativa, reativa, exclui ou aplica marcadores. Validado ao vivo em 2026-12-13
em `pen1`..`pen4`, `ufrj` e `go` (`unb` `NOT_RUN`).

- JSON: unidade, origem, requisições, total_declarado, total_observado,
  estado solicitado, faixa_observada (omitida quando vazio comprovado) e itens.
  Cada item conserva ID decimal como string, nome, cor e estado observado.
  Texto humano distingue a faixa, o estado e o rótulo ID#NOME.
- A seleção vazia em página parcial não prova ausência no catálogo inteiro.
  Tabela ausente, estado contraditório e legenda incoerente são erros,
  salvo o vazio explicitamente comprovado na vista `N`.
- A unidade é a reconhecida no Controle; se a página publicar outra unidade,
  a leitura falha. O link deve ser publicado e inequívoco, na mesma instalação.
  Uma janela sem barra própria é vinculada ao link do Controle que a abriu.
- Se a sessão expirar, a leitura recomeça após um único relogin. O Controle
  autenticado pelo login pode ser reutilizado na mesma geração: com índice,
  tenta a oferta colhida; sem índice, deriva o link dessa tela. Em ambos os
  casos faz GET da lista e confere o escopo da unidade. Se uma oferta tentada
  for recusada com 404/410, busca Controle fresco antes do fallback. WAF,
  bloqueio e falha de autenticação continuam terminais.
- Na vista S/N, `S` identifica ativos e `N` identifica inativos. A CLI
  lê a vista aberta quando ela corresponde ao estado solicitado. Para `N`,
  a tabela publica o resumo `Tabela de Marcadores Inativos.` e a legenda
  `Lista de Marcadores Inativos`. As ações das linhas confirmam o estado.
  O campo `escopo_total` tem valor `"vista_filtrada"`. Campo ambíguo ou
  tabela ausente geram erro, exceto o vazio comprovado na vista `N`.
  Operações de gestão usam o catálogo misto.
- Vista mista ou já correspondente: dois GETs. Vista oposta: dois GETs
  iniciais, POST de troca, GET independente, POST de restauração e GET
  independente. A seleção vem da resposta ao POST; os GETs comprovam o
  filtro persistido, não inferem zero de uma área vazia. Mesmo se a
  leitura falhar, tenta restaurar quando o estado oposto puder ser
  reconhecido. Se a restauração não for confirmada, não publica a lista
  e orienta conferir a sessão antes de repetir. Sem relogin após POST.

## Evidência e limites

Oráculo [Todos](https://github.com/franklinbaldo/todos/blob/caabe699bcf13b61b12dc5863638c8d90c0155c1/src/todos/marcadores.py);
[decisão R251](https://github.com/franklinbaldo/ies/issues/880#issuecomment-7179497205).
Os cards [UnB](../../cassettes/unb/marcador-listar-estados-unb--c47ad7e28f89.md)
e [PEN1](../../cassettes/pen1/marcador-listar-estados-pen1--8358611b6263.md)
fundamentam os replays de leitor e navegação; o E2E loopback do binário usa
páginas sintéticas. Não equivale a prova de compatibilidade live ou a
reconstrução de unidade para cada captura histórica.

Os GETs registrados em Goiás e no PEN4 mostram listas distintas. Goiás tem
63 ativos e 810 inativos. O PEN4 tem três ativos e um inativo.
[Gravação de Goiás](../../cassettes/go/marcador-listar-estados-go--dccec894637f.md) ·
[Gravação do PEN4](../../cassettes/pen4/marcador-listar-estados-pen4--96cf765a9c69.md)

A resposta ao POST para `N` traz `Nenhum registro encontrado.` em
`#divInfraAreaTabela`. O PEN3 publica um `label` com a classe
`infraLabelTabelaNenhumRegistro`. No PEN2 e na UFRJ, a área
`infraAreaTabela` contém um único `label` sem atributos. O GET seguinte
mantém `N` e traz a área vazia. A CLI lê os itens ou o aviso explícito
na resposta do POST. As releituras independentes confirmam a vista
solicitada e o retorno à vista inicial. Uma leitura isolada da vista
`N` sem tabela e sem aviso retorna erro. O ensaio da troca pela CLI
em treinamento segue `NOT_RUN`.
[Gravação do PEN2](../../cassettes/pen2/marcador-listar-estados-pen2--cf33cf534827.md) ·
[Gravação do PEN3](../../cassettes/pen3/marcador-listar-estados-pen3--bec8c23594cc.md) ·
[Gravação da UFRJ](../../cassettes/ufrj/marcador-listar-estados-ufrj--2957966bf6ab.md)

Persistência de catálogo de gestão fica fora desta entrega. A atribuição
existente não é fonte de estado ativo/inativo. O anti-IES e os testes de
estado da sessão são contribuições na mesma PR.
