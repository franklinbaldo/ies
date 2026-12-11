---
type: Guide
title: Estados das leituras do IES
description: Completude, paginação e evidências das consultas do IES
---

# Estados das leituras do IES

Use este mapa para conferir o que uma leitura pode afirmar antes de
publicar seu resultado, registrar uma oferta no índice ou autorizar
uma escrita. Consulte também os [estados e transições do
IES](estados-do-ies.md).

| Fluxo | Estados que afetam a próxima ação | Evidência |
| --- | --- | --- |
| Resolver processo ou documento | Um identificador pode vir do índice, da pesquisa ou do Controle. Um endereço guardado pode abrir o alvo, envelhecer ou abrir uma identidade divergente. O fluxo decide entre reaproveitar, invalidar o endereço consultado ou voltar à descoberta. | [Origem da resolução](../../src/processo_obter.rs) · [Links guardados](../../src/processo_obter/fluxo/links_guardados.rs) |
| Conferir a árvore | A árvore pode ter todas as pastas conferidas, ainda ter pastas fechadas ou omitir documentos por inconsistência. A consulta pontual pode usar um documento já visível; comprovar a ausência de um documento exige a árvore inteira. | [Conferência](../../src/arvore_processo/conferencia_parcial.rs) · [Abertura das pastas](../../src/processo_obter/pastas.rs) · [Prova de ausência](../../src/documento_excluir/confirmacao.rs) |
| Obter detalhes do processo | Andamentos, propriedades e marcadores têm, cada um, estados próprios de leitura ou omissão pelo pedido. A lista de marcadores vazia indica leitura sem itens. A omissão tem motivo próprio no recibo. | [Estados das seções](../../src/processo_obter.rs) · [Saída da consulta](../../src/processo_obter_cli.rs) |
| Ler histórico | O servidor publica uma visão resumida ou completa. Pedir a visão completa pode exigir outra submissão. O leitor confere a identidade do histórico, a visão recebida e a contagem declarada. | [Histórico do processo](../../src/historico_processo.rs) · [Troca de visão](../../src/historico_processo/visao.rs) |
| Buscar processos e documentos | A resposta pode trazer lista, ausência de resultados para a conta e a unidade atuais ou redirecionamento identificado. Os critérios resolvidos e a faixa pertencem à busca atual. A continuação só usa a oferta do formulário quando a geração, a unidade e a página conferem. | [Classificação da resposta](../../src/pesquisa_web/resposta.rs) · [Transições da continuação](transicoes-continuacao-pesquisa.md) |
| Publicar uma continuação | A publicação atualiza o ID quando o cursor guardado ainda é o que a chamada leu. Se outra chamada guardou a mesma próxima página, o ID é reutilizado. Se guardou outra página, a publicação da resposta local cria outro ID. | [Avanço atômico](../../src/indice_local/continuacoes.rs) · [Publicação](../../src/pesquisa_web/continuacao.rs) |
| Ler a caixa da unidade | O Controle pode servir outra visão ou outra página. O fluxo confere a unidade, interpreta a visão servida e planeja a página. A posição atual, a faixa observada e o paginador determinam se é possível avançar. | [Troca e paginação](../../src/visao_do_controle/passos.rs) · [Posição da lista detalhada](../../src/visao_do_controle/plano.rs) |
| Percorrer todas as páginas | Na visão detalhada, a leitura começa na primeira página, confere as faixas e rejeita IDs ou NUPs repetidos. O limite de HTML acumulado se aplica conforme chegam as respostas. Na visão resumida, a junção também limita a quantidade de páginas. | [Percurso da visão detalhada](../../src/visao_do_controle/fluxo.rs) · [Junção da visão resumida](../../src/paginas.rs) |
| Paginar grupos de envio | Cada mudança usa uma página oferecida pelo formulário e confere o início, a faixa e a posição da resposta. | [Paginação de grupos de envio](../../src/grupo_envio_cli/paginacao.rs) |
| Interpretar colunas da caixa | O cabeçalho define os papéis publicados. O leitor associa a célula a texto, itens ou marcadores. Uma célula de texto vazia pode omitir a chave no JSON, e uma célula de marcadores vazia publica uma lista vazia. | [Colunas](../../src/caixa_detalhada/colunas.rs) |
| Consultar retornos e prazos | O calendário pode servir o mês inteiro ou publicar links para os dias. Se o mês pedido divergir, a navegação confere os destinos publicados. Quando a seção “Para Devolver” está presente, a leitura exige tabela válida ou aviso explícito de ausência. Cada retorno informa o estado da data e do prazo restante. | [Navegação](../../src/unidade_retornos_web.rs) · [Estados dos retornos](../../src/unidade_retornos.rs) |
| Obter versões de documento | O histórico é vinculado ao documento. A versão atual vem da lista interpretada, e uma versão específica só é selecionada quando há uma entrada correspondente. | [Histórico de versões](../../src/documento_versoes.rs) |
| Reutilizar arquivo de documento | O cache verifica a identidade do documento e separa a versão e o hash no nome do arquivo. Um destino existente só satisfaz uma nova gravação se a privacidade, o tipo de arquivo e o conteúdo conferirem. | [Cache documental](../../src/cache_documento.rs) |
| Extrair texto de PDF | Com `--saida`, a CLI publica o arquivo sem extrair texto. No caminho de extração, o texto nativo pode ser parcial e o OCR pode acrescentar texto, falhar ou estar indisponível. O JSON registra o estado em `extracao_pdf` e o texto no terminal informa a limitação de cobertura. | [Estados da extração](../../src/anexo_documento/pdf.rs) · [Bancada de saída](../../src/documento_obter_cli/anexo.rs) |
| Exportar processo | O formato e a seleção dos documentos vêm das ofertas observadas. Antes de publicar o arquivo, a CLI confere a estrutura do ZIP. Na exportação seletiva, também confere os membros pedidos e lê seus dados até o fim. | [Exportação](../../src/processo_exportar.rs) · [Conferência do ZIP](../../src/processo_exportar/selecao_zip.rs) |

