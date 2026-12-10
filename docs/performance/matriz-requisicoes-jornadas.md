# Jornadas e entradas por ID

Consulte os totais por operação na [matriz de requisições](matriz-requisicoes.md).

## Reúso entre comandos

Conte as requisições de cada etapa na ordem em que a pessoa usa os comandos e some o total. A etapa anterior pode guardar uma oferta que a seguinte usa na mesma sessão e unidade. Se uma consulta extra servir apenas para aquecer o índice, inclua seu custo na jornada.

Para medir o ganho de uma mudança, compare as duas versões com o mesmo estado
inicial do índice e some os pedidos da mesma sequência. Para medir o efeito de
ligar o índice, compare os modos na mesma versão. Registre em qual etapa cada
pedido é economizado. Se uma etapa usa a resposta que outra já recebeu, conte
essa requisição na etapa que a fez. Por exemplo, conte o GET do Controle no
login quando o comando continua com a tela autenticada.

Consulte também as [jornadas de pesquisa e de abertura de resultados](matriz-requisicoes-jornadas-busca.md).
Para atribuição, conclusão, reabertura e envio, consulte as [jornadas de tramitação](matriz-requisicoes-jornadas-processos.md).

| Jornada | Primeira etapa | Etapa seguinte | Total | Fonte |
| --- | --- | --- | --- | --- |
| Ler o Controle e, depois, listar acessos do usuário | 1 GET do Controle, com índice SQLite inicialmente vazio | Baseline: a listagem faz 2 GETs. Após a colheita comum da mesma tela, faz 1 GET à oferta literal de `infra_acesso_usuario_listar`, escopada para o mesmo sistema e unidade | 3 → 2 GETs na jornada, em UnB e Goiás | [Replay A/B](../../src/usuario_acessos/acervo.rs#L24) · [Colheita comum](../../src/colheita_do_controle/menus.rs) |
| Fazer a prévia e confirmar a alteração da descrição do mesmo documento | 3 na prévia com índice inicialmente vazio. Sem índice, 5. | Com o mesmo índice, a confirmação cai de 5 para 3. O formulário atual e a releitura continuam na trilha, com um único POST. Sem índice, a confirmação faz 7. | 8 → 6 com índice. Sem índice, 12. | [Antes da mudança](https://github.com/franklinbaldo/ies/actions/runs/48480011489) · [Com a oferta da prévia](https://github.com/franklinbaldo/ies/actions/runs/48479690987) · [Bancada CLI](../../tests/aies_documento_criar_cli/alterar_descricao.rs) |
| Listar comentários de um documento, fazer a prévia e confirmar comentário | A lista inicial vazia faz 5 requisições com índice inicialmente vazio. | Sem índice, a prévia faz 5 e a confirmação, 7. Com índice, reusar a lista reduz a prévia e a confirmação de 3 + 5 para 2 + 4 sem unidade explícita, e de 4 + 6 para 2 + 4 com unidade explícita. A confirmação mantém um POST e um GET fresco. | 13 → 11 sem unidade explícita. 15 → 11 com unidade explícita. 17 com índice desligado. | [Referência sem unidade](https://github.com/franklinbaldo/ies/actions/runs/48498474499) · [Referência com unidade](https://github.com/franklinbaldo/ies/actions/runs/48514983952) · [CLI com reúso](https://github.com/franklinbaldo/ies/actions/runs/48515160799) · [Bancada CLI](../../tests/aies_comentarios_cli/documento_comentar_indexado.rs) |
| Ler o documento e preparar a edição da descrição | 2 para ler o conteúdo com a árvore guardada. Com `--com-propriedades`, 3. | A prévia passa de 3 para 1 GET ao reutilizar a oferta da árvore. Se a leitura incluiu propriedades, pode guardar a oferta após conferir o cadastro. A prévia sempre lê o formulário atual. | Sem propriedades, 5 → 3. Com propriedades, 6 → 4. | [Sem propriedades antes da mudança](https://github.com/franklinbaldo/ies/actions/runs/48482355371) · [Com propriedades antes da mudança](https://github.com/franklinbaldo/ies/actions/runs/48481556562) · [CLI A/B da oferta compartilhada](https://github.com/franklinbaldo/ies/actions/runs/48482304756) · [Bancada CLI](../../tests/aies_documento_criar_cli/alterar_descricao.rs) |
| Ler um documento e consultar as publicações dele | 5 requisições para ler o documento com índice inicialmente vazio e guardar a oferta da árvore. | A listagem seguinte usa 1 GET, antes eram 2 sem unidade explícita e 3 com `--unidade TESTE`. O formulário fresco confirma a identidade e o escopo. | 7 → 6 sem unidade explícita. 8 → 6 com unidade explícita. | [CLI antes](https://github.com/franklinbaldo/ies/actions/runs/48543776459) · [CLI depois](https://github.com/franklinbaldo/ies/actions/runs/48543696988) · [Replay UFRJ](../../src/documento_publicacoes/acervo.rs) |
| Diagnosticar a sessão e abrir o painel da unidade ativa | `status` local faz 0 requisições. `status --verificar-controle-web` faz 1 GET nos dois cenários. | O painel faz 2 GETs sem índice ou 1 ao reutilizar a oferta do Controle consultado pelo diagnóstico Web. | 3 → 2 | [Bancada CLI](../../tests/aies_comentarios_cli/unidade_painel.rs) |
| Renovar sessão na leitura do Controle | 1 GET detecta o vencimento | 5 pedidos do login e 1 GET para refazer a leitura | 7 | [Bancada de transporte](../../src/sessao_login/tests_relogin.rs#L189) |
| Reusar sessão renovada por outro processo | 1 GET detecta o vencimento | 1 GET com a sessão nova, sem novo login neste comando | 2 | [Bancada de transporte](../../src/sessao_login/tests_relogin.rs#L224) |
| Ler comentários do processo após relogin | 1 GET detecta o vencimento | 4 pedidos de login, incluindo o Controle. Releitura: 3 quando usa a oferta; 4 quando precisa de Controle fresco. | 8 com ou sem índice usando a oferta; 9 no fallback medido sem índice | [CLI](../../tests/aies_comentarios_cli/relogin.rs) · [Focal](https://github.com/franklinbaldo/ies/actions/runs/48505929070) |
| Abrir processo pelo NUP e depois listar comentários na mesma sessão | Abertura do processo: 3 GET, incluindo árvore fresca que publica a barra `Nos[i].acoes` | Com a oferta conferida do comentário no índice, a leitura faz 1 GET de lista; sem a oferta reabre árvore e faz 2 GET. Lista vazia acrescenta GET de cadastro em ambos. | Jornada 5→4 (vazia 6→5), abertura incluída; leitura isolada fria continua em 4 GET | [CLI A/B](https://github.com/franklinbaldo/ies/actions/runs/48540657589) · [Base árvore guardada](https://github.com/franklinbaldo/ies/actions/runs/48539148566) · [Auditoria original](https://github.com/franklinbaldo/ies/actions/runs/48543815152) |
| Listar um catálogo completo de tipos de processo e abrir a prévia de criação | 2 GETs | 3 → 2 ao reusar a oferta do catálogo | 5 → 4 | [Bancada CLI](../../tests/aies_processo_criar_cli/catalogo.rs) |
| Criar um processo e consultar sua árvore na mesma sessão e unidade | 7 requisições na confirmação, com índice inicialmente vazio | 1 GET ao reusar o link registrado na criação | 8 | [Bancada CLI](../../tests/aies_processo_criar_cli/jornada.rs) |
| Buscar pelo número exato, fazer a prévia e confirmar um comentário no mesmo documento | 3 requisições para buscar nos dois cenários | Sem índice, 6 na prévia e 8 na confirmação. Com índice inicialmente vazio, a prévia custa 4 ao reusar a oferta da busca, e a confirmação custa 5 ao reusar a árvore da prévia. A confirmação faz um POST e relê a lista depois da escrita. | 17 → 12 | [Bancada CLI anti-IES](../../tests/aies_comentarios_cli/documento_comentar_indexado.rs) · [Cassette de comentários da UFRJ](../../cassettes/ufrj/comentarios-ciclo-ufrj--6a443c99186b.md) |
| Ler comentários do processo e comentar o mesmo NUP | A leitura inicial faz 4 requisições com o índice inicialmente vazio. | Sem unidade explícita, reusar a lista reduz a prévia de 3 para 2 e a confirmação de 5 para 4. Com unidade explícita, reduz a prévia de 4 para 2 e a confirmação de 6 para 4. A confirmação mantém um POST e relê a lista. A lista vazia sem unidade explícita também foi conferida. | Sem unidade explícita, 7 → 6 na prévia e 9 → 8 na confirmação. Com unidade explícita, 8 → 6 na prévia e 10 → 8 na confirmação. Lista vazia na confirmação, 9. | [Bancada CLI](../../tests/aies_comentarios_cli/reuso_comentar.rs) · [A/B sem unidade](https://github.com/franklinbaldo/ies/actions/runs/48498489994) · [A/B com unidade](https://github.com/franklinbaldo/ies/actions/runs/48516602025) |
| Fazer a prévia e confirmar uma anotação de processo | 4 na prévia, com índice inicialmente vazio ou desligado | 6 → 5 na confirmação com trabalho guardado na prévia | 10 → 9 | [Bancada CLI](../../tests/aies_anotacao_cli/reuso_indexado.rs) |
| Consultar o ponto de controle do processo, fazer a prévia, confirmar uma alteração ou retirada e consultar de novo | A primeira consulta custa 4 requisições e guarda o link do gerenciador. | Com unidade explícita e sigla conferida, a prévia cai de 3 para 1, a confirmação de 5 para 3 e a consulta final de 3 para 1. A confirmação mantém um POST e relê o gerenciador. Sem unidade explícita, a prévia já havia caído de 2 para 1 e a confirmação de 4 para 3. | Com unidade explícita, 15 → 9. Sem unidade explícita, 11 → 9. | [CLI com reúso](https://github.com/franklinbaldo/ies/actions/runs/48511048346) · [Referência com unidade](https://github.com/franklinbaldo/ies/actions/runs/48511103017) · [Referência sem unidade](https://github.com/franklinbaldo/ies/actions/runs/48494855408) · [Bancada CLI](../../tests/aies_comentarios_cli/pontos_de_controle/alterar_apos_consulta.rs) |
| Excluir prazo após prévia | 4 GETs. | Sem índice, confirmação 10 nas duas versões. Com índice: 9→8 ao usar o menu capturado; lista, trabalho, árvore e formulário seguem frescos, com POST único. | Total: sem índice 14→14; com índice 13→12. | [Bancada A/B CLI](../../tests/aies_prazo_cli/reuso.rs) |
| Listar os acessos externos, fazer a prévia e confirmar a revogação de um acesso | 4 para listar nos dois cenários | Sem índice, 5 na prévia e 7 na confirmação. Com índice inicialmente vazio, 2 na prévia e 4 na confirmação ao reusar a oferta da lista. O POST é seguido pela releitura da lista. | 16 sem índice. Com índice ativo, 12 → 10. | [Bancada CLI](../../tests/aies_comentarios_cli/acessos_externos/cancelamento_arvore.rs) |
| Abrir o processo e incluí-lo em um grupo de acompanhamento ou retirá-lo | A abertura custa 4 requisições e pode guardar a oferta do gerenciador. | Com a oferta, a inclusão cai de 8 para 4 e a retirada de 7 para 3. Cada confirmação faz um POST e relê o cadastro. | Inclusão 12 → 8. Retirada 11 → 7. | [Inclusão](../../tests/aies_acompanhamento_cli/inclusao.rs) · [Retirada](../../tests/aies_acompanhamento_cli/confirmacao.rs) · [A/B CLI](https://github.com/franklinbaldo/ies/actions/runs/48487057340) |
| Fazer a prévia e confirmar ciência em um processo na mesma sessão e unidade | 4 requisições com índice desligado ou inicialmente vazio | Sem unidade explícita, 8 sem índice e 6 com o trabalho guardado pela prévia. Com unidade explícita, 11 → 8 sem índice e 7 → 6 com índice. A confirmação mantém um GET mutador e relê a árvore e a lista. | Unidade explícita: 15 → 12 sem índice e 11 → 10 com índice. Sem unidade explícita: 12 → 10 ao ligar o índice. | [CLI antes](https://github.com/franklinbaldo/ies/actions/runs/48532904635) · [CLI depois](https://github.com/franklinbaldo/ies/actions/runs/48532909471) · [Bancada CLI](../../tests/aies_documento_cli/testes_ciencia_processo/unidade.rs) |
| Listar `unidade recebidos` e atribuir o processo exibido na mesma sessão | 1 GET da lista, que oferece o link assinado e a associação NUP↔ID | Sem índice, a confirmação custa 6 (Controle, trabalho, árvore, formulário, POST e releitura). Com SQLite inicialmente vazio, custa 5 ao usar a oferta da linha; a releitura fresca da árvore é mantida | 7 → 6 no total, um POST e estado final conferido | [Bancada CLI anti-IES](../../tests/aies_atribuicao_cli/listagem_reuso.rs) · [Colheita do Controle](../../src/colheita_do_controle.rs) |
| Recebidos → prévia → excluir prazo | 1 GET em recebidos. | Base #1538: 4+10 sem índice, 4+9 com. Oferta: 4+10 e 3+8. Lista fresca; POST único. | Total: 15→14 base; 15→12 oferta. | [Focal](https://github.com/franklinbaldo/ies/actions/runs/48523024891) · [Teste](../../tests/aies_prazo_cli/recebidos_reuso.rs) |
| Fazer a prévia e confirmar a exclusão de um processo vazio | 3 GETs | 7 → 6 ao reusar o link de trabalho. A confirmação relê o Controle e pesquisa o NUP após a escrita | 10 → 9 | [Bancada CLI](../../tests/aies_processo_criar_cli/exclusao.rs) |
| Fazer a prévia e confirmar a desativação, reativação, alteração e exclusão do mesmo marcador | 2 GETs na primeira prévia | 29 → 22 ao reusar o catálogo, com um POST por confirmação e releitura fresca | 31 → 24 | [Bancada CLI](../../tests/aies_marcadores_cli/reuso_mutacoes_catalogo.rs) |
| Listar os acessos externos, liberar um acesso, revogar o mesmo acesso e listar de novo | 4 na listagem inicial nos dois cenários | Com índice inicialmente vazio: liberação 3 + 5, revogação 2 + 4 e listagem final 1, que reutiliza a lista já validada na mesma unidade. Sem índice: liberação 6 + 8, revogação 5 + 7 e listagem final 4. Cada confirmação faz um POST e relê a lista. | 34 sem índice. Com índice ativo, 27 → 25 ao reusar a lista final e 25 → 23 ao reusá-la na revogação e 23 → 19 na liberação. | [Bancada CLI](../../tests/aies_comentarios_cli/acessos_externos/liberacao_reuso.rs) |

Na jornada de busca por NUP seguida da abertura da árvore, a versão anterior
já guardava o formulário de pesquisa rápida. Com o índice ligado, a jornada
custava 6 requisições (3 na busca e 3 na abertura). Guardar o destino do
`302` reduz a abertura para 2 e a jornada para 5.
[Controle no código anterior](https://github.com/franklinbaldo/ies/actions/runs/48465693961)
· [Bancada com o reúso do 302](https://github.com/franklinbaldo/ies/actions/runs/48462274438)

Consulte as [jornadas de documentos](matriz-requisicoes-jornadas-documentos.md) para leitura, edição e publicação.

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
