# Matriz de requisições do IES

Use esta matriz para comparar o custo da mesma operação com a sessão
ativa, primeiro sem o link ou snapshot no índice e depois com ele
disponível. Conte cada tentativa HTTP ao SEI, inclusive redirecionamentos
e falhas. Separe login, prévia e confirmação quando os caminhos diferirem.

- Os totais correspondem ao cenário da linha. `A → B` compara o caminho
  sem reuso com o caminho que teve a informação necessária no índice.
- Nas bancadas de reúso, isole o índice por cenário. Para aquecê-lo,
  use uma leitura que colha a oferta e verifique a sequência HTTP. Aponte a
  SQLite para um subdiretório inicialmente ausente para o IES criá-lo com
  as permissões privadas.
- Treinamento, testes da CLI, replay e contrato são fontes distintas.
  Uma contagem do código precisa de ensaio antes de comprovar a economia.
- Nas fórmulas, [abertura](matriz-requisicoes-processos-documentos.md)
  é a navegação até a árvore do processo ou documento. Resolver um bloco
  pelo número requer uma leitura por lista tipada oferecida e o detalhe
  do bloco identificado. Some o Controle quando as três ofertas não
  estiverem confirmadas na mesma sessão e unidade. A inclusão de documentos consulta o Controle.
- `—` identifica referências sem comando equivalente, agregados e
  operações fora do tráfego SEI. Os comandos de repositório podem usar
  sua própria rede.
- Mantenha uma linha por operação do [índice de evidências](../../contracts/evidencias/README.md)
  e dos [contratos da CLI](../../contracts/cli/). Ao mudar a navegação,
  atualize o cenário, as duas contagens e a fonte. Preserve as
  verificações de unidade, identidade, formulário e efeito.

A matriz inclui as operações de [processo](matriz-requisicoes-processos-documentos.md),
[documento](matriz-requisicoes-documentos.md) e
[unidade](matriz-requisicoes-unidades.md). A tabela abaixo cobre as demais operações.