## Modos de leitura de documento

| Opção em `ies documento DOC` | Estado que determina a leitura ou a saída |
| --- | --- |
| `--html-privado ARQUIVO` | O arquivo local é a fonte da identidade e do texto. A CLI exige um único número SEI e confere o título do HTML. `--saida` grava um texto privado local. [Leitura local](../../src/documento_html_privado_cli.rs) |
| `--versao N` | A barra do documento precisa oferecer a lista de versões. A CLI segue o link da versão solicitada e confere o número no rodapé se ele for publicado. `--saida` publica a foto HTML da versão lida. [Versões](../../contracts/cli/documento-obter-versoes.md) |
| `--com-propriedades` | A barra precisa oferecer um formulário de cadastro, cuja rota depende do tipo e da situação do documento. As propriedades só são publicadas depois de conferir o cadastro lido. [Leitura Web](../../contracts/cli/documento-obter-web.md) |
| `--ocultar-inacessiveis` | No lote, só é omitido o item cujo nó foi identificado e cujo conteúdo está sem `.src` publicado. Cancelamento, sessão encerrada e identidade divergente continuam sendo erros. [Leitura em lote](../../contracts/cli/documento-obter-web.md) |
| `--sem-cache` | A leitura deixa de gravar automaticamente o conteúdo no cache. A opção `--saida` ainda pode publicar o arquivo solicitado. [Cache do documento](../../contracts/cli/documento-obter-web.md) |

## Consultas da unidade ativa

| Comando | Estado lido e decisão |
| --- | --- |
| `unidade atual` | A resposta precisa ser reconhecida como Controle de Processos. O rótulo identifica a unidade ativa e, com `--unidade`, precisa coincidir com a sigla solicitada. [Unidade atual](../../contracts/cli/unidade-atual.md) |
| `unidade listar-lixeira` | Na lista preenchida, legenda, total do formulário e quantidade de linhas precisam concordar. A forma vazia observada traz total zero e área da tabela vazia. [Lixeira](../../contracts/cli/unidade-listar-lixeira.md) |
| `unidade painel` | Cada quadro tem colunas, linhas de valores e avisos, que aparecem com rótulo e sem valores. A unidade e a estrutura dos quadros determinam se a resposta pode ser publicada. [Painel](../../contracts/cli/unidade-painel.md) |
| `unidade listar-destinos` | A origem da lupa distingue envio de processo e bloco. A CLI usa a página recebida se ela já corresponder aos filtros e à página solicitados. Caso contrário, envia o POST de pesquisa. A mensagem de ausência de resultados permite devolver zero. [Destinos](../../contracts/cli/unidade-listar-destinos.md) |
| `unidade listar-acompanhamentos` | A página pode trazer uma lista vazia ou oferecer navegação. Ao ler várias páginas, a CLI confere total, faixa e IDs e restaura a posição inicial. [Acompanhamentos](../../contracts/cli/unidade-listar-acompanhamentos.md) |
| `unidade desempenho` | A resposta precisa corresponder ao período e ao modo, geral ou só concluídos. A bancada só publica o resultado quando tem observação para essa unidade, período e modo. [Desempenho](../../contracts/cli/unidade-desempenho.md) |

O leitor do painel aceita um quadro só com legenda e cabeçalho e publica
`linhas: []`. A inspeção dos sete cards do replay encontrou linhas de
dados em todos os 47 quadros. Em cinco instalações, o painel também
publicou um aviso com uma célula que ocupa a largura da linha. O acervo
ainda não distingue a forma de um quadro legitimamente vazio da de uma
resposta incompleta. [Cards do replay](../../src/unidade_painel/acervo.rs)

## Completude da árvore

A conferência de pastas e a abertura posterior registram a
`CoberturaDosDocumentos` como árvore inteira, pastas fechadas ou
documentos omitidos com a causa. A CLI deriva o aviso e os campos do
recibo desse estado. [Representação da árvore](../../src/arvore_processo.rs)

| Estado | Cobertura completa | Documentos incluídos | Aviso |
| --- | --- | --- | --- |
| Árvore conferida | Sim | Sim | Ausente |
| Parte dos documentos visível | Não | Sim | Ausente |
| Consulta informativa sem lista confiável de documentos | Não | Não | Causa da consulta parcial |

Na terceira linha, o fluxo conserva a identidade do processo e
limpa as listas de pastas, documentos e documentos movidos. O modo
estrito trata a inconsistência como erro. A saída humana mostra o aviso
de leitura parcial e a saída JSON publica `documentos_incluidos: false`
e a causa disponível. [Consulta parcial](../../src/processo_obter/tests_consulta_parcial.rs)
· [Saída da árvore](../../src/processo_obter_cli/saida_da_arvore.rs)

A decisão de provar presença pode usar a identidade de um documento
visível. A decisão de provar ausência ou reconciliar um movimento deve
consultar a completude da árvore inteira. [Abertura por
documento](../../src/processo_obter/pastas.rs) · [Releitura
bilateral](../../src/documento_mover.rs)
