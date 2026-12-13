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
[documento](matriz-requisicoes-documentos.md),
[criação e edição de documentos](matriz-requisicoes-documentos-edicao.md),
[bloco](matriz-requisicoes-blocos.md) e
[unidade](matriz-requisicoes-unidades.md), além das operações de
[sessão, índice e repositório](matriz-requisicoes-sessao.md).

| Operação | Cenário | HTTP ao SEI | Fonte |
| --- | --- | --- | --- |
| `assunto.buscar` | Autocomplete independente | 3 sem índice, 2 com link e 1 com autocomplete da sessão/unidade. [Relogin](matriz-requisicoes-jornadas-busca.md) | [PEN3](https://github.com/franklinbaldo/ies/pull/1254) · [Bancada CLI](https://github.com/franklinbaldo/ies/actions/runs/48558990434) |
| `base_conhecimento.buscar` | Pesquisa ou abertura de artigo, inclusive após outro comando já ler o Controle na mesma sessão e unidade | 3 → 2 na pesquisa; 4 → 3 na jornada Controle + pesquisa; 4 → 3 ao abrir o artigo | [Bancada CLI](../../tests/aies_documento_cli/testes_base_conhecimento.rs) · [Código](../../src/base_conhecimento_cli.rs) |
| `cadastro.listar` | Catálogo de tipos completo ou com filtro Todos | 2 → 1 com a oferta da mesma sessão e unidade. Se a página inicial for parcial, some 1 POST para o filtro | [Bancada CLI](../../tests/aies_processo_criar_cli/catalogo.rs) · [Replay de Goiás](../../src/processo_criar/catalogo/acervo.rs) |
| `cli.esquema` | Lista os comandos de primeiro nível | 0 | [Contrato](../../contracts/cli/esquema.md) · [Bancada CLI](../../tests/cli_contract.rs) |
| `contato.buscar` | Autocomplete independente | 3 sem índice, 2 com link e 1 com autocomplete da sessão/unidade. [Relogin](matriz-requisicoes-jornadas-busca.md) | [PEN3](../validacao-live/2026-12-09-pen3-reuso-contato.md) · [Código](../../src/catalogo_buscar_cli.rs) · [Replay de reúso PEN3](https://github.com/franklinbaldo/ies/actions/runs/48558358889) |
| `credenciais.cofre` | Salvar, consultar ou excluir no cofre | 0 | [Contrato](../../contracts/cli/credenciais.md) |
| `grupo_acompanhamento.alterar` | Renomear grupo | 4 → 2 na prévia e 6 → 4 na confirmação com catálogo indexado. HTTP 503 após o POST a frio: 6 | [Reúso](../../tests/aies_acompanhamento_cli/reuso_grupos.rs) · [Falha](../../tests/aies_acompanhamento_cli/alterar_grupo.rs) |
| `grupo_acompanhamento.criar` | A prévia aquece o catálogo para confirmar | Prévia 4 → 2; confirmação 6 → 4. Jornada prévia + confirmação: 10 sem índice e 8 com índice vazio. POST sem aceite a frio: 6 | [Reúso](../../tests/aies_acompanhamento_cli/reuso_grupos.rs) · [Falha](../../tests/aies_acompanhamento_cli/criar_grupo.rs) |
| `grupo_acompanhamento.excluir` | Grupo sem vínculos | Prévia 3 → 1; confirmação 5 → 3; falha do POST a frio: 5 | [Bancada](../../tests/aies_acompanhamento_cli/reuso_grupos.rs) |
| `grupo_bloco.alterar` | Renomear com releitura após o POST. A confirmação usa a lista inicial se o formulário comprovar a unidade. | Prévia 4 e confirmação 8 → 6 sem índice. Com a lista guardada na mesma sessão e unidade, 2 na prévia e 4 na confirmação. | [Bancada CLI](../../tests/aies_bloco_cli/grupo_criar.rs) |
| `grupo_bloco.criar` | Criar com releitura após o POST, inclusive em lista vazia. A confirmação usa a lista inicial se o formulário comprovar a unidade. | Prévia 4 e confirmação 8 → 6 sem índice. Com a lista guardada na mesma sessão e unidade, 2 na prévia e 4 na confirmação. | [Bancada CLI](../../tests/aies_bloco_cli/grupo_criar.rs) |
| `grupo_bloco.excluir` | Excluir por ID com releitura após o POST. A confirmação usa a lista inicial se o formulário comprovar a unidade. | Prévia 3 e confirmação 7 → 5 sem índice. Com a lista guardada na mesma sessão e unidade, 1 na prévia e 3 na confirmação. | [Bancada CLI](../../tests/aies_bloco_cli/grupo_criar.rs) |
| `grupo_contato.alterar` | Edição de nome, descrição e/ou membros (com `--adicionar`, `--remover` ou `--contato` repetível), sem exigir autocomplete quando não inclui contatos novos. A confirmação no anti-IES relê a lista e o detalhe fresco e guarda o link de consulta da linha verificada. Se faltar aceite, o erro conserva a causa e o resultado da releitura | Com 1 contato resolvido: prévia 5 → 4 e confirmação fria 9 → 8 (7 com catálogo indexado); sem consultas AJAX (`--nome`, `--descricao`, `--remover`): prévia 4 → 3 e confirmação 7 → 6. Com a mesma oferta do catálogo, recusa ou HTTP 503 após o POST somam 8 requisições, incluindo as duas releituras | [Bancada](../../tests/aies_grupo_contato_cli/alteracao.rs) · [Replay original](../../src/unidade_grupos_contatos/alteracao/acervo.rs) |
| `grupo_contato.criar` | Resolve um ou mais membros (`--contato` repetível) e relê a lista e o detalhe por ID. A confirmação guarda o link de consulta | Com 1 contato: prévia 4 → 3; confirmação fria 8 → 7 e 6 com índice (cada contato adicional soma 1 consulta AJAX). POST sem aceite com candidato a frio: 7 | [Bancada](../../tests/aies_grupo_contato_cli/alteracao.rs) · [Falha](../../tests/aies_grupo_contato_cli/criacao_incerta.rs) · [Replay](../../src/unidade_grupos_contatos/criacao/acervo.rs) |
| `grupo_contato.excluir` | Releitura pela oferta do catálogo original | Prévia 2 → 1; confirmação fria 5 → 4 e 3 com índice; falha do POST a frio: 4 | [Bancada](../../tests/aies_grupo_contato_excluir_cli.rs) · [Replay original](../../src/unidade_grupos_contatos/acervo.rs) |
| `grupo_contato.obter` | A consulta por nome abre o catálogo. A consulta por ID pode usar o link guardado pela listagem ou pela confirmação de cadastro ou alteração, na mesma sessão e unidade | 3 GETs sem índice, 2 com a oferta do catálogo e 1 com a oferta do detalhe. A consulta confere o ID no detalhe fresco. Um link de detalhe recusado usa 3 GETs se a oferta do catálogo continuar válida. | [Bancada CLI](../../tests/aies_unidade_cli/grupos_contatos.rs) · [Jornadas após a confirmação](matriz-requisicoes-jornadas-unidades.md) · [Replay original](../../src/unidade_grupos_contatos/acervo.rs) |
| `grupo_email.alterar` | Prévia e alteração com consulta do grupo relido; após confirmar, guarda só o link do item validado | 3 → 2 na prévia e 6 → 5 na confirmação. HTTP 403 após o POST a frio: 6 | [Reúso](../../tests/aies_grupo_email_criar_cli.rs#L121) · [Falha](../../tests/aies_grupo_email_criar_cli/confirmar_obter.rs) |
| `grupo_email.criar` | Relê o grupo novo e guarda o link após confirmar | Prévia 3 → 2; confirmação 6 → 5; POST sem aceite com candidato a frio: 6 | [Reúso](../../tests/aies_grupo_email_criar_cli.rs#L108) · [Falha](../../tests/aies_grupo_email_criar_cli/confirmar_obter.rs) |
| `grupo_email.excluir` | Releitura da lista | Prévia 2 → 1; confirmação 4 → 3; falha do POST a frio: 4 | [Bancada](../../tests/aies_grupo_email_criar_cli.rs#L137) |
| `grupo_email.obter` | Consulta por nome ou ID. Oferta de detalhe pode vir do catálogo ou da confirmação bem-sucedida de criar/alterar na mesma sessão/unidade. | 3 GETs a frio, 2 com oferta do catálogo e 1 com oferta de detalhe. Formulário fresco confirma ID, sigla, sistema e unidade numérica. Se o detalhe negar escopo e catálogo seguir válido, são 3 GETs; se catálogo for desmentido, Controle, catálogo e detalhe custam 4. | [Bancada de transporte](../../src/unidade_grupos_email/tests_lista.rs) · [Bancada CLI](../../tests/aies_grupo_email_criar_cli.rs) · [Jornada após gravação](../../tests/aies_grupo_email_criar_cli/confirmar_obter.rs) · [Replay PEN1 e UFRJ](../../src/unidade_grupos_email/consulta_acervo.rs) |
| `grupo_envio.alterar` | Renomear sem adicionar membros, frio ou após aquecer o catálogo na mesma sessão/unidade | Sem índice: 3 na prévia e 7 → 6 na confirmação. Com índice, 2 para aquecer, 2 na prévia e 5 na confirmação. A confirmação relê catálogo e cadastro; a lista fresca pós-POST publica a oferta de detalhe para `grupo_envio.obter` seguinte. Ao renomear e adicionar o mesmo membro duas vezes, a prévia cai de 5 para 4 e a confirmação de 7 para 6, com um único POST de alteração. | [Bancada CLI](../../tests/aies_grupo_envio_criar_cli/reuso.rs) · [Código](../../src/grupo_envio_cli/alterar.rs#L246) · [Sem índice](../../tests/aies_grupo_envio_criar_cli.rs) · [CLI com membro repetido](https://github.com/franklinbaldo/ies/actions/runs/48593624595) |
| `grupo_envio.criar` | Cadastro com 2 membros, caminho sem índice e sessão/unidade aquecidas pela oferta do catálogo; confirmação relida | Sem índice: 5 na prévia e 9 → 8 na confirmação. Com índice isolado: 2 para aquecer, 4 na prévia e 7 na confirmação. A confirmação mantém POST único e releitura de catálogo e cadastro. Com duas siglas distintas e uma delas informada duas vezes, a confirmação sem índice faz 8 requisições, antes fazia 9. | [A/B com membro repetido](https://github.com/franklinbaldo/ies/actions/runs/48589878769) · [Referência com membro repetido](https://github.com/franklinbaldo/ies/actions/runs/48589879689) · [Bancada CLI](../../tests/aies_grupo_envio_criar_cli/reuso.rs) · [Código](../../src/grupo_envio_cli/criar.rs#L56) · [Consultas](../../src/grupo_envio_cli/criar/membros.rs#L81) · [Sem índice](../../tests/aies_grupo_envio_criar_cli.rs) |
| `grupo_envio.excluir` | Grupo na lista integral, frio ou após aquecer o catálogo na mesma sessão/unidade | Sem índice: 3 na prévia e 6 → 5 na confirmação. Com índice, 2 para aquecer, 2 na prévia e 4 na confirmação. A releitura confere o catálogo após o POST | [Bancada CLI](../../tests/aies_grupo_envio_criar_cli/reuso.rs) · [Código](../../src/grupo_envio_cli/excluir.rs#L160) · [Sem índice](../../tests/aies_grupo_envio_criar_cli.rs) |
| `grupo_envio.obter` | Consulta por ID publicado na lista da mesma sessão/unidade; o detalhe fresco confirma ID, action escopada e sigla exata. Sem sigla ou com divergência, usa o catálogo | 3 → 2 GETs no caminho com catálogo guardado; quando a lista de grupos ou a releitura de criação ou alteração guarda a oferta do detalhe, a consulta cai de 2 para 1 GET. Sem índice, Controle, catálogo e detalhe continuam em 3 GETs. Se o link direto responde 404 e o catálogo guardado continua válido, são 3 GETs para tentar o detalhe, ler o catálogo e consultar o detalhe pelo link renovado. A consulta seguinte usa 1 GET. Em caso de HTTP 403, a CLI encerra após 1 GET. | [PEN3](https://github.com/franklinbaldo/ies/pull/1275) · [CLI A/B](../../tests/aies_grupo_envio_criar_cli/obter.rs) · [Paginação](../../tests/grupo_envio_paginacao_cli.rs#L280) · [Replay PEN1](../../src/grupo_envio_cli/tests.rs) · [CLI com link vencido e recusa](https://github.com/franklinbaldo/ies/actions/runs/48593087291) |
| `marcador.alterar` | Relê catálogo e detalhe | Prévia 3 → 2; confirmação 6 → 5 com oferta guardada; recusa a frio: 6 | [Reúso](../../tests/aies_marcadores_cli/reuso_mutacoes_catalogo.rs) · [Recusa](../../tests/aies_marcadores_cli/alterar_confirmado.rs) |
| `marcador.aplicar` | Aplicação de marcador ausente, com catálogo da unidade conferido. A confirmação relê a lista assinada da árvore. | Sem unidade explícita, 5 → 4 na prévia, 10 → 7 na confirmação fria e 8 → 6 com árvore indexada. Com unidade explícita e sigla conferida, 10 → 7 na confirmação fria. Mantém um POST e releitura da lista completa. No replay, 7 de 8 releituras preservam a URL. No PEN2, a URL muda e a tela oferecida omite a tabela, então o IES reabre o processo para reler a lista. | [Bancada CLI](../../tests/aies_marcadores_cli/reuso_aplicar.rs) · [Referência com unidade](https://github.com/franklinbaldo/ies/actions/runs/48512036944) · [CLI com reúso](https://github.com/franklinbaldo/ies/actions/runs/48512458459) · [Replay](../../src/processo_marcar/acervo.rs) |
| `marcador.criar` | Prévia e confirmação reutilizam a oferta de `marcador_listar` da mesma sessão/unidade; após POST a releitura do catálogo é sempre fresca | 3 → 2 na prévia e 6 → 5 na confirmação; um POST em todos os casos confirmados | [Bancada A/B](../../tests/aies_marcadores_cli/reuso_criar.rs) · [Confirmação](../../tests/aies_marcadores_cli/criacao_confirmada.rs) |
| `marcador.desativar` | Relê o catálogo | Prévia 2 → 1; confirmação 5 → 4 com oferta guardada; recusa a frio: 5 | [Reúso](../../tests/aies_marcadores_cli/reuso_mutacoes_catalogo.rs) · [Recusa](../../tests/aies_marcadores_cli/estado_confirmado.rs) |
| `marcador.excluir` | Relê o catálogo | Prévia 3 → 2; confirmação 5 → 4 com oferta guardada; recusa a frio: 5 | [Reúso](../../tests/aies_marcadores_cli/reuso_mutacoes_catalogo.rs) · [Recusa](../../tests/aies_marcadores_cli/excluir_confirmado.rs) |
| `marcador.listar_processos` | Primeira página sem paginação explícita, ou página posterior com restauração | 0 com a trava ocupada. Filtro já ativo na primeira página: 5 → 2. Página posterior: 6 | [Bancada](../../tests/aies_marcadores_cli/caixa_reuso_filtro.rs) · [Contrato](../../contracts/cli/marcador-listar-processos.md) |
| `marcador.reativar` | Prévia e reativação efetiva com releitura | 2 → 1 na prévia e 5 → 4 na confirmação com oferta do catálogo guardada | [Bancada CLI](../../tests/aies_marcadores_cli/reuso_mutacoes_catalogo.rs) |
| `marcador.remover` | Retirada de marcador presente. A confirmação relê a lista assinada e confere a ausência do marcador retirado. | Sem unidade explícita, 4 → 3 na prévia, 9 → 6 na confirmação fria e 7 → 5 com árvore indexada. Com unidade explícita e sigla conferida, 9 → 6 na confirmação fria. Mantém um POST e releitura da lista completa. No replay, 7 de 8 releituras preservam a URL. No PEN2, a URL muda e a tela oferecida omite a tabela, então o IES reabre o processo para reler a lista. | [Bancada CLI](../../tests/aies_marcadores_cli/reuso_remocao.rs) · [Referência com unidade](https://github.com/franklinbaldo/ies/actions/runs/48512036944) · [CLI com reúso](https://github.com/franklinbaldo/ies/actions/runs/48512458459) · [Replay](../../src/processo_marcar/acervo.rs) |
| `texto_padrao.alterar` | Prévia e alteração com releitura | 3 → 2 na prévia e 6 → 5 na confirmação. POST sem aceite a frio: 6 | [Bancada](../../tests/cli_unidade_textos_padrao/criacao.rs) |
| `texto_padrao.criar` | Relê o catálogo e o detalhe | Prévia 3 → 2; confirmação 6 → 5; POST sem aceite com candidato a frio: 6 | [Bancada](../../tests/cli_unidade_textos_padrao/criacao.rs) |
| `texto_padrao.excluir` | Releitura da lista | Prévia 2 → 1; confirmação 4 → 3; POST sem aceite a frio: 4 | [Bancada](../../tests/cli_unidade_textos_padrao/criacao.rs) |
| `texto_padrao.obter` | Conteúdo por ID; detalhe fresco confirma ação, sistema, unidade numérica e visível, e ID. Nome, descrição e conteúdo vêm do formulário fresco | 3 GETs sem oferta; 2 com catálogo indexado; 1 com detalhe oferecido pela lista na mesma sessão/unidade | [Bancada CLI](../../tests/cli_unidade_textos_padrao.rs) · [Replay de sete instalações](../../src/unidade_textos_padrao/detalhe/acervo.rs) |
| `usuario.listar_acessos` | Histórico com 10 acessos | 2 → 1 GET após outro comando ler o Controle na mesma sessão/unidade com SQLite inicialmente vazio; jornada Controle→lista: 3 → 2 GETs. Se a oferta for desmentida e a releitura funcionar, 3 GETs | [Replay A/B UnB e Goiás](../../src/usuario_acessos/acervo.rs#L24) · [Colheita do Controle](../../src/colheita_do_controle/menus.rs) |
| `usuario.listar_pesquisas_salvas` | Lista fresca prova ação, sistema, unidade, formulário e contagem | 3→2 após Controle aquecido. Duas chamadas: SQLite inicialmente vazio 3+2; com a oferta guardada, 3+1 (5→4; sem índice 3+3). Após busca de processo/documento, cada busca faz GET Controle + GET formulário + POST (3); a lista cai de 2 GETs para 1, mantendo o recibo (5→4). Após `assunto buscar TERMO`, com a mesma sessão/unidade e SQLite inexistente no início, a CLI faz GET Controle + GET `frmPesquisaProtocolo` + POST Ajax (3); a lista cai de 2 GETs para 1, recibos iguais, total 5→4. Este braço começa frio e exige abrir formulário; não representa autocomplete atendido diretamente pelo índice já aquecido. | [PEN3](https://github.com/franklinbaldo/ies/pull/1255) · [A/B base processo/documento](https://github.com/franklinbaldo/ies/actions/runs/48602227068) · [A/B seletor colhido](https://github.com/franklinbaldo/ies/actions/runs/48602238946) · [Assunto baseline 5 GETs](https://github.com/franklinbaldo/ies/actions/runs/48606427466) · [Assunto com oferta 4 GETs](https://github.com/franklinbaldo/ies/actions/runs/48607039564) · [Focal CLI e fallback](https://github.com/franklinbaldo/ies/actions/runs/48587013732) · [Replay original](https://github.com/franklinbaldo/ies/actions/runs/48587024221) · [Formulários originais](https://github.com/franklinbaldo/ies/actions/runs/48593172858) · [Bancada](../../tests/aies_unidade_cli/pesquisa_salva_apos_busca.rs) |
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
