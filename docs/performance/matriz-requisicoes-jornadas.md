# Jornadas e entradas por ID

Consulte os totais por operação na [matriz de requisições](matriz-requisicoes.md).

## Reúso entre comandos

Conte as requisições de cada etapa na ordem em que a pessoa usa os comandos e some o total. A etapa anterior pode guardar uma oferta que a seguinte usa na mesma sessão e unidade. Se uma consulta extra servir apenas para aquecer o índice, inclua seu custo na jornada.

Para medir o ganho de uma mudança, compare as duas versões com o mesmo estado
inicial do índice e some os pedidos da mesma sequência. Para medir o efeito de
ligar o índice, compare os modos na mesma versão. Registre em qual etapa cada
pedido é economizado.

| Jornada | Primeira etapa | Etapa seguinte | Total | Fonte |
| --- | --- | --- | --- | --- |
| Fazer a prévia e confirmar a alteração da descrição do mesmo documento | 3 na prévia com índice inicialmente vazio. Sem índice, 5. | Com o mesmo índice, a confirmação cai de 5 para 3. O formulário atual e a releitura continuam na trilha, com um único POST. Sem índice, a confirmação faz 7. | 8 → 6 com índice. Sem índice, 12. | [Antes da mudança](https://github.com/franklinbaldo/ies/actions/runs/48480011489) · [Com a oferta da prévia](https://github.com/franklinbaldo/ies/actions/runs/48479690987) · [Bancada CLI](../../tests/aies_documento_criar_cli/alterar_descricao.rs) |
| Diagnosticar a sessão e abrir o painel da unidade ativa | `status` local faz 0 requisições. `status --verificar-controle-web` faz 1 GET nos dois cenários. | O painel faz 2 GETs sem índice ou 1 ao reutilizar a oferta do Controle consultado pelo diagnóstico Web. | 3 → 2 | [Bancada CLI](../../tests/aies_comentarios_cli/unidade_painel.rs) |
| Ler o Controle após a sessão vencer, com renovação pelo próprio comando | 1 GET detecta o vencimento | 5 para login no roteiro UnB e 1 GET para refazer a leitura | 7 | [Bancada de transporte](../../src/sessao_login/tests_relogin.rs#L189) |
| Ler o Controle após a sessão vencer, quando outro processo já a renovou | 1 GET detecta o vencimento | 1 GET com a sessão nova, sem novo login neste comando | 2 neste comando | [Bancada de transporte](../../src/sessao_login/tests_relogin.rs#L224) |
| Listar um catálogo completo de tipos de processo e abrir a prévia de criação | 2 GETs | 3 → 2 ao reusar a oferta do catálogo | 5 → 4 | [Bancada CLI](../../tests/aies_processo_criar_cli/catalogo.rs) |
| Fazer a prévia e confirmar a criação de documento relacionado a uma publicação | 5 requisições | 10 → 7 sem índice ao reusar o link da árvore da abertura, ou 5 com o índice aquecido pela prévia | 15 → 12 sem índice, 10 com índice | [Bancada CLI](../../tests/aies_documento_criar_cli/relacionada.rs) |
| Criar um processo e consultar sua árvore na mesma sessão e unidade | 7 requisições na confirmação, com índice inicialmente vazio | 1 GET ao reusar o link registrado na criação | 8 | [Bancada CLI](../../tests/aies_processo_criar_cli/jornada.rs) |
| Duplicar um documento e consultar a cópia na mesma sessão | 7 requisições na confirmação, com índice desligado ou inicialmente vazio | 4 sem índice; 1 GET ao reusar o link da árvore registrado pela confirmação | 11 → 8 | [Bancada CLI](../../tests/aies_processo_criar_cli/duplicacao.rs) |
| Ler a versão base, confirmar a edição e consultar a versão publicada no editor sintético | 6 requisições para ler a base em ambos os cenários | Com índice desligado, 10 para confirmar e 6 para consultar a nova versão. Com índice inicialmente vazio, 7 para confirmar e 3 para consultar, usando a árvore guardada. Ambos fazem um POST de edição e conferem a versão após o POST. | 22 → 16 | [Bancada CLI anti-IES](../../tests/aies_documento_cli/testes_editor.rs) |
| Incluir um PDF externo, abrir o processo e exportar PDF ou ZIP sem informar unidade | Incluir custa 10 com a oferta válida da árvore, com índice desligado ou inicialmente vazio | Sem índice, 4 para abrir e 7 para exportar. Com o índice preparado pela inclusão, 1 para abrir e 4 para exportar. | 21 → 15 | [Bancada CLI anti-IES](../../tests/aies_pdf_externo_cli/medicoes_exportacao.rs) |
| Incluir um PDF externo, abrir o processo e exportar PDF ou ZIP com `--unidade TESTE` na exportação | Incluir custa 10 com a oferta válida da árvore, com índice desligado ou inicialmente vazio | Sem índice, 4 para abrir e 7 para exportar. Com o índice preparado pela inclusão, 1 para abrir e 5 para exportar, incluindo a conferência da unidade. | 21 → 16 | [Bancada CLI anti-IES](../../tests/aies_pdf_externo_cli/medicoes_exportacao.rs) |
| Buscar um processo pelo NUP pontuado ou por seus 17 dígitos e abrir a árvore pelo NUP pontuado na mesma sessão e unidade | 3 requisições. A busca termina no POST e guarda o destino do 302. | A abertura custa 4 sem índice ou 2 ao reusar a oferta e conferir o NUP publicado na árvore. | 7 → 5 com ambas as grafias da busca | [Bancada CLI anti-IES](../../tests/aies_documento_buscar_cli/processos.rs) · [Ensaio PEN3](../validacao-live/2026-11-04-processo-buscar.md) |
| Buscar processos na página 2 com autocomplete e abrir um resultado até a árvore | 5 requisições | 3 → 2 ao usar o link de trabalho publicado no resultado | 8 → 7 | [PEN3](../validacao-live/2026-12-09-pen3-busca-abrir-processo.md) |
| Buscar um documento pelo número exato e abrir o conteúdo ou listar suas versões na mesma sessão e unidade | 3 requisições em ambos os cenários. A busca guarda o destino do 302 sem segui-lo. | Cada leitura custa 5 com índice desligado ou 3 ao reusar o link e verificar o número na árvore. | 8 → 6 em cada jornada | [Bancada CLI](../../tests/aies_documento_buscar_cli/abrir_resultado.rs) · [Cassette Goiás](../../cassettes/go/documento-numero-e-busca-go--f26b4140acb8.md) |
| Buscar um documento pelo número exato e listar suas versões em outro comando | A busca custa 3 nos dois cenários e guarda a oferta na sessão A | Sessão ativa: 3 para listar. Sessão vencida: 1 tentativa com A, 4 pedidos de relogin pela CLI e 5 de leitura fresca com B (10 no comando) | 6 ativa; 13 após relogin | [PR #1478 com a bancada](https://github.com/franklinbaldo/ies/pull/1478) · [Focal Linux](https://github.com/franklinbaldo/ies/actions/runs/48468456580) |
| Buscar documentos diretamente na segunda página e abrir o resultado na mesma sessão e unidade | 4 requisições em ambos os cenários | 5 com o índice desligado e 3 com o índice inicialmente vazio, ao reusar o link de trabalho publicado na busca e conferir a árvore antes de ler o conteúdo | 9 → 7 | [Bancada CLI](../../tests/aies_documento_buscar_cli/abrir_resultado.rs) |
| Buscar documentos na primeira página, avançar à segunda e abrir o resultado na mesma sessão e unidade | 3 requisições em ambos os cenários | Com índice desligado, `--pagina 2` custa 4 e abrir custa 5. Com índice inicialmente vazio, `--continuar` custa 1 e abrir custa 3. | 12 → 7 | [Bancada CLI](../../tests/aies_documento_buscar_cli/abrir_resultado.rs) |
| Buscar documentos diretamente na segunda página e listar as versões do resultado na mesma sessão e unidade | 4 requisições nos dois cenários | Listar custa 5 com o índice desligado ou 3 ao reusar o link de trabalho publicado na busca. | 9 → 7 | [Bancada CLI](../../tests/aies_documento_buscar_cli/abrir_resultado.rs) |
| Buscar pelo número exato, fazer a prévia e confirmar um comentário no mesmo documento | 3 requisições para buscar nos dois cenários | Sem índice, 6 na prévia e 8 na confirmação. Com índice inicialmente vazio, a prévia custa 4 ao reusar a oferta da busca, e a confirmação custa 5 ao reusar a árvore da prévia. A confirmação faz um POST e relê a lista depois da escrita. | 17 → 12 | [Bancada CLI anti-IES](../../tests/aies_comentarios_cli/documento_comentar_indexado.rs) · [Cassette de comentários da UFRJ](../../cassettes/ufrj/comentarios-ciclo-ufrj--6a443c99186b.md) |
| Fazer a prévia e confirmar uma anotação de processo | 4 na prévia, com índice inicialmente vazio ou desligado | 6 → 5 na confirmação com trabalho guardado na prévia | 10 → 9 | [Bancada CLI](../../tests/aies_anotacao_cli/reuso_indexado.rs) |
| Mover documento e baixá-lo pelo número, com ou sem NUP de destino, na mesma sessão e unidade | Mover: 10 requisições, com índice desligado ou inicialmente vazio | Baixar: 5 sem índice ou 2 com a árvore documental do destino guardada. O PDF e o SHA-256 coincidem. Com `--unidade TESTE`, o IES verifica a unidade na tela de trabalho. | 15 → 12 nas duas variantes. Com `--processo` e índice inicialmente vazio, a mudança anterior já havia reduzido 13 → 12. | [Bancada A/B CLI](../../tests/aies_documento_interprocessos_cli/baixar_reuso.rs) · [Bancada sem NUP explícito](https://github.com/franklinbaldo/ies/actions/runs/48466911426) |
| Fazer a prévia e confirmar a atribuição de processo | 5 na prévia com índice desligado ou inicialmente vazio | A confirmação custa 7 sem índice e 5 com o trabalho e a árvore publicados pela prévia no SQLite. Ambas fazem um POST e GET independente da árvore após o POST. | 12 sem índice; 10 com índice inicialmente vazio | [Bancada CLI anti-IES](../../tests/aies_atribuicao_cli/jornada.rs) |
| Buscar processo pelo NUP exato e fazer prévia e confirmação da atribuição na mesma sessão/unidade | A busca custa 3 nos dois cenários e publica a oferta do processo | Sem índice: prévia 5 e confirmação 7. Com índice inicialmente vazio: prévia 3 e confirmação 5. A confirmação mantém um POST mutador e GET independente da árvore. No controle pré-#1466, o índice inicialmente vazio custou 12 (3+4+5); com a oferta da busca, custa 11 (3+3+5), redução incremental de uma requisição na jornada. | 15 → 11; pré-#1466: 15 → 12 | [Bancada CLI anti-IES](../../tests/aies_atribuicao_cli/busca_nup_jornada.rs) |
| Concluir um processo e reabri-lo na mesma sessão e unidade | 7 requisições para concluir, com índice desligado ou inicialmente vazio | 7 sem índice e 5 ao reusar o trabalho que a conclusão guardou. Cada confirmação relê a árvore após a escrita. | 14 → 12 | [Bancada CLI](../../tests/aies_processo_enviar_cli/concluir.rs) |
| Fazer a prévia e confirmar o envio de um processo a uma unidade | 6 requisições com índice desligado ou inicialmente vazio | 8 sem índice e 6 ao reusar o trabalho guardado pela prévia, com ou sem `--manter-aberto`. Ambos consultam o autocomplete, enviam um POST mutador e releem a árvore. | 14 → 12 | [Bancada CLI](../../tests/aies_processo_enviar_cli/reuso.rs) |
| Listar os acessos externos, fazer a prévia e confirmar a revogação de um acesso | 4 para listar nos dois cenários | Sem índice, 5 na prévia e 7 na confirmação. Com índice inicialmente vazio, 3 na prévia e 5 na confirmação ao reusar a árvore publicada na listagem. O POST é seguido pela releitura da lista. | 16 → 12 | [Bancada CLI](../../tests/aies_comentarios_cli/acessos_externos/cancelamento_arvore.rs) |
| Fazer a prévia e confirmar ciência em um documento | 4 na prévia com índice inicialmente vazio | 5 na confirmação com a árvore guardada na prévia | 9 | [Bancada CLI](../../tests/aies_documento_cli/testes_ciencia_reuso.rs) |
| Fazer a prévia e confirmar ciência em um processo na mesma sessão e unidade | 4 requisições com índice desligado ou inicialmente vazio | 8 com índice desligado e 6 ao reusar o link de trabalho guardado pela prévia. A confirmação mantém um GET mutador e relê a lista de ciências. | 12 → 10 | [Bancada CLI](../../tests/aies_documento_cli/testes_ciencia_processo.rs) |
| Listar `unidade recebidos` e atribuir o processo exibido na mesma sessão | 1 GET da lista, que oferece o link assinado e a associação NUP↔ID | Sem índice, a confirmação custa 6 (Controle, trabalho, árvore, formulário, POST e releitura). Com SQLite inicialmente vazio, custa 5 ao usar a oferta da linha; a releitura fresca da árvore é mantida | 7 → 6 no total, um POST e estado final conferido | [Bancada CLI anti-IES](../../tests/aies_atribuicao_cli/listagem_reuso.rs) · [Colheita do Controle](../../src/colheita_do_controle.rs) |
| Fazer a prévia e confirmar uma assinatura com `--processo`, quando o Controle publica o trabalho | 5 na prévia, com índice inicialmente vazio ou desligado | 7 sem índice e 5 com a árvore guardada pela prévia | 12 → 10 | [Bancada de transporte](../../src/documento_assinar/tests_fluxo.rs) |
| Fazer a prévia, confirmar o agendamento de uma publicação e cancelar o agendamento | 5 na prévia com índice inicialmente vazio ou desligado | Sem índice, 9 → 8 para agendar e 8 → 7 para cancelar. Com índice, 7 → 6 e 6 → 5. Cada confirmação relê a árvore e o agendamento também relê a lista. | 22 → 20 sem índice, 18 → 16 com índice | [Bancada CLI](../../tests/aies_documento_cli/testes_publicacao.rs#L70) |
| Abrir a primeira página de duas buscas de documentos e repetir a segunda página da primeira busca após intercalá-las | 3 + 3 nas primeiras páginas | 1 POST em cada uso da continuação | 8 nas quatro invocações | [PEN3](../validacao-live/2026-12-09-pen3-pesquisa-continuacao-documentos.md) |
| Fazer a prévia e confirmar a exclusão de um processo vazio | 3 GETs | 7 → 6 ao reusar o link de trabalho. A confirmação relê o Controle e pesquisa o NUP após a escrita | 10 → 9 | [Bancada CLI](../../tests/aies_processo_criar_cli/exclusao.rs) |
| Fazer a prévia e confirmar a desativação, reativação, alteração e exclusão do mesmo marcador | 2 GETs na primeira prévia | 29 → 22 ao reusar o catálogo, com um POST por confirmação e releitura fresca | 31 → 24 | [Bancada CLI](../../tests/aies_marcadores_cli/reuso_mutacoes_catalogo.rs) |
| Listar os acessos externos, liberar um acesso, revogar o mesmo acesso e listar de novo | 4 na listagem inicial nos dois cenários | Com índice inicialmente vazio: liberação 5 + 7, revogação 3 + 5 e listagem final 3. Sem índice: liberação 6 + 8, revogação 5 + 7 e listagem final 4. Cada confirmação faz um POST e relê a lista. | 34 → 27 | [Bancada CLI](../../tests/aies_comentarios_cli/acessos_externos/liberacao_reuso.rs) |

Na jornada de busca por NUP seguida da abertura da árvore, a versão anterior
já guardava o formulário de pesquisa rápida. Com o índice ligado, a jornada
custava 6 requisições (3 na busca e 3 na abertura). Guardar o destino do
`302` reduz a abertura para 2 e a jornada para 5.
[Controle no código anterior](https://github.com/franklinbaldo/ies/actions/runs/48465693961)
· [Bancada com o reúso do 302](https://github.com/franklinbaldo/ies/actions/runs/48462274438)

As [jornadas de unidades, grupos e blocos](matriz-requisicoes-jornadas-unidades.md) também mostram os totais por etapa.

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
