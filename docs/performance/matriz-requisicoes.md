# Matriz de requisições do IES

Use esta matriz para comparar o tráfego HTTP da mesma operação com a
sessão ativa. Conte cada tentativa ao SEI, inclusive redirecionamentos e
falhas. Separe login, prévia e confirmação quando os caminhos diferirem.
A página reconhecida de bloqueio de segurança encerra a leitura da árvore
ou da tela de trabalho. Conte a tentativa que recebeu o bloqueio, sem
somar um segundo caminho de descoberta.

- Cada linha informa as condições de `A → B`. A comparação pode medir
  o reúso entre comandos com o índice aquecido ou uma alteração de código
  que economiza requisições dentro do próprio comando. Por exemplo, a
  confirmação de envio com a origem mantida aberta passou de 11 para 8
  com o índice desligado ao reaproveitar o link da árvore da abertura.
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
- `—` identifica referências sem comando equivalente, referências a um
  comando já medido, agregados e operações fora do tráfego SEI.
  Os comandos de repositório podem usar sua própria rede.
- Mantenha uma linha por operação do [índice de evidências](../../contracts/evidencias/README.md)
  e dos [contratos da CLI](../../contracts/cli/). Ao mudar a navegação,
  atualize o cenário, as duas contagens e a fonte. Preserve as
  verificações de unidade, identidade, formulário e efeito.

O [levantamento de ofertas no acervo](ofertas-de-leitura-no-acervo.md) mostra quais URLs assinadas se repetem nas gravações e se houve leitura da árvore entre os acessos.

A matriz inclui as operações de [processo](matriz-requisicoes-processos-documentos.md),
[documento](matriz-requisicoes-documentos.md) e
[unidade](matriz-requisicoes-unidades.md), além das operações de
[sessão, índice e repositório](matriz-requisicoes-sessao.md).