| Operação | Cenário | HTTP ao SEI | Fonte |
| --- | --- | --- | --- |
| `assunto.buscar` | Autocomplete independente | 3 → 2 | [PEN3](https://github.com/franklinbaldo/ies/pull/1254) |
| `base_conhecimento.buscar` | Pesquisa ou abertura de artigo, com ou sem a oferta do menu na mesma sessão e unidade | 3 → 2 na pesquisa; 4 → 3 ao abrir o artigo | [Bancada CLI](../../tests/aies_documento_cli/testes_base_conhecimento.rs) · [Código](../../src/base_conhecimento_cli.rs) |
| `bloco.alterar` | Adicionar unidade de destino, com autocomplete e oferta da lista na mesma sessão e unidade | 4 → 3 na prévia e 10 → 8 na confirmação, com releitura da lista, do cadastro e dos documentos depois do POST mutador | [Bancada CLI](../../tests/bloco_destino_https/executar_caso.rs) · [Releitura](../../src/bloco_cli/destinos/confirmacao.rs) |
| `bloco.anotar` | Anotação em bloco de assinatura, com oferta da lista na mesma sessão e unidade | 4 → 3 na prévia e 8 → 6 na confirmação com alteração e releitura | [Bancada CLI](../../tests/aies_bloco_cli/retirar.rs) |
| `bloco.concluir` | Bloco de assinatura com releitura padrão ou pelo filtro | 2 → 1 na prévia e 6 → 4 na confirmação com filtro, quando a lista está no índice da sessão e unidade. Sem filtro e sem índice, a confirmação faz 5 | [Bancada CLI](../../tests/aies_bloco_cli/cadeia/ciclo_reuso.rs) · [Releitura](../../src/bloco_cli/concluir/confirmacao.rs) |
| `bloco.criar` | Bloco de assinatura na prévia e confirmação | 3 → 2 na prévia e 6 → 4 na confirmação | [Teste de reúso](../../src/bloco_cli/tests_reuso.rs) · [Bancada](../../tests/aies_bloco_cli/fluxo.rs#L63) |
| `bloco.devolver` | Bloco recebido, com oferta da lista da mesma sessão e unidade | 2 → 1 na prévia e 7 → 5 na confirmação, com releitura depois do POST | [Bancada CLI](../../tests/aies_bloco_cli/devolver.rs) |
| `bloco.disponibilizar` | Bloco gerado com documentos e destinos | 5 na prévia; 10 na confirmação sem oferta escopada, 9 quando Controle e lista publicam escopo de sessão/unidade e a leitura após POST reutiliza a lista | [Código](../../src/bloco_cli/disponibilizar.rs#L112) · [Bancada escopada](../../tests/aies_bloco_cli/cadeia/disponibilizar_reuso.rs) |
| `bloco.excluir` | Bloco de assinatura vazio, com filtro na verificação | 3 na prévia e 7 na confirmação | [Código](../../src/bloco_cli/excluir.rs#L93) · [Releitura](../../src/bloco_cli/excluir.rs#L44) |
| `bloco.incluir` | Documento ausente em bloco de assinatura, ou processo ausente em bloco interno ou de reunião | Documento: abertura + 4 na prévia e + 8 na confirmação. Processo: resolução do bloco + abertura na prévia e mais 6 na confirmação. Com as três ofertas guardadas, a resolução passa de 5 para 4 GETs | [Reúso do catálogo](../../src/bloco_cli/tests_reuso.rs) · [Documento](../../src/bloco_incluir.rs#L219) · [Processo](../../src/bloco_incluir_cli.rs#L125) · [Confirmação](../../src/bloco_incluir/processo_sintetico.rs#L187) |
| `bloco.listar` | Primeira página ou página interna 2 | 2 → 1 GET na primeira página; 3 → 2 na página 2, incluindo 1 POST | [Teste de reuso](../../src/bloco_cli/tests_reuso.rs) · [Contrato](../../contracts/cli/bloco-listar.md) |
| `bloco.obter` | Número identificado em uma das listas oferecidas, detalhe publicado | 5 → 4 GETs com os três menus no índice; 3 GETs quando o Controle oferece um só tipo | [Teste de reuso](../../src/bloco_cli/tests_reuso.rs) · [Bancada](../../tests/aies_bloco_cli.rs) |
| `bloco.reabrir` | Bloco concluído visível na lista ou localizado pelo filtro | Com filtro, 3 → 2 na prévia e 6 → 4 na confirmação quando a lista está no índice da sessão e unidade. Sem filtro e sem índice, a prévia faz 2 e a confirmação faz 5 | [Bancada CLI](../../tests/aies_bloco_cli/cadeia/ciclo_reuso.rs) · [Código](../../src/bloco_cli/reabrir.rs) |
| `bloco.retirar` | Retirada de documento, com oferta da lista na mesma sessão e unidade | 3 → 2 na prévia e 7 → 5 na confirmação com releitura | [Bancada CLI](../../tests/aies_bloco_cli/retirar.rs) |
| `cadastro.listar` | Catálogo de tipos completo ou com filtro Todos | 2 → 1 com a oferta da mesma sessão e unidade. Se a página inicial for parcial, some 1 POST para o filtro | [Bancada CLI](../../tests/aies_processo_criar_cli/catalogo.rs) · [Replay de Goiás](../../src/processo_criar/catalogo/acervo.rs) |
| `contato.buscar` | Autocomplete independente | 3 → 2 pelo caminho compartilhado | [PEN3](../validacao-live/2026-12-09-pen3-reuso-contato.md) · [Código](../../src/catalogo_buscar_cli.rs) |
| `credenciais.cofre` | Salvar, consultar ou excluir no cofre | 0 | [Contrato](../../contracts/cli/credenciais.md) |
| `grupo_acompanhamento.alterar` | Renomear grupo | 4 → 2 na prévia e 7 → 4 na confirmação com catálogo indexado | [Bancada](../../tests/aies_acompanhamento_cli/reuso_grupos.rs) |
| `grupo_acompanhamento.criar` | Cadastrar grupo | 4 → 2 na prévia e 7 → 4 na confirmação com catálogo indexado | [Bancada](../../tests/aies_acompanhamento_cli/reuso_grupos.rs) |
| `grupo_acompanhamento.excluir` | Grupo sem vínculos | 3 → 1 na prévia e 6 → 3 na confirmação com catálogo indexado | [Bancada](../../tests/aies_acompanhamento_cli/reuso_grupos.rs) |
| `grupo_bloco.alterar` | Alteração de nome com releitura do catálogo; frio ou usando oferta publicada e validada da mesma sessão/unidade | 4 na prévia e 8 na confirmação a frio; 2/4 com a lista de grupos guardada. | [Bancada CLI](../../tests/aies_bloco_cli/grupo_criar.rs#L109) · [Reúso da lista](../../src/grupos_bloco_cli/reuso.rs) |
| `grupo_bloco.criar` | Catálogo de grupos com releitura após criar; frio ou usando oferta publicada e validada da mesma sessão/unidade | 4 na prévia e 8 na confirmação a frio; 2/4 com a lista de grupos guardada. | [Bancada CLI](../../tests/aies_bloco_cli/grupo_criar.rs#L67) · [Reúso quente](../../tests/aies_bloco_cli/grupo_criar.rs) |
| `grupo_bloco.excluir` | Exclusão por ID com releitura do catálogo; frio ou usando oferta publicada e validada da mesma sessão/unidade | 3 na prévia e 7 na confirmação a frio; 1/3 com a lista de grupos guardada. | [Bancada CLI](../../tests/aies_bloco_cli/grupo_criar.rs#L176) · [Reúso da lista](../../src/grupos_bloco_cli/reuso.rs) |
| `grupo_contato.alterar` | Troca de membro e descrição | 5 → 4 na prévia e 9 → 7 na confirmação | [Bancada](../../tests/aies_grupo_contato_cli/alteracao.rs) |
| `grupo_contato.criar` | Criação com resolução do membro e releitura por ID | 4 → 3 na prévia e 8 → 6 na confirmação | [Bancada](../../tests/aies_grupo_contato_cli/alteracao.rs) |
| `grupo_contato.excluir` | Prévia e confirmação do catálogo observado | 2 → 1 na prévia e 5 → 3 na confirmação | [Bancada](../../tests/aies_grupo_contato_cli/alteracao.rs) |
| `grupo_contato.obter` | Grupo publicado pelo nome | 3 → 2 GETs, 4 se o catálogo indexado for rejeitado | [Bancada](../../tests/aies_unidade_cli/grupos_contatos.rs) |
| `grupo_email.alterar` | Prévia e alteração com consulta do grupo relido | 3 → 2 na prévia e 6 → 5 na confirmação | [Bancada](../../tests/aies_grupo_email_criar_cli.rs#L121) |
| `grupo_email.criar` | Prévia e gravação com consulta do grupo relido | 3 → 2 na prévia e 6 → 5 na confirmação | [Bancada](../../tests/aies_grupo_email_criar_cli.rs#L108) |
| `grupo_email.excluir` | Prévia e exclusão com releitura da lista | 2 → 1 na prévia e 4 → 3 na confirmação | [Bancada](../../tests/aies_grupo_email_criar_cli.rs#L137) |
| `grupo_email.obter` | Catálogo e detalhe pelo ID, com oferta de lista guardada na sessão/unidade | 3 → 2 GETs; 4 se a lista guardada for desmentida e a releitura funcionar | [Bancada sintética](../../src/unidade_grupos_email/tests_lista.rs) · [Bancada CLI](../../tests/aies_grupo_email_criar_cli.rs#L132) |
| `grupo_envio.alterar` | Renomear sem adicionar membros, frio ou após aquecer o catálogo na mesma sessão/unidade | 3/7 frio; 2 GETs para aquecer, depois 2/5 com a prévia aprovada e releitura após POST | [Bancada CLI](../../tests/aies_grupo_envio_criar_cli/reuso.rs) · [Código](../../src/grupo_envio_cli/alterar.rs#L246) |
| `grupo_envio.criar` | Cadastro com 2 membros, caminho sem índice e sessão/unidade aquecidas pela oferta do catálogo; confirmação relida | Sem índice explícito: 5 na prévia. Com índice isolado: 2 GETs para aquecer, 4 na prévia e 7 na confirmação com POST único e releitura independente | [Bancada CLI](../../tests/aies_grupo_envio_criar_cli/reuso.rs) · [Código](../../src/grupo_envio_cli/criar.rs#L56) · [Consultas](../../src/grupo_envio_cli/criar/membros.rs#L81) |
| `grupo_envio.excluir` | Grupo na lista integral, frio ou após aquecer o catálogo na mesma sessão/unidade | 3/6 frio; 2 GETs para aquecer, depois 2/4 com a prévia aprovada e releitura após POST | [Bancada CLI](../../tests/aies_grupo_envio_criar_cli/reuso.rs) · [Código](../../src/grupo_envio_cli/excluir.rs#L160) |
| `grupo_envio.obter` | Grupo na página já exibida, com oferta da lista guardada | 3 → 2 GETs | [PEN3](https://github.com/franklinbaldo/ies/pull/1275) · [Bancada](../../tests/grupo_envio_paginacao_cli.rs#L280) |
| `indice.caminho` | Descoberta do caminho do banco | 0 | [Contrato](../../contracts/cli/indice-caminho.md) |
| `indice.consultar` | Referência do Todos | — | [Evidência](../../contracts/evidencias/indice-consultar.md) · sem comando equivalente |
| `indice.resumo` | Referência do Todos | — | [Evidência](../../contracts/evidencias/indice-resumo.md) · sem comando equivalente |
| `marcador.alterar` | Alteração com releitura do detalhe | 3 na prévia e 6 na confirmação | [Bancada](../../tests/aies_marcadores_cli/criacao_confirmada.rs#L371) |
| `marcador.aplicar` | Marcador ausente, sem `--unidade`, com árvore fria ou previamente indexada; catálogo da unidade conferido e confirmação relida | 5 → 4 na prévia; 10 → 8 na confirmação, com um POST e releitura independente; reusa a mesma resposta da lista para obter o destino do formulário | [Bancada CLI](../../tests/aies_marcadores_cli/reuso_aplicar.rs) · [Código](../../src/processo_marcar/catalogo.rs#L202) · [Leitor](../../src/processo_obter/marcadores.rs#L110) |
| `marcador.criar` | Prévia e confirmação reutilizam a oferta de `marcador_listar` da mesma sessão/unidade; após POST a releitura do catálogo é sempre fresca | 3 → 2 na prévia e 6 → 5 na confirmação; um POST em todos os casos confirmados | [Bancada A/B](../../tests/aies_marcadores_cli/reuso_criar.rs) · [Confirmação](../../tests/aies_marcadores_cli/criacao_confirmada.rs) |
| `marcador.desativar` | Prévia e desativação efetiva com releitura | 2 na prévia e 5 na confirmação | [Bancada](../../tests/aies_marcadores_cli/estado_confirmado.rs#L4) |
| `marcador.excluir` | Prévia e exclusão com releitura do catálogo | 3 na prévia e 5 na confirmação | [Bancada](../../tests/aies_marcadores_cli/excluir_confirmado.rs#L4) |
| `marcador.listar_processos` | Primeira página sem paginação explícita, ou página posterior com restauração | 5 → 2 quando o mesmo filtro já está ativo e comprovado na primeira página. Página posterior: 6 | [Bancada](../../tests/aies_marcadores_cli/caixa_reuso_filtro.rs) · [Contrato](../../contracts/cli/marcador-listar-processos.md) |
| `marcador.reativar` | Prévia e reativação efetiva com releitura | 2 na prévia e 5 na confirmação | [Bancada](../../tests/aies_marcadores_cli/estado_confirmado.rs#L4) |
| `marcador.remover` | Retirada de marcador presente sem `--unidade`, com índice frio ou árvore previamente indexada; confirmação relida | 4 → 3 na prévia e 9 → 7 na confirmação. Reusa a tela da lista para derivar o formulário; mantém POST único e releitura independente | [Bancada CLI](../../tests/aies_marcadores_cli/reuso_remocao.rs) · [Código](../../src/processo_marcar/escrita.rs#L212) |
| `perfil.criar` | Assistente de perfil local | 0 | [Contrato](../../contracts/cli/wizard.md) |
| `repo.clonar` | Operação de repositório | — | Fora do tráfego SEI |
| `repo.criar` | Operação de repositório | — | Fora do tráfego SEI |
| `repo.excluir` | Operação de repositório | — | Fora do tráfego SEI |
| `repo.listar` | Operação de repositório | — | Fora do tráfego SEI |
| `repo.publicar` | Operação de repositório | — | Fora do tráfego SEI |
| `repo.receber` | Operação de repositório | — | Fora do tráfego SEI |
| `repo.sincronizar` | Operação de repositório | — | Fora do tráfego SEI |
| `repo.ver` | Operação de repositório | — | Fora do tráfego SEI |
| `sessao.login` | Sessão gravada e válida | 1 | [Contrato](../../contracts/cli/sessao-login.md) |
| `texto_padrao.alterar` | Prévia e alteração com releitura | 3 → 2 na prévia e 6 → 5 na confirmação | [Bancada](../../tests/cli_unidade_textos_padrao/criacao.rs) |
| `texto_padrao.criar` | Prévia e criação com releitura | 3 → 2 na prévia e 6 → 5 na confirmação | [Bancada](../../tests/cli_unidade_textos_padrao/criacao.rs) |
| `texto_padrao.excluir` | Prévia e exclusão com releitura | 2 → 1 na prévia e 4 → 3 na confirmação | [Bancada](../../tests/cli_unidade_textos_padrao/criacao.rs) |
| `texto_padrao.obter` | Conteúdo do texto selecionado com o link do catálogo indexado | 3 → 2 GETs | [Bancada](../../tests/cli_unidade_textos_padrao.rs) |
| `usuario.listar_acessos` | Histórico com 10 acessos | 2 → 1 GET quando a oferta do Controle está guardada na mesma sessão/unidade; 3 se a oferta for desmentida e a releitura funcionar | [Replay frio/quente UnB e Goiás](../../src/usuario_acessos/acervo.rs#L24) |
| `usuario.listar_pesquisas_salvas` | Lista da conta, com sessão válida | 3 → 2 | [PEN3](https://github.com/franklinbaldo/ies/pull/1255) · [Bancada](../../tests/aies_unidade_cli/pesquisas_salvas.rs) |
| `usuario.listar_unidades` | Unidades oferecidas à conta | 2 → 1 GET; 3 se a oferta indexada for rejeitada | [Bancada](../../tests/aies_unidade_cli/unidades_permitidas.rs) |

## Reúso entre comandos

Conte as requisições de cada etapa na ordem em que a pessoa usa os comandos e some o total. A etapa anterior pode guardar uma oferta que a seguinte usa na mesma sessão e unidade. Se uma consulta extra servir apenas para aquecer o índice, inclua seu custo na jornada.

| Jornada | Primeira etapa | Etapa seguinte | Total | Fonte |
| --- | --- | --- | --- | --- |
| Listar um catálogo completo de tipos de processo e abrir a prévia de criação | 2 GETs | 3 → 2 ao reusar a oferta do catálogo | 5 → 4 | [Bancada CLI](../../tests/aies_processo_criar_cli/catalogo.rs) |
| Buscar processos na página 2 com autocomplete e abrir um resultado até a árvore | 5 requisições | 3 → 2 ao usar o link de trabalho publicado no resultado | 8 → 7 | [PEN3](../validacao-live/2026-12-09-pen3-busca-abrir-processo.md) |
| Listar blocos de assinatura e devolver um bloco recebido | 2 GETs | 7 → 5 ao usar a oferta da lista antes e depois do POST | 9 → 7 | [Bancada CLI](../../tests/aies_bloco_cli/devolver.rs) |
| Listar blocos, fazer prévia e confirmar a conclusão, depois fazer prévia e confirmar a reabertura | 2 GETs | 17 → 11 ao reusar a oferta da lista, com filtro nas etapas que consultam o bloco concluído | 19 → 13 | [Bancada CLI](../../tests/aies_bloco_cli/cadeia/ciclo_reuso.rs) |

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

## Outros comandos

| Comando | Cenário | HTTP ao SEI | Fonte |
| --- | --- | --- | --- |
| `ies esquema` | Saída dos comandos locais | 0 | [Código](../../src/esquema_cli.rs) |
| `ies setup` | Configuração de arquivos de acesso | 0 | [Código](../../src/configuracao.rs) |
| `ies status` | Diagnóstico local ou verificação explícita do Controle | 0 ou 1 | [Matriz de capacidades](../matriz-derivacao-cli.md) |
| `ies unidade recebidos` e `gerados` | Visão e página já abertas | 1 | [Contrato](../../contracts/cli/unidade-recebidos-gerados.md) |
