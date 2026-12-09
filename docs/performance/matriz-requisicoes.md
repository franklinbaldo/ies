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
  estiverem confirmadas na mesma sessão e unidade. A inclusão em bloco
  sempre consulta o Controle.
- `—` identifica referências sem comando equivalente, agregados e
  operações fora do tráfego SEI. Os comandos de repositório podem usar
  sua própria rede.
- Mantenha uma linha por operação do [índice de evidências](../../contracts/evidencias/README.md)
  e dos [contratos da CLI](../../contracts/cli/). Ao mudar a navegação,
  atualize o cenário, as duas contagens e a fonte. Preserve as
  verificações de unidade, identidade, formulário e efeito.

As operações de [processo e documento](matriz-requisicoes-processos-documentos.md)
fazem parte da matriz. A tabela abaixo cobre as demais operações.

| Operação | Cenário | HTTP ao SEI | Fonte |
| --- | --- | --- | --- |
| `assunto.buscar` | Autocomplete independente | 3 → 2 | [PEN3](https://github.com/franklinbaldo/ies/pull/1254) |
| `base_conhecimento.buscar` | Pesquisa ou pesquisa com artigo | 3 ou 4 | [Código](../../src/base_conhecimento_cli.rs) |
| `bloco.alterar` | Adicionar unidade de destino, com autocomplete e releitura | 4 na prévia e 10 na confirmação | [Código](../../src/bloco_cli/destinos.rs#L126) · [Releitura](../../src/bloco_cli/destinos/confirmacao.rs#L72) |
| `bloco.anotar` | Anotação de documento em bloco, prévia e confirmação | 4 na prévia e 8 na confirmação | [Bancada](../../tests/aies_bloco_cli/retirar.rs#L138) |
| `bloco.concluir` | Bloco de assinatura com releitura padrão ou pelo filtro | 2 na prévia e 5 ou 6 na confirmação | [Código](../../src/bloco_cli/concluir.rs#L103) · [Releitura](../../src/bloco_cli/concluir/confirmacao.rs#L50) |
| `bloco.criar` | Bloco de assinatura na prévia e confirmação | 3 na prévia e 6 na confirmação | [Bancada](../../tests/aies_bloco_cli/fluxo.rs#L63) |
| `bloco.devolver` | Bloco recebido, com devolução verificada | 2 na prévia e 7 na confirmação | [Bancada](../../tests/aies_bloco_cli/fluxo.rs#L63) |
| `bloco.disponibilizar` | Bloco gerado com documentos e destinos | 5 na prévia e 10 na confirmação | [Código](../../src/bloco_cli/disponibilizar.rs#L112) |
| `bloco.excluir` | Bloco de assinatura vazio, com filtro na verificação | 3 na prévia e 7 na confirmação | [Código](../../src/bloco_cli/excluir.rs#L93) · [Releitura](../../src/bloco_cli/excluir.rs#L44) |
| `bloco.incluir` | Documento ausente em bloco de assinatura, ou processo ausente em bloco interno ou de reunião | Documento: abertura + 4 na prévia e + 8 na confirmação. Processo: resolução do bloco + abertura na prévia e mais 6 na confirmação | [Documento](../../src/bloco_incluir.rs#L219) · [Processo](../../src/bloco_incluir_cli.rs#L125) · [Confirmação](../../src/bloco_incluir/processo_sintetico.rs#L187) |
| `bloco.listar` | Primeira página ou página interna 2 | 2 → 1 GET na primeira página; 3 → 2 na página 2, incluindo 1 POST | [Teste de reuso](../../src/bloco_cli/tests_reuso.rs) · [Contrato](../../contracts/cli/bloco-listar.md) |
| `bloco.obter` | Número identificado em uma das listas oferecidas, detalhe publicado | 5 → 4 GETs com os três menus no índice; 3 GETs quando o Controle oferece um só tipo | [Teste de reuso](../../src/bloco_cli/tests_reuso.rs) · [Bancada](../../tests/aies_bloco_cli.rs) |
| `bloco.reabrir` | Bloco concluído visível na lista ou localizado pelo filtro | 2 ou 3 na prévia e 5 ou 6 na confirmação | [Código](../../src/bloco_cli/reabrir.rs#L135) |
| `bloco.retirar` | Retirada de documento, prévia e confirmação | 3 na prévia e 7 na confirmação | [Bancada](../../tests/aies_bloco_cli/retirar.rs#L167) |
| `cadastro.listar` | Tipos de processo, sem abrir cadastro | 2 | [Bancada](../../tests/aies_processo_criar_cli/catalogo.rs#L4) |
| `contato.buscar` | Autocomplete independente | 3 → 2 pelo caminho compartilhado | [PEN3](../validacao-live/2026-12-09-pen3-reuso-contato.md) · [Código](../../src/catalogo_buscar_cli.rs) |
| `credenciais.cofre` | Salvar, consultar ou excluir no cofre | 0 | [Contrato](../../contracts/cli/credenciais.md) |
| `grupo_acompanhamento.alterar` | Renomear grupo | 4 na prévia e 7 na confirmação | [Bancada](../../tests/aies_acompanhamento_cli/alterar_grupo.rs#L42) |
| `grupo_acompanhamento.criar` | Cadastrar grupo | 4 na prévia e 7 na confirmação | [Bancada](../../tests/aies_acompanhamento_cli/criar_grupo.rs#L40) |
| `grupo_acompanhamento.excluir` | Grupo sem vínculos | 3 na prévia e 6 na confirmação | [Bancada](../../tests/aies_acompanhamento_cli/excluir_grupo.rs#L39) |
| `grupo_bloco.alterar` | Alteração de nome com releitura do catálogo | 4 na prévia e 8 na confirmação | [Bancada](../../tests/aies_bloco_cli/grupo_criar.rs#L109) |
| `grupo_bloco.criar` | Catálogo de grupos com releitura após criar | 4 na prévia e 8 na confirmação | [Bancada](../../tests/aies_bloco_cli/grupo_criar.rs#L67) |
| `grupo_bloco.excluir` | Exclusão por ID com releitura do catálogo | 3 na prévia e 7 na confirmação | [Bancada](../../tests/aies_bloco_cli/grupo_criar.rs#L176) |
| `grupo_contato.alterar` | Troca de membro e descrição | 5 na prévia e 9 na confirmação | [Bancada](../../tests/aies_grupo_contato_cli/alteracao.rs#L7) |
| `grupo_contato.criar` | Criação com resolução do membro e releitura por ID | 4 na prévia e 8 na confirmação | [Bancada](../../tests/aies_grupo_contato_excluir_cli.rs#L203) |
| `grupo_contato.excluir` | Prévia e confirmação do catálogo observado | 2 na prévia e 5 na confirmação | [Bancada](../../tests/aies_grupo_contato_excluir_cli.rs) |
| `grupo_contato.obter` | Grupo publicado pelo nome | 3 | [Bancada](../../tests/aies_unidade_cli/grupos_contatos.rs#L4) |
| `grupo_email.alterar` | Prévia e alteração com consulta do grupo relido | 3 na prévia e 6 na confirmação | [Bancada](../../tests/aies_grupo_email_criar_cli.rs#L121) |
| `grupo_email.criar` | Prévia e gravação com consulta do grupo relido | 3 na prévia e 6 na confirmação | [Bancada](../../tests/aies_grupo_email_criar_cli.rs#L108) |
| `grupo_email.excluir` | Prévia e exclusão com releitura da lista | 2 na prévia e 4 na confirmação | [Bancada](../../tests/aies_grupo_email_criar_cli.rs#L137) |
| `grupo_email.obter` | Catálogo e detalhe pelo ID | 3 | [Bancada](../../tests/aies_grupo_email_criar_cli.rs#L132) |
| `grupo_envio.alterar` | Renomear sem adicionar membros | 3 na prévia e 7 na confirmação | [Código](../../src/grupo_envio_cli/alterar.rs#L243) · [Bancada](../../tests/aies_grupo_envio_criar_cli.rs#L382) |
| `grupo_envio.criar` | Cadastro com resolução de membros e releitura | 3 na prévia e 7 na confirmação, mais as consultas de membros | [Código](../../src/grupo_envio_cli/criar.rs#L56) · [Consultas](../../src/grupo_envio_cli/criar/membros.rs#L81) |
| `grupo_envio.excluir` | Grupo na lista integral | 3 na prévia e 6 na confirmação | [Código](../../src/grupo_envio_cli/excluir.rs#L158) |
| `grupo_envio.obter` | Grupo na página já exibida, com oferta da lista guardada | 3 → 2 GETs | [PEN3](https://github.com/franklinbaldo/ies/pull/1275) · [Bancada](../../tests/grupo_envio_paginacao_cli.rs#L280) |
| `indice.caminho` | Descoberta do caminho do banco | 0 | [Contrato](../../contracts/cli/indice-caminho.md) |
| `indice.consultar` | Referência do Todos | — | [Evidência](../../contracts/evidencias/indice-consultar.md) · sem comando equivalente |
| `indice.resumo` | Referência do Todos | — | [Evidência](../../contracts/evidencias/indice-resumo.md) · sem comando equivalente |
| `marcador.alterar` | Alteração com releitura do detalhe | 3 na prévia e 6 na confirmação | [Bancada](../../tests/aies_marcadores_cli/criacao_confirmada.rs#L371) |
| `marcador.aplicar` | Aplicação de marcador ausente após consultar a lista e o cadastro | Abertura + 3 na prévia, abertura + 5 + nova abertura na confirmação | [Código](../../src/processo_marcar/catalogo.rs#L202) · [Leitor](../../src/processo_obter/marcadores.rs#L110) |
| `marcador.criar` | Prévia do cadastro e criação com releitura | 3 na prévia e 6 na confirmação | [Bancada](../../tests/aies_marcadores_cli/catalogo_unidade.rs#L233) · [Bancada](../../tests/aies_marcadores_cli/criacao_confirmada.rs#L327) |
| `marcador.desativar` | Prévia e desativação efetiva com releitura | 2 na prévia e 5 na confirmação | [Bancada](../../tests/aies_marcadores_cli/estado_confirmado.rs#L4) |
| `marcador.excluir` | Prévia e exclusão com releitura do catálogo | 3 na prévia e 5 na confirmação | [Bancada](../../tests/aies_marcadores_cli/excluir_confirmado.rs#L4) |
| `marcador.listar_processos` | Primeira página, ou página posterior com restauração | 5 ou 6 | [Contrato](../../contracts/cli/marcador-listar-processos.md) · fato derivado do fluxo |
| `marcador.reativar` | Prévia e reativação efetiva com releitura | 2 na prévia e 5 na confirmação | [Bancada](../../tests/aies_marcadores_cli/estado_confirmado.rs#L4) |
| `marcador.remover` | Retirada de marcador presente | Abertura + 1 na prévia, abertura + 4 + nova abertura na confirmação | [Contrato](../../contracts/cli/processo-marcar.md) · [Código](../../src/processo_marcar/escrita.rs#L212) |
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
| `texto_padrao.alterar` | Prévia e alteração com releitura | 3 na prévia e 6 na confirmação | [Bancada](../../tests/cli_unidade_textos_padrao/criacao.rs#L87) |
| `texto_padrao.criar` | Prévia e criação com releitura | 3 na prévia e 6 na confirmação | [Bancada](../../tests/cli_unidade_textos_padrao/criacao.rs#L87) |
| `texto_padrao.excluir` | Prévia e exclusão com releitura | 2 na prévia e 4 na confirmação | [Bancada](../../tests/cli_unidade_textos_padrao/criacao.rs#L87) |
| `texto_padrao.obter` | Conteúdo do texto selecionado com o link do catálogo indexado | 3 → 2 GETs | [Bancada](../../tests/cli_unidade_textos_padrao.rs) |
| `unidade.acervo` | Quadro vazio ou quadro com duas páginas, sem e com o menu da consulta indexado | 3 → 2 se vazio, 5 → 4 com duas páginas | [Bancada](../../tests/unidade_acervo_https.rs#L278) |
| `unidade.atual` | Unidade exibida no Controle | 1 | [Contrato](../../contracts/cli/unidade-atual.md) |
| `unidade.definir_colunas` | Sessão em visão detalhada (D) ou resumida (R) | 2 em D ou 3 em R na prévia, 4 em D ou 5 em R na confirmação | [Contrato](../../contracts/cli/unidade-definir-colunas.md#sequência-e-orçamento) |
| `unidade.desempenho` | Período informado, relatório sem detalhamento | 3 | [Bancada](../../tests/unidade_desempenho_https.rs#L177) |
| `unidade.estatisticas` | Totais do período sem detalhamento, sem e com o menu da consulta indexado | 3 → 2 (GET do formulário e POST da consulta no caminho indexado) | [Bancada](../../tests/unidade_acervo_https/estatisticas.rs#L52) |
| `unidade.listar` | Coleta completa de Goiás com 274 páginas, ou leitura local do mesmo snapshot | 278 → 0 | [Treinamento](../validacao-live/2026-11-05-unidades-falhas-contadas.md) |
| `unidade.listar_acompanhamentos` | Lista vazia ou duas páginas com retorno à primeira | 2 ou 4 | [Bancada](../../tests/aies_acompanhamento_cli/listagem.rs) |
| `unidade.listar_blocos` | Primeira página tipada ou página interna 2 | 2 → 1 ou 3 → 2, como em `bloco.listar` | [Contrato](../../contracts/cli/bloco-listar.md) |
| `unidade.listar_destinos` | Página filtrada na lupa de envio | 5 | [Contrato](../../contracts/cli/unidade-listar-destinos.md) |
| `unidade.listar_grupos_acompanhamento` | Lista de grupos da unidade | 3 | [Bancada](../../tests/aies_acompanhamento_cli.rs#L440) |
| `unidade.listar_grupos_bloco` | Lista de grupos com oferta guardada na mesma sessão e unidade | 3 sem ofertas no índice, 2 com o menu de blocos de assinatura, 1 com o link dos grupos | [Replay de Goiás](../../src/grupos_bloco_cli/acervo.rs) · [PEN3](https://github.com/franklinbaldo/ies/pull/1271) · [Contrato](../../contracts/cli/unidade-listar-grupos-bloco.md) |
| `unidade.listar_grupos_contatos` | Lista da unidade com oferta guardada pelo Controle | 2 → 1; 3 se a oferta for desmentida e a releitura encontrar a lista | [Teste da listagem](../../src/unidade_grupos_contatos/tests.rs) · [Contrato](../../contracts/cli/unidade-listar-grupos-contatos.md) |
| `unidade.listar_grupos_email` | Catálogo, inclusive vazio explícito | 2 | [Bancada](../../tests/aies_grupo_email_criar_cli.rs#L108) |
| `unidade.listar_grupos_envio` | Página exibida ou mudança de página oferecida, com menu da lista guardado | 2 → 1 GET; 3 → 2 com um POST de página | [PEN3](https://github.com/franklinbaldo/ies/pull/1275) · [Bancada](../../tests/grupo_envio_paginacao_cli.rs#L280) |
| `unidade.listar_lixeira` | Lista da unidade, com link guardado pelo Controle | 2 → 1 | [PEN3](../validacao-live/2026-12-09-pen3-reuso-listas-unidade.md) · [Contrato](../../contracts/cli/unidade-listar-lixeira.md) |
| `unidade.listar_marcadores` | Frio, oferta quente validada, fallback após oferta desmentida; troca e restauração | 2/6 → 1/5; fallback 3/7 | [PEN3 + anti-IES](../validacao-live/2026-12-09-pen3-reuso-marcadores.md) · [Contrato](../../contracts/cli/marcador-listar.md) |
| `unidade.listar_prazos` | Primeira lista da unidade com link guardado pelo Controle | 2 → 1 GET; 3 se a oferta expirar e o Controle publicar o link novamente | [PEN3](../validacao-live/2026-12-09-pen3-lista-prazos-vazia.md#medição-pela-cli) · [Replay de Goiás e UnB](../../src/unidade_prazos_cli/acervo.rs) · [Contrato](../../contracts/cli/unidade-listar-prazos.md) |
| `unidade.listar_processos` | Visão e página atuais, com POST se precisar navegar | 1 ou 2 | [Contrato](../../contracts/cli/unidade-listar-processos-paginas.md) |
| `unidade.listar_retornos` | Mesmo mês, sem e com o link do calendário no índice | 3 → 2 GETs em vista diária; 2 → 1 quando o calendário já exibe a lista do mês inteiro; 1 GET por mês vizinho | [Replay](../../src/unidade_retornos/acervo.rs) · [PEN3 com calendário indexado](https://github.com/franklinbaldo/ies/pull/1279) · [PEN3 com mês inteiro](https://github.com/franklinbaldo/ies/pull/1283) · [Bancada](../../tests/aies_retornos_cli.rs) · [Contrato](../../contracts/cli/unidade-listar-retornos.md) |
| `unidade.listar_sobrestados` | Lista da unidade, com link guardado pelo Controle | 2 → 1 | [PEN3](../validacao-live/2026-12-09-pen3-reuso-listas-unidade.md) · [Contrato](../../contracts/cli/unidade-sobrestados.md) |
| `unidade.listar_textos_padrao` | Lista da unidade com o link do catálogo indexado | 2 → 1 GET; 3 se o escopo divergir e o Controle oferecer o catálogo | [Bancada](../../tests/cli_unidade_textos_padrao.rs) |
| `unidade.painel` | Quadros da unidade ativa, com link guardado pelo Controle | 2 → 1 | [PEN3](../../contracts/cli/unidade-painel.md#teste-no-pen3) · [Bancada](../../tests/aies_comentarios_cli/unidade_painel.rs) |
| `unidade.pesquisar` | Consulta local após snapshot integral | 0 | [Treinamento](../validacao-live/2026-11-05-unidades-falhas-contadas.md) |
| `unidade.trocar` | Prévia e troca na UFRJ | 2 na prévia e 5 na confirmação | [Treinamento](../validacao-live/2026-11-05-unidade-trocar.md) |
| `usuario.listar_acessos` | Histórico com 10 acessos | 2 | [Replay UnB e Goiás](../../src/usuario_acessos/acervo.rs#L24) |
| `usuario.listar_pesquisas_salvas` | Lista da conta, com sessão válida | 3 → 2 | [PEN3](https://github.com/franklinbaldo/ies/pull/1255) · [Bancada](../../tests/aies_unidade_cli/pesquisas_salvas.rs) |
| `usuario.listar_unidades` | Unidades oferecidas à conta | 2 | [Bancada](../../tests/aies_unidade_cli/unidades_permitidas.rs) |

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

## Reduções a verificar

As metas abaixo pressupõem a mesma conta e unidade. Só registre a
economia na matriz quando o teste contar as requisições e confirmar
o mesmo resultado.

| Fluxo | Meta | Método |
| --- | --- | --- |
| Continuar uma pesquisa na mesma sessão | De 3 requisições para 1 POST em uma continuação com formulário ainda válido, sem autocomplete | Conferir se o formulário publicado na página anterior pode ser reaproveitado depois de outros comandos, preservando critérios, faixa e unidade. |

## Outros comandos

| Comando | Cenário | HTTP ao SEI | Fonte |
| --- | --- | --- | --- |
| `ies esquema` | Saída dos comandos locais | 0 | [Código](../../src/esquema_cli.rs) |
| `ies setup` | Configuração de arquivos de acesso | 0 | [Código](../../src/configuracao.rs) |
| `ies status` | Diagnóstico local ou verificação explícita do Controle | 0 ou 1 | [Matriz de capacidades](../matriz-derivacao-cli.md) |
| `ies unidade recebidos` e `gerados` | Visão e página já abertas | 1 | [Contrato](../../contracts/cli/unidade-recebidos-gerados.md) |
