# Jornadas e entradas por ID

Consulte os totais por operação na [matriz de requisições](matriz-requisicoes.md).

## Reúso entre comandos

Conte as requisições de cada etapa na ordem em que a pessoa usa os comandos e some o total. A etapa anterior pode guardar uma oferta que a seguinte usa na mesma sessão e unidade. Se uma consulta extra servir apenas para aquecer o índice, inclua seu custo na jornada.

| Jornada | Primeira etapa | Etapa seguinte | Total | Fonte |
| --- | --- | --- | --- | --- |
| Ler o Controle após a sessão vencer, com renovação pelo próprio comando | 1 GET detecta o vencimento | 5 para login no roteiro UnB e 1 GET para refazer a leitura | 7 | [Bancada de transporte](../../src/sessao_login/tests_relogin.rs#L189) |
| Ler o Controle após a sessão vencer, quando outro processo já a renovou | 1 GET detecta o vencimento | 1 GET com a sessão nova, sem novo login neste comando | 2 neste comando | [Bancada de transporte](../../src/sessao_login/tests_relogin.rs#L224) |
| Listar um catálogo completo de tipos de processo e abrir a prévia de criação | 2 GETs | 3 → 2 ao reusar a oferta do catálogo | 5 → 4 | [Bancada CLI](../../tests/aies_processo_criar_cli/catalogo.rs) |
| Fazer a prévia e confirmar a criação de documento relacionado a uma publicação | 5 requisições | 10 → 7 sem índice ao reusar o link da árvore da abertura, ou 5 com o índice aquecido pela prévia | 15 → 12 sem índice, 10 com índice | [Bancada CLI](../../tests/aies_documento_criar_cli/relacionada.rs) |
| Criar um processo e consultar sua árvore na mesma sessão e unidade | 7 requisições na confirmação, com índice inicialmente vazio | 1 GET ao reusar o link registrado na criação | 8 | [Bancada CLI](../../tests/aies_processo_criar_cli/jornada.rs) |
| Duplicar um documento e consultar a cópia na mesma sessão | 7 requisições na confirmação, com índice desligado ou inicialmente vazio | 4 sem índice; 1 GET ao reusar o link da árvore registrado pela confirmação | 11 → 8 | [Bancada CLI](../../tests/aies_processo_criar_cli/duplicacao.rs) |
| Incluir um PDF externo, abrir o processo e exportar PDF ou ZIP sem informar unidade | Incluir custa 10 com a oferta válida da árvore, com índice desligado ou inicialmente vazio | Sem índice, 4 para abrir e 7 para exportar. Com o índice preparado pela inclusão, 1 para abrir e 4 para exportar. | 21 → 15 | [Bancada CLI anti-IES](../../tests/aies_pdf_externo_cli/medicoes_exportacao.rs) |
| Incluir um PDF externo, abrir o processo e exportar PDF ou ZIP com `--unidade TESTE` na exportação | Incluir custa 10 com a oferta válida da árvore, com índice desligado ou inicialmente vazio | Sem índice, 4 para abrir e 7 para exportar. Com o índice preparado pela inclusão, 1 para abrir e 5 para exportar, incluindo a conferência da unidade. | 21 → 16 | [Bancada CLI anti-IES](../../tests/aies_pdf_externo_cli/medicoes_exportacao.rs) |
| Buscar processos na página 2 com autocomplete e abrir um resultado até a árvore | 5 requisições | 3 → 2 ao usar o link de trabalho publicado no resultado | 8 → 7 | [PEN3](../validacao-live/2026-12-09-pen3-busca-abrir-processo.md) |
| Buscar documentos diretamente na segunda página e abrir o resultado na mesma sessão e unidade | 4 requisições em ambos os cenários | 5 com o índice desligado e 3 com o índice inicialmente vazio, ao reusar o link de trabalho publicado na busca e conferir a árvore antes de ler o conteúdo | 9 → 7 | [Bancada CLI](../../tests/aies_documento_buscar_cli/abrir_resultado.rs) |
| Fazer a prévia e confirmar uma anotação de processo | 4 na prévia, com índice inicialmente vazio ou desligado | 6 → 5 na confirmação com trabalho guardado na prévia | 10 → 9 | [Bancada CLI](../../tests/aies_anotacao_cli/reuso_indexado.rs) |
| Fazer a prévia e confirmar a atribuição de processo | 5 na prévia com índice desligado ou inicialmente vazio | A confirmação custa 7 sem índice e 5 com o trabalho e a árvore publicados pela prévia no SQLite. Ambas fazem um POST e GET independente da árvore após o POST. | 12 sem índice; 10 com índice inicialmente vazio | [Bancada CLI anti-IES](../../tests/aies_atribuicao_cli/jornada.rs) |
| Concluir um processo e reabri-lo na mesma sessão e unidade | 7 requisições para concluir, com índice desligado ou inicialmente vazio | 7 sem índice e 5 ao reusar o trabalho que a conclusão guardou. Cada confirmação relê a árvore após a escrita. | 14 → 12 | [Bancada CLI](../../tests/aies_processo_enviar_cli/concluir.rs) |
| Listar os acessos externos, fazer a prévia e confirmar a revogação de um acesso | 4 para listar nos dois cenários | Sem índice, 5 na prévia e 7 na confirmação. Com índice inicialmente vazio, 3 na prévia e 5 na confirmação ao reusar a árvore publicada na listagem. O POST é seguido pela releitura da lista. | 16 → 12 | [Bancada CLI](../../tests/aies_comentarios_cli/acessos_externos/cancelamento_arvore.rs) |
| Fazer a prévia e confirmar ciência em um documento | 4 na prévia com índice inicialmente vazio | 5 na confirmação com a árvore guardada na prévia | 9 | [Bancada CLI](../../tests/aies_documento_cli/testes_ciencia_reuso.rs) |
| Fazer a prévia e confirmar ciência em um processo na mesma sessão e unidade | 4 requisições com índice desligado ou inicialmente vazio | 8 com índice desligado e 6 ao reusar o link de trabalho guardado pela prévia. A confirmação mantém um GET mutador e relê a lista de ciências. | 12 → 10 | [Bancada CLI](../../tests/aies_documento_cli/testes_ciencia_processo.rs) |
| Fazer a prévia e confirmar uma assinatura com `--processo`, quando o Controle publica o trabalho | 5 na prévia, com índice inicialmente vazio ou desligado | 7 sem índice e 5 com a árvore guardada pela prévia | 12 → 10 | [Bancada de transporte](../../src/documento_assinar/tests_fluxo.rs) |
| Fazer a prévia, confirmar o agendamento de uma publicação e cancelar o agendamento | 5 na prévia com índice inicialmente vazio ou desligado | Sem índice, 9 → 8 para agendar e 8 → 7 para cancelar. Com índice, 7 → 6 e 6 → 5. Cada confirmação relê a árvore e o agendamento também relê a lista. | 22 → 20 sem índice, 18 → 16 com índice | [Bancada CLI](../../tests/aies_documento_cli/testes_publicacao.rs#L70) |
| Abrir a primeira página de duas buscas de documentos e repetir a segunda página da primeira busca após intercalá-las | 3 + 3 nas primeiras páginas | 1 POST em cada uso da continuação | 8 nas quatro invocações | [PEN3](../validacao-live/2026-12-09-pen3-pesquisa-continuacao-documentos.md) |
| Listar grupos de envio, fazer a prévia e criar um grupo com dois membros | 2 GETs para listar | 4 na prévia e 7 na confirmação, reaproveitando a oferta do catálogo | 13 | [Bancada CLI](../../tests/aies_grupo_envio_criar_cli/reuso.rs#L13) |
| Listar grupos de envio, fazer a prévia e alterar um grupo | 2 GETs para listar | 2 na prévia e 5 na confirmação, com releitura da lista e do grupo | 9 | [Bancada CLI](../../tests/aies_grupo_envio_criar_cli/reuso.rs#L64) |
| Listar grupos de envio, fazer a prévia e excluir um grupo | 2 GETs para listar | 2 na prévia e 4 na confirmação, com releitura da lista | 8 | [Bancada CLI](../../tests/aies_grupo_envio_criar_cli/reuso.rs#L113) |
| Fazer a prévia, criar ou renomear um grupo de blocos e listar os grupos em outro comando | Sem índice, começa pela prévia de 4 requisições. Com índice, começa por uma listagem de 3 GETs. | Sem índice, 6 na confirmação e 3 na listagem final. Com índice, 2 na prévia, 4 na confirmação e 1 na listagem final. | 13 sem índice ou 10 com índice, incluindo a listagem inicial | [Bancada CLI](../../tests/aies_bloco_cli/grupo_criar.rs) |
| Fazer a prévia, excluir um grupo de blocos e listar os grupos em outro comando | Sem índice, começa pela prévia de 3 requisições. Com índice, começa por uma listagem de 3 GETs. | Sem índice, 5 na confirmação e 3 na listagem final. Com índice, 1 na prévia, 3 na confirmação e 1 na listagem final. | 11 sem índice ou 8 com índice, incluindo a listagem inicial | [Bancada CLI](../../tests/aies_bloco_cli/grupo_criar.rs) |
| Confirmar as colunas e consultá-las em outro comando, partindo da visão detalhada | 2 GETs quando a configuração já está como pedida, ou 4 requisições quando muda | 2 GETs de consulta independente | 4 sem mudança, 6 com mudança | [Bancada CLI](../../tests/aies_unidade_cli/colunas.rs) |
| Listar blocos de assinatura e devolver um bloco recebido | 2 GETs | 7 → 5 ao usar a oferta da lista antes e depois do POST | 9 → 7 | [Bancada CLI](../../tests/aies_bloco_cli/devolver.rs) |
| Listar blocos de assinatura, fazer prévia e confirmar a disponibilização | 2 GETs | 15 → 12 ao reutilizar a lista (prévia 5 → 4; confirmação 10 → 8) | 17 → 14 | [Bancada CLI](../../tests/aies_bloco_cli/cadeia/disponibilizar_reuso.rs) |
| Criar um bloco de assinatura e incluir um documento nele no mesmo SQLite | Criação: 5 requisições nos dois modos, incluindo a primeira descoberta do Controle e lista | Inclusão: 11 com índice desligado; 9 com índice vazio, reusando a oferta da criação. Ambos fazem um POST de pesquisa rápida e um POST mutador. Disponibilização não entra: o bloco recém-criado não tem oferta sintética de geradora/destinos. | 16 → 14, mesmo recibo e estado final | [Bancada CLI](../../tests/aies_documento_cli/testes_bloco_incluir_jornada.rs) |
| Criar, acrescentar destino oferecido, incluir documento, listar, fazer prévia e confirmar disponibilização | Criação: 5 nos dois modos, com a primeira descoberta do Controle e lista. A fixture oferece a unidade receptora pelo catálogo sintético; `bloco alterar --para` acrescenta o destino pela CLI. | Alteração 10 → 8; inclusão 11 → 9; listagem 2 → 1; prévia 5 → 4; confirmação 10 → 8. Um POST mutador em cada escrita; a inclusão também faz POST de busca rápida. | 43 → 35, recibos iguais; estado final Disponibilizado e documento no detalhe | [Bancada CLI anti-IES](../../tests/aies_documento_cli/testes_bloco_disponibilizar_jornada.rs) |
| Listar blocos, fazer prévia e confirmar a conclusão, depois fazer prévia e confirmar a reabertura | 2 GETs | 17 → 11 ao reusar a oferta da lista, com filtro nas etapas que consultam o bloco concluído | 19 → 13 | [Bancada CLI](../../tests/aies_bloco_cli/cadeia/ciclo_reuso.rs) |
| Listar blocos de assinatura, fazer a prévia e confirmar a exclusão de um bloco vazio | 2 GETs | 10 → 7 ao reusar a oferta da lista. A releitura mantém o filtro de todos os estados | 12 → 9 | [Bancada CLI](../../tests/aies_bloco_cli/excluir_cadeia.rs) |
| Listar blocos de assinatura, fazer a prévia e confirmar o cancelamento da disponibilização | 2 GETs | 13 → 10 ao reusar a oferta da lista, com releitura de lista, cadastro e documentos | 15 → 12 | [Bancada CLI](../../tests/aies_bloco_cli/cancelar_disponibilizacao_cadeia.rs) |
| Fazer a prévia e confirmar a exclusão de um processo vazio | 3 GETs | 7 → 6 ao reusar o link de trabalho. A confirmação relê o Controle e pesquisa o NUP após a escrita | 10 → 9 | [Bancada CLI](../../tests/aies_processo_criar_cli/exclusao.rs) |
| Fazer a prévia e confirmar a desativação, reativação, alteração e exclusão do mesmo marcador | 2 GETs na primeira prévia | 29 → 22 ao reusar o catálogo, com um POST por confirmação e releitura fresca | 31 → 24 | [Bancada CLI](../../tests/aies_marcadores_cli/reuso_mutacoes_catalogo.rs) |
| Listar os acessos externos, liberar um acesso, revogar o mesmo acesso e listar de novo | 4 na listagem inicial nos dois cenários | Com índice inicialmente vazio: liberação 5 + 7, revogação 3 + 5 e listagem final 3. Sem índice: liberação 6 + 8, revogação 5 + 7 e listagem final 4. Cada confirmação faz um POST e relê a lista. | 34 → 27 | [Bancada CLI](../../tests/aies_comentarios_cli/acessos_externos/liberacao_reuso.rs) |

## Entradas por ID sem `infra_hash`

Com a sessão ativa e os IDs internos conhecidos, o IES usa a entrada direta
quando precisa descobrir o link assinado. Conte o GET da entrada e o GET
ao destino do `302` separadamente. As duas formas usam
`procedimento_trabalhar`. [Decisão e ensaios](../arquitetura/0003-indice-local.md)

| Destino | IDs na entrada | Até o resultado | Evidência do aceite |
| --- | --- | --- | --- |
| Árvore do processo | `id_procedimento` | 3 GETs, incluindo a árvore | [UnB, Goiás e PEN1](../validacao-live/2026-11-03-processo-obter-arvore.md#resultado) |
| Conteúdo do documento interno | `id_procedimento` e `id_documento` | 4 GETs, incluindo árvore e conteúdo | [Aceite na UnB](../arquitetura/0003-indice-local.md) · [Fluxo de 4 GETs em bancada](../../src/processo_obter/tests_documento_indice.rs) |

Um link assinado da árvore já guardado na mesma sessão leva ao processo
com 1 GET e ao documento com 2. Com apenas o link de trabalho guardado,
os totais são 2 e 3. O caminho por ID dispensa o GET do Controle e o POST
da busca quando o IES já sabe os IDs. Se a ação de pesquisa rápida já
estiver guardada, os totais empatam. As rotas `documento_visualizar` e
`procedimento_visualizar` sem assinatura foram recusadas nas formas
testadas. [Decisão e ensaios](../arquitetura/0003-indice-local.md)