| Operação | Cenário | HTTP ao SEI | Fonte |
| --- | --- | --- | --- |
| `assunto.buscar` | Autocomplete independente | 3 → 2 | [PEN3](https://github.com/franklinbaldo/ies/pull/1254) |
| `base_conhecimento.buscar` | Pesquisa ou abertura de artigo, com ou sem a oferta do menu na mesma sessão e unidade | 3 → 2 na pesquisa; 4 → 3 ao abrir o artigo | [Bancada CLI](../../tests/aies_documento_cli/testes_base_conhecimento.rs) · [Código](../../src/base_conhecimento_cli.rs) |
| `bloco.alterar` | Adicionar unidade de destino, com autocomplete e oferta da lista na mesma sessão e unidade | 4 → 3 na prévia e 10 → 8 na confirmação, com releitura da lista, do cadastro e dos documentos depois do POST mutador | [Bancada CLI](../../tests/bloco_destino_https/executar_caso.rs) · [Releitura](../../src/bloco_cli/destinos/confirmacao.rs) |
| `bloco.anotar` | Anotação em bloco de assinatura com releitura da lista e do detalhe | Sem índice, 4 na prévia e 8 → 7 na confirmação quando a primeira lista comprova o escopo. Com a oferta já no índice, 3 na prévia e 6 na confirmação. | [Bancada CLI](../../tests/aies_bloco_cli/retirar.rs) |
| `bloco.cancelar_disponibilizacao` | Cancelamento na geradora, com oferta da lista na mesma sessão e unidade | 4 → 3 na prévia e 9 → 7 na confirmação, com um POST mutador e releitura da lista, cadastro e documentos | [Bancada CLI](../../tests/aies_bloco_cli/cancelar_disponibilizacao_cadeia.rs) · [Contrato](../../contracts/cli/bloco-cancelar-disponibilizacao.md) |
| `bloco.concluir` | Bloco de assinatura com releitura padrão ou pelo filtro | 2 → 1 na prévia e 6 → 4 na confirmação com filtro, quando a lista está no índice da sessão e unidade. Sem filtro e sem índice, a confirmação faz 5 | [Bancada CLI](../../tests/aies_bloco_cli/cadeia/ciclo_reuso.rs) · [Releitura](../../src/bloco_cli/concluir/confirmacao.rs) |
| `bloco.criar` | Bloco de assinatura na prévia e confirmação | 3 → 2 na prévia; confirmação fria 6 → 5 quando lista inicial e releitura fresca validam o mesmo escopo; 4 com índice aquecido. Sem oferta escopada, mantém navegação de fallback (6). | [Teste de reúso](../../src/bloco_cli/tests_reuso.rs) · [Bancada CLI](../../tests/aies_bloco_cli/criar.rs) |
| `bloco.devolver` | Bloco recebido, com oferta da lista da mesma sessão e unidade | 2 → 1 na prévia e 7 → 5 na confirmação, com releitura depois do POST | [Bancada CLI](../../tests/aies_bloco_cli/devolver.rs) |
| `bloco.disponibilizar` | Bloco gerado com documentos e destinos | 5 na prévia e 10 na confirmação a frio; 9 na execução isolada quando a própria confirmação publica oferta escopada; 4 na prévia e 8 na confirmação com a lista previamente indexada na mesma sessão/unidade | [Código](../../src/bloco_cli/disponibilizar.rs#L112) · [Bancada CLI](../../tests/aies_bloco_cli/cadeia/disponibilizar_reuso.rs) |
| `bloco.excluir` | Bloco de assinatura vazio, com oferta da lista na mesma sessão e unidade | 3 → 2 na prévia e 7 → 5 na confirmação. Mantém o filtro de todos os estados na releitura | [Bancada CLI](../../tests/aies_bloco_cli/excluir_cadeia.rs) · [Releitura](../../src/bloco_cli/excluir.rs) |
| `bloco.incluir` | Documento ausente em bloco de assinatura ou processo ausente em bloco interno ou de reunião | Documento: 8 na prévia; confirmação sem índice 12→11 quando a lista inicial valida o contexto para reúso intra-comando, mantendo GETs frescos da lista e do detalhe; confirmação indexada: 7. Se a oferta ou o escopo não for válido, volta à descoberta via Controle. Processo: resolução do bloco + abertura na prévia, mais 6 na confirmação sem índice e mais 5 quando a releitura usa a lista. Com as três ofertas guardadas, a resolução do bloco passa de 5 para 4 GETs | [Documento](../../tests/aies_documento_cli/testes_bloco_incluir_reuso.rs) · [Processo](../../tests/aies_documento_cli/testes_bloco_incluir_processo/ausente.rs) · [Resolução](../../src/bloco_cli/tests_reuso.rs) |
| `bloco.listar` | Primeira página ou página interna 2 | 2 → 1 GET na primeira página; 3 → 2 na página 2, incluindo 1 POST | [Teste de reuso](../../src/bloco_cli/tests_reuso.rs) · [Contrato](../../contracts/cli/bloco-listar.md) |
| `bloco.obter` | Número identificado em uma das listas oferecidas, detalhe publicado | 5 → 4 GETs com os três menus no índice; 3 GETs quando o Controle oferece um só tipo (cenário sintético). Auditoria focal de 131 respostas de Controle reconhecidas em 60 cassettes de blocos encontrou 3 menus válidos em todas; nenhum caso com 0–2, ausência explícita ou recusa por forma/escopo. Por instalação: UnB 76, UFRJ 10, GO 13, PEN1 10, PEN2 8, PEN3 8, PEN4 6. | [Teste de reuso](../../src/bloco_cli/tests_reuso.rs) · [Bancada](../../tests/aies_bloco_cli.rs) · [Auditoria focal do acervo](https://github.com/franklinbaldo/ies/actions/runs/48466553404) |
| `bloco.reabrir` | Bloco concluído visível na lista ou localizado pelo filtro | Com filtro, 3 → 2 na prévia e 6 → 4 na confirmação quando a lista está no índice da sessão e unidade. Sem filtro e sem índice, a prévia faz 2 e a confirmação faz 5 | [Bancada CLI](../../tests/aies_bloco_cli/cadeia/ciclo_reuso.rs) · [Código](../../src/bloco_cli/reabrir.rs) |
| `bloco.retirar` | Retirada de documento, com releitura da lista e do detalhe | Sem índice, 3 na prévia e 7 → 6 na confirmação quando a primeira lista comprova o escopo. Com a oferta já no índice, 2 na prévia e 5 na confirmação. | [Bancada CLI](../../tests/aies_bloco_cli/retirar.rs) |
| `cadastro.listar` | Catálogo de tipos completo ou com filtro Todos | 2 → 1 com a oferta da mesma sessão e unidade. Se a página inicial for parcial, some 1 POST para o filtro | [Bancada CLI](../../tests/aies_processo_criar_cli/catalogo.rs) · [Replay de Goiás](../../src/processo_criar/catalogo/acervo.rs) |
| `cli.esquema` | Lista os comandos de primeiro nível | 0 | [Contrato](../../contracts/cli/esquema.md) · [Bancada CLI](../../tests/cli_contract.rs) |
| `contato.buscar` | Autocomplete independente | 3 → 2 pelo caminho compartilhado | [PEN3](../validacao-live/2026-12-09-pen3-reuso-contato.md) · [Código](../../src/catalogo_buscar_cli.rs) |
| `credenciais.cofre` | Salvar, consultar ou excluir no cofre | 0 | [Contrato](../../contracts/cli/credenciais.md) |
| `grupo_acompanhamento.alterar` | Renomear grupo | 4 → 2 na prévia e 6 → 4 na confirmação com catálogo indexado | [Bancada](../../tests/aies_acompanhamento_cli/reuso_grupos.rs) |
| `grupo_acompanhamento.criar` | Cadastrar grupo; a prévia obrigatória pode aquecer o catálogo para a confirmação seguinte | 4 → 2 na prévia e 6 → 4 na confirmação com catálogo indexado. Jornada prévia + confirmação: 10 sem índice e 8 com índice inicialmente vazio; o custo da prévia (4) está incluído nos dois totais | [Bancada A/B da jornada](../../tests/aies_acompanhamento_cli/reuso_grupos.rs) · [Bancada de reuso](../../tests/aies_acompanhamento_cli/reuso_grupos.rs) |
| `grupo_acompanhamento.excluir` | Grupo sem vínculos | 3 → 1 na prévia e 5 → 3 na confirmação com catálogo indexado | [Bancada](../../tests/aies_acompanhamento_cli/reuso_grupos.rs) |
| `grupo_bloco.alterar` | Renomear com releitura após o POST. A confirmação usa a lista inicial se o formulário comprovar a unidade. | Prévia 4 e confirmação 8 → 6 sem índice. Com a lista guardada na mesma sessão e unidade, 2 na prévia e 4 na confirmação. | [Bancada CLI](../../tests/aies_bloco_cli/grupo_criar.rs) |
| `grupo_bloco.criar` | Criar com releitura após o POST, inclusive em lista vazia. A confirmação usa a lista inicial se o formulário comprovar a unidade. | Prévia 4 e confirmação 8 → 6 sem índice. Com a lista guardada na mesma sessão e unidade, 2 na prévia e 4 na confirmação. | [Bancada CLI](../../tests/aies_bloco_cli/grupo_criar.rs) |
| `grupo_bloco.excluir` | Excluir por ID com releitura após o POST. A confirmação usa a lista inicial se o formulário comprovar a unidade. | Prévia 3 e confirmação 7 → 5 sem índice. Com a lista guardada na mesma sessão e unidade, 1 na prévia e 3 na confirmação. | [Bancada CLI](../../tests/aies_bloco_cli/grupo_criar.rs) |
| `grupo_contato.alterar` | Troca de membro e descrição; após o POST, relê a lista na URL assinada inicial e consulta o detalhe fresco | Prévia 5 → 4; confirmação fria 9 → 8 e 7 com catálogo indexado | [Bancada](../../tests/aies_grupo_contato_cli/alteracao.rs) · [Replay original](../../src/unidade_grupos_contatos/alteracao/acervo.rs) |
| `grupo_contato.criar` | Criação com resolução do membro e releitura fresca da lista e do detalhe por ID | Prévia 4 → 3; confirmação fria 8 → 7 e 6 com catálogo indexado | [Bancada](../../tests/aies_grupo_contato_cli/alteracao.rs) · [Replay original](../../src/unidade_grupos_contatos/criacao/acervo.rs) |
| `grupo_contato.excluir` | Prévia e confirmação do catálogo observado; após o POST, relê a lista na URL assinada inicial | Prévia 2 → 1; confirmação fria 5 → 4 e 3 com catálogo indexado | [Bancada](../../tests/aies_grupo_contato_excluir_cli.rs) · [Replay original](../../src/unidade_grupos_contatos/acervo.rs) |
| `grupo_contato.obter` | Grupo publicado pelo nome | 3 → 2 GETs, 4 se o catálogo indexado for rejeitado | [Bancada](../../tests/aies_unidade_cli/grupos_contatos.rs) |
| `grupo_email.alterar` | Prévia e alteração com consulta do grupo relido | 3 → 2 na prévia e 6 → 5 na confirmação | [Bancada](../../tests/aies_grupo_email_criar_cli.rs#L121) |
| `grupo_email.criar` | Prévia e gravação com consulta do grupo relido | 3 → 2 na prévia e 6 → 5 na confirmação | [Bancada](../../tests/aies_grupo_email_criar_cli.rs#L108) |
| `grupo_email.excluir` | Prévia e exclusão com releitura da lista | 2 → 1 na prévia e 4 → 3 na confirmação | [Bancada](../../tests/aies_grupo_email_criar_cli.rs#L137) |
| `grupo_email.obter` | Catálogo e detalhe pelo ID, com oferta de lista guardada na sessão/unidade | 3 → 2 GETs; 4 se a lista guardada for desmentida e a releitura funcionar | [Bancada sintética](../../src/unidade_grupos_email/tests_lista.rs) · [Bancada CLI](../../tests/aies_grupo_email_criar_cli.rs#L132) |
| `grupo_envio.alterar` | Renomear sem adicionar membros, frio ou após aquecer o catálogo na mesma sessão/unidade | Sem índice: 3 na prévia e 7 → 6 na confirmação. Com índice, 2 para aquecer, 2 na prévia e 5 na confirmação. A confirmação relê catálogo e cadastro | [Bancada CLI](../../tests/aies_grupo_envio_criar_cli/reuso.rs) · [Código](../../src/grupo_envio_cli/alterar.rs#L246) · [Sem índice](../../tests/aies_grupo_envio_criar_cli.rs) |
| `grupo_envio.criar` | Cadastro com 2 membros, caminho sem índice e sessão/unidade aquecidas pela oferta do catálogo; confirmação relida | Sem índice: 5 na prévia e 9 → 8 na confirmação. Com índice isolado: 2 para aquecer, 4 na prévia e 7 na confirmação. A confirmação mantém POST único e releitura de catálogo e cadastro | [Bancada CLI](../../tests/aies_grupo_envio_criar_cli/reuso.rs) · [Código](../../src/grupo_envio_cli/criar.rs#L56) · [Consultas](../../src/grupo_envio_cli/criar/membros.rs#L81) · [Sem índice](../../tests/aies_grupo_envio_criar_cli.rs) |
| `grupo_envio.excluir` | Grupo na lista integral, frio ou após aquecer o catálogo na mesma sessão/unidade | Sem índice: 3 na prévia e 6 → 5 na confirmação. Com índice, 2 para aquecer, 2 na prévia e 4 na confirmação. A releitura confere o catálogo após o POST | [Bancada CLI](../../tests/aies_grupo_envio_criar_cli/reuso.rs) · [Código](../../src/grupo_envio_cli/excluir.rs#L160) · [Sem índice](../../tests/aies_grupo_envio_criar_cli.rs) |
| `grupo_envio.obter` | Grupo na página já exibida, com oferta da lista guardada | 3 → 2 GETs | [PEN3](https://github.com/franklinbaldo/ies/pull/1275) · [Bancada](../../tests/grupo_envio_paginacao_cli.rs#L280) |
| `marcador.alterar` | Alteração com releitura do catálogo e detalhe | 3 → 2 na prévia e 6 → 5 na confirmação com oferta do catálogo guardada na sessão e unidade | [Bancada CLI](../../tests/aies_marcadores_cli/reuso_mutacoes_catalogo.rs) |
| `marcador.aplicar` | Marcador ausente, sem `--unidade`, com árvore fria ou previamente indexada; catálogo da unidade conferido e confirmação relida pela lista assinada da árvore | 5 → 4 na prévia; 10 → 7 na confirmação fria e 8 → 6 com árvore indexada; com unidade explícita, mantém reabertura para reconferir unidade. POST único e lista completa após escrita. No replay, URL igual em 7/8 releituras; PEN2 muda a URL e não publica a tabela, então o atalho falha fechado e preserva a releitura independente | [Bancada CLI](../../tests/aies_marcadores_cli/reuso_aplicar.rs) · [Replay](../../src/processo_marcar/acervo.rs) |
| `marcador.criar` | Prévia e confirmação reutilizam a oferta de `marcador_listar` da mesma sessão/unidade; após POST a releitura do catálogo é sempre fresca | 3 → 2 na prévia e 6 → 5 na confirmação; um POST em todos os casos confirmados | [Bancada A/B](../../tests/aies_marcadores_cli/reuso_criar.rs) · [Confirmação](../../tests/aies_marcadores_cli/criacao_confirmada.rs) |
| `marcador.desativar` | Prévia e desativação efetiva com releitura | 2 → 1 na prévia e 5 → 4 na confirmação com oferta do catálogo guardada | [Bancada CLI](../../tests/aies_marcadores_cli/reuso_mutacoes_catalogo.rs) |
| `marcador.excluir` | Prévia e exclusão com releitura do catálogo | 3 → 2 na prévia e 5 → 4 na confirmação com oferta do catálogo guardada | [Bancada CLI](../../tests/aies_marcadores_cli/reuso_mutacoes_catalogo.rs) |
| `marcador.listar_processos` | Primeira página sem paginação explícita, ou página posterior com restauração | 5 → 2 quando o mesmo filtro já está ativo e comprovado na primeira página. Página posterior: 6 | [Bancada](../../tests/aies_marcadores_cli/caixa_reuso_filtro.rs) · [Contrato](../../contracts/cli/marcador-listar-processos.md) |
| `marcador.reativar` | Prévia e reativação efetiva com releitura | 2 → 1 na prévia e 5 → 4 na confirmação com oferta do catálogo guardada | [Bancada CLI](../../tests/aies_marcadores_cli/reuso_mutacoes_catalogo.rs) |
| `marcador.remover` | Retirada de marcador presente sem `--unidade`, com índice frio ou árvore previamente indexada; A/B de confirmação deixa outro marcador na lista e relê pela oferta assinada | 4 → 3 na prévia; 9 → 6 na confirmação fria e 7 → 5 com árvore indexada. Com unidade explícita, mantém reabertura para reconferir unidade. POST único e releitura completa. No replay, 7/8 URLs são iguais; quando PEN2 muda a URL e não publica tabela, o atalho falha fechado e mantém a releitura independente | [Bancada CLI](../../tests/aies_marcadores_cli/reuso_remocao.rs) · [Replay](../../src/processo_marcar/acervo.rs) |
| `texto_padrao.alterar` | Prévia e alteração com releitura | 3 → 2 na prévia e 6 → 5 na confirmação | [Bancada](../../tests/cli_unidade_textos_padrao/criacao.rs) |
| `texto_padrao.criar` | Prévia e criação com releitura | 3 → 2 na prévia e 6 → 5 na confirmação | [Bancada](../../tests/cli_unidade_textos_padrao/criacao.rs) |
| `texto_padrao.excluir` | Prévia e exclusão com releitura | 2 → 1 na prévia e 4 → 3 na confirmação | [Bancada](../../tests/cli_unidade_textos_padrao/criacao.rs) |
| `texto_padrao.obter` | Conteúdo do texto selecionado com o link do catálogo indexado | 3 → 2 GETs | [Bancada](../../tests/cli_unidade_textos_padrao.rs) |
| `usuario.listar_acessos` | Histórico com 10 acessos | 2 → 1 GET quando a oferta do Controle está guardada na mesma sessão/unidade; 3 se a oferta for desmentida e a releitura funcionar | [Replay frio/quente UnB e Goiás](../../src/usuario_acessos/acervo.rs#L24) |
| `usuario.listar_pesquisas_salvas` | Lista da conta, com sessão válida | 3 → 2 | [PEN3](https://github.com/franklinbaldo/ies/pull/1255) · [Bancada](../../tests/aies_unidade_cli/pesquisas_salvas.rs) |
| `usuario.listar_unidades` | Unidades oferecidas à conta | 2 → 1 GET; 3 se a oferta indexada for rejeitada | [Bancada](../../tests/aies_unidade_cli/unidades_permitidas.rs) |

## Reúso entre comandos

Compare os totais em [jornadas com reúso](matriz-requisicoes-jornadas.md#reúso-entre-comandos).

## Entradas por ID sem `infra_hash`

Consulte as [entradas por ID e seus totais](matriz-requisicoes-jornadas.md#entradas-por-id-sem-infra_hash).

## Outros comandos

| Comando | Cenário | HTTP ao SEI | Fonte |
| --- | --- | --- | --- |
| `ies esquema` | Saída dos comandos locais | 0 | [Código](../../src/esquema_cli.rs) |
| `ies setup` | Configuração de arquivos de acesso | 0 | [Código](../../src/configuracao.rs) |
| `ies status` | Diagnóstico local ou verificação explícita do Controle | 0 ou 1 | [Matriz de capacidades](../matriz-derivacao-cli.md) |
