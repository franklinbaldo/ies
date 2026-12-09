---
type: CommandContract
operation: bloco.listar
implementation: partial
title: Leitura Web de blocos da unidade
description: Contrato inicial de ies bloco listar por tipo e página observada
---

# ies bloco listar

Comando: `ies bloco listar [--tipo assinatura|interno|reuniao] [--pagina N] [--json]`.
`--tipo` omitido usa `assinatura`. `--unidade` e `--json` são globais.

O IES abre o link exato `bloco_assinatura_listar`, `bloco_interno_listar`
ou `bloco_reuniao_listar` publicado pelo Controle. Quando a oferta está
no índice para a mesma sessão e unidade, o comando abre a lista e
confere a sigla da unidade e o escopo do formulário assinado. Se a tela
contradiz a oferta guardada, o IES descarta o link e consulta o Controle.

Sem `--pagina` ou com `--pagina 1`, o comando faz **2 GETs** sem a oferta
no índice ou **1 GET** com reuso. Para `--tipo interno --pagina 2`,
acrescente **um POST**
único do `frmBlocoLista` usando a opção `1` zero-based publicada. A resposta
precisa demonstrar a faixa contígua da segunda página e o mesmo total.
O POST ocorre uma vez, sem seguir redirecionamento, restaurar
página/filtro ou executar JS. A saída declara o total de requisições
nos sucessos. Sessão ativa é pré-requisito.

O modelo da lista publica `tipo`, `total_declarado`,
`faixa_observada` (`{"inicio", "fim"}`, omitida com zero linhas) e `itens`. Cada item contém `numero`, `tipo`,
`estado` e `descricao`. A tela de lista não mostra quantidade de itens
por bloco: o campo não existe na saída (nenhum `null`), e a quantidade vem
só do detalhe ([`ies bloco N`](bloco-obter.md)). Não deduz número de
documentos da quantidade de blocos. Link assinado, cookie e id interno
jamais aparecem na saída.

A tabela `tblBlocos` é lida pelos títulos de coluna, não pela posição
fixa, e exige Número, Estado, Descrição, legenda e número de linha coerentes.
Cabeçalho truncado, número repetido, tabela repetida e faixa contraditória
são erros tipados, nunca listas parciais declaradas completas.

**Parcial:** o `--tipo interno --pagina 2` usa um único POST a partir da
primeira página e exige a faixa correspondente, com estado compartilhado no
anti-IES. Páginas acima de 2 e a página 2 dos outros tipos permanecem
bloqueadas antes da rede (`PaginaDeBlocosNaoImplementada`).
`--pagina 1` confere a primeira faixa. Sem `--pagina`, a CLI publica
somente a faixa observada, nunca presume a lista inteira. A cassette Goiás
`bloco-interno-ciclo-go` registrou GET da faixa 1–50, seguido de POST
respondendo com 51–100 (`hdnInfraPaginaAtual=1`). Os **corpos originais dos
POSTs não foram preservados**, portanto os pares do formulário derivado são
hipótese que requer confronto e ensaio de treinamento. A mudança de página
altera o estado da sessão e não é revertida.

Fonte de cenários: Todos `src/todos/sei/blocos_lista.py` e
`tests/paginas_reais/menu_blocos.html` @323eb01; cassettes
`bloco-lista-obter-buscar-*` e `bloco-interno-ciclo-*`.
A leitura ao vivo em UnB e GO permanece NOT_RUN até teste autorizado
com requisições medidas. Escrita ao vivo fora do escopo.
