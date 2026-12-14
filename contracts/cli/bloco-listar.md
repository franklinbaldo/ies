---
type: CommandContract
operation: bloco.listar
implementation: complete
title: Leitura Web de blocos da unidade
description: Contrato de ies bloco listar por tipo e página observada
---

# ies bloco listar

Comando: `ies bloco listar [--tipo assinatura|interno|reuniao] [--estado ESTADO]... [--grupo GRUPO] [--palavras TEXTO] [--prioridade] [--revisao] [--comentario] [--pagina N | --todas] [--json]`.
`--tipo` omitido usa `assinatura`. `--unidade` e `--json` são globais.
Com `--estado`, `--grupo`, `--palavras`, `--prioridade`, `--revisao` ou `--comentario`,
aplica os filtros no formulário `frmBlocoLista` via POST (`--grupo` resolve pelo
nome ou ID em `selGrupoBloco`), lê a página solicitada (ou `--todas` em sequência) e
restaura os filtros e a página iniciais da sessão ao final.
Com `--todas`, percorre todas as páginas em ordem contínua, exige unicidade
dos blocos e restaura a página inicial.

O IES abre o link exato `bloco_assinatura_listar`, `bloco_interno_listar`
ou `bloco_reuniao_listar` publicado pelo Controle. Quando a oferta está
no índice para a mesma sessão e unidade, o comando abre a lista e
confere a sigla da unidade e o escopo do formulário assinado. Se a tela
contradiz a oferta guardada, o IES descarta o link e consulta o Controle.

Sem `--pagina` ou quando a tela inicial já exibe a página solicitada, o comando
faz **2 GETs** sem a oferta no índice ou **1 GET** com reuso. Quando `--pagina N`
(`N >= 1`) exige mudança de página em qualquer tipo (`assinatura`, `interno` ou
`reuniao`), o comando acrescenta **um POST** único do `frmBlocoLista` usando o
índice zero-based `N - 1` publicado por `selInfraPaginacaoSuperior` (e
`selInfraPaginacaoInferior`, quando presente), preservando todos os filtros e
caixas de estado marcadas no formulário servido. Páginas não oferecidas pelo
seletor falham com `PaginaDeBlocosNaoOferecida` antes do POST. A resposta precisa
demonstrar o mesmo `total_declarado` e faixa coerente com a geometria da página
solicitada. O POST ocorre uma vez, sem seguir redirecionamento ou executar JS. A
saída declara o total de requisições nos sucessos. Sessão ativa é pré-requisito.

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

A mudança de página altera a página lembrada na sessão PHP do SEI (mas preserva
os filtros e checkboxes de estado ativos ao incluir os campos marcados do
`frmBlocoLista`).

Fonte de cenários: Todos `src/todos/sei/blocos_lista.py`,
`tests/paginas_reais/menu_blocos.html` @323eb01, cassettes
`bloco-lista-obter-buscar-*`, `bloco-interno-ciclo-*` e validação ao vivo em
instalações de treinamento.
