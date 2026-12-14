---
type: Contract
title: Detalhes de bloco por leitura Web
description: Contrato inicial de ies bloco N e tabela de documentos e processos
---

# ies bloco N

`ies bloco N [--tipo assinatura|interno|reuniao] [--pagina N | --todas] [--json]`, N decimal positivo, consulta o bloco de
**assinatura, interno ou reunião**. Sem `--tipo`, o comando visita todas as listas publicadas
pelo Controle; com `--tipo`, consulta apenas a lista do tipo solicitado (reduzindo a leitura para **1 GET da lista tipada + 1 GET do detalhe**, ou +1 GET de Controle quando a oferta ainda não está no índice). Pode dispensar o GET do Controle quando as ofertas necessárias
estão no índice da mesma sessão e unidade e as telas confirmam esse escopo.
Quando a lista de blocos (`frmBlocoLista`) é paginada pelo SEI e `N` não aparece
na página observada, a resolução percorre as demais páginas em sequência,
identifica `N` e restaura a página inicial da lista.
Resolve o número somente quando uma linha o identifica e
as demais listas consultadas permitem excluir colisões: se aparecer em mais de um
tipo, ou se uma lista sem a linha estiver incompleta, a identidade não
está comprovada e a CLI recusa (saída 1). A ação
`rel_bloco_protocolo_listar` e `id_bloco=N` devem aparecer uma única vez
no link da linha encontrada; URL resolvida na instalação, `infra_hash`
hexadecimal único, sem outro host, fragmento ou JS.

Orçamento de leitura com identidade inequívoca na página observada: **1 GET de Controle +
1 GET por lista tipada oferecida + 1 GET de detalhe, zero POST**.
Com as três ofertas reaproveitadas, são **4 GETs** (ou **2 GETs** com `--tipo` e lista já indexada).
Para blocos cujo detalhe (`tblProtocolosBlocos`, `frmRelBlocoProtocoloLista`) possui múltiplas páginas:
- Sem `--pagina` nem `--todas`: lê somente a página inicial observada (zero POST).
- `--pagina N` (1-based): navega via POST no paginador Infra até a página N e inclui `pagina_atual` na saída JSON; páginas inexistentes falham com `PaginaDeBlocosNaoOferecida` sem POST extra fora do intervalo.
- `--todas`: percorre continuamente todas as páginas de `tblProtocolosBlocos`, exige unicidade dos itens e restaura a página inicial.

O estado em `bloco.estado` provém da linha exata da lista que ofereceu o link,
não é inferido a partir dos itens do detalhe. O detalhe apresenta
`bloco.numero`, `bloco.tipo`,
`total_declarado`, `faixa_observada` e os `itens` da
`tblProtocolosBlocos`. Os campos Processo e Anotações devem existir;
Documento é exigido em blocos de assinatura. Para blocos internos e de
reunião, o detalhe representa processos, sem as chaves `documento` e
`tipo` quando essas colunas não foram publicadas (nunca `null`, #749);
não inferir documento a partir de
uma célula vazia.
A coluna é selecionada por cabeçalho, não por índice fixo.

Quando a âncora do NUP publica identidades decimais únicas em
`procedimento_trabalhar`, a saída inclui `id_procedimento` e, para um
documento, `id_documento`. O campo `url` requer registro local de que
a instalação aceita a entrada sem assinatura para o alvo. A URL usa a
origem da sessão e inclui só a ação e os ids.

Cabeçalho desconhecido, lista incompleta e detalhe com legenda
incoerente falham fechados, com subcódigo próprio. Se N não estiver
na página atual, `bloco_nao_encontrado_na_pagina` **não significa**
que o bloco não exista nas demais páginas.

**WIP:** paginação do detalhe e variações de listas sem tabela ainda
aguardam replay e observação. A ampliação tipada aqui é sintética até
confronto bilateral com a cassette PEN1 e validação em treinamento.
Não contornar lacunas com HTML presumido.
Referência de cenários: Todos `blocos.ler`, `blocos_lista.py`,
`tests/paginas_reais/bloco_com_documentos.html` @323eb01;
cassettes `bloco-obter-concluido-*`.

Na bancada sintética, a criação confirmada materializa o detalhe vazio da
nova identidade na mesma transação da lista. Assim, o bloco recém-criado
pode ser consultado e receber documentos sem semeadura manual. Uma linha
histórica sem detalhe observado continua distinta de um bloco vazio. Esta
composição não comprova o comportamento do SEI externo.

Na mesma bancada, a criação também inicializa o cadastro vazio de destinos
(grupo `null`, conforme formulário de criação). A unidade geradora só é
persistida quando observada em Controle semanticamente válido; não se
inferem vínculos receptores nem se completam cadastros históricos. A
alteração do primeiro destino usa o comando e a releitura já existentes.
