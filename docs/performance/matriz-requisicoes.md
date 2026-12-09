# Matriz de requisições do IES

Use esta matriz para comparar o custo da mesma operação com a sessão
ativa, primeiro sem o link ou snapshot no índice e depois com ele
disponível. Conte cada tentativa HTTP ao SEI, inclusive redirecionamentos
e falhas. Separe login, prévia e confirmação quando os caminhos diferirem.

- Os totais correspondem ao cenário da linha. `A → B` compara o caminho
  sem reuso com o caminho que teve a informação necessária no índice.
- Treinamento, testes da CLI, replay e contrato são fontes distintas.
  Uma contagem do código precisa de ensaio antes de comprovar a economia.
- `—` indica contagem ainda pendente para o cenário ou fora do escopo
  do tráfego SEI. Os comandos de repositório podem usar sua própria rede.
- Mantenha uma linha por operação do [índice de evidências](../../contracts/evidencias/README.md)
  e dos [contratos da CLI](../../contracts/cli/). Ao mudar a navegação,
  atualize o cenário, as duas contagens e a fonte. Preserve as
  verificações de unidade, identidade, formulário e efeito.

| Operação | Cenário | HTTP ao SEI | Fonte |
| --- | --- | --- | --- |
| `assunto.buscar` | Autocomplete independente | 3 → 2 | [PEN3](https://github.com/franklinbaldo/ies/pull/1254) |
| `base_conhecimento.buscar` | Pesquisa ou pesquisa com artigo | 3 ou 4 | [Código](../../src/base_conhecimento_cli.rs) |
| `bloco.alterar` | — | — | Pendente |
| `bloco.anotar` | Anotação de documento em bloco, prévia e confirmação | 4 na prévia e 8 na confirmação | [Bancada](../../tests/aies_bloco_cli/retirar.rs#L138) |
| `bloco.concluir` | — | — | Pendente |
| `bloco.criar` | Bloco de assinatura na prévia e confirmação | 3 na prévia e 6 na confirmação | [Bancada](../../tests/aies_bloco_cli/fluxo.rs#L63) |
| `bloco.devolver` | Bloco recebido, com devolução verificada | 2 na prévia e 7 na confirmação | [Bancada](../../tests/aies_bloco_cli/fluxo.rs#L63) |
| `bloco.disponibilizar` | — | — | Pendente |
| `bloco.excluir` | — | — | Pendente |
| `bloco.incluir` | — | — | Pendente |
| `bloco.listar` | Primeira página ou página interna 2 | 2 ou 3 | [Bancada](../../tests/aies_bloco_cli.rs) |
| `bloco.obter` | Tipo e número informados, detalhe publicado | 3 | [Bancada](../../tests/aies_bloco_cli.rs) |
| `bloco.reabrir` | — | — | Pendente |
| `bloco.retirar` | Retirada de documento, prévia e confirmação | 3 na prévia e 7 na confirmação | [Bancada](../../tests/aies_bloco_cli/retirar.rs#L167) |
| `cadastro.listar` | Tipos de processo, sem abrir cadastro | 2 | [Bancada](../../tests/aies_processo_criar_cli/catalogo.rs#L4) |
| `contato.buscar` | Autocomplete independente | 3 → 2 pelo caminho compartilhado | [Código](../../src/catalogo_buscar_cli.rs) · comparação em treinamento pendente |
| `credenciais.cofre` | Salvar, consultar ou excluir no cofre | 0 | [Contrato](../../contracts/cli/credenciais.md) |
| `documento.agendar_publicacao` | — | — | Pendente |
| `documento.alterar` | — | — | Pendente |
| `documento.assinar` | Processo informado, antes e depois de confirmar | 5 na prévia e 7 na confirmação | [Contrato](../../contracts/cli/documento-assinar.md) · bancada |
| `documento.assinaturas_externas` | — | — | Pendente |
| `documento.baixar` | — | — | Pendente |
| `documento.buscar` | Sem autocomplete, páginas 1 e 2 | 3 → 2 na primeira e 4 → 3 na segunda | [PEN3](https://github.com/franklinbaldo/ies/pull/1254) |
| `documento.cancelar` | Prévia e cancelamento com releitura | 5 na prévia e 10 na confirmação | [Bancada](../../tests/aies_documento_cli/testes_cancelamento.rs#L5) |
| `documento.cancelar_assinatura_externa` | — | — | Pendente |
| `documento.cancelar_publicacao` | — | — | Pendente |
| `documento.ciente` | Prévia e ciência com lista e releitura | 4 na prévia e 11 na confirmação | [Bancada](../../tests/aies_documento_cli/testes_ciencia.rs#L6) |
| `documento.comentar` | — | — | Pendente |
| `documento.comentarios` | — | — | Pendente |
| `documento.criar` | — | — | Pendente |
| `documento.criar_relacionada` | — | — | Pendente |
| `documento.enviar_email` | — | — | Pendente |
| `documento.excluir` | — | — | Pendente |
| `documento.incluir` | — | — | Pendente |
| `documento.incluir-externo` | — | — | Pendente |
| `documento.liberar_assinatura_externa` | — | — | Pendente |
| `documento.listar_publicacoes` | — | — | Pendente |
| `documento.listar_versoes` | Histórico publicado, sem baixar o conteúdo | 5 | [Bancada](../../tests/aies_documento_cli/positivos.rs#L4) |
| `documento.mover` | — | — | Pendente |
| `documento.obter` | Documento interno, sem pastas fechadas, versões ou propriedades | 5 pela pesquisa rápida via Controle, 4 por ID, 3 pelo link de trabalho, 2 pelo link da árvore. No lote de dois: 8 → 4 | [Contrato](../../contracts/cli/documento-obter-web.md#caminho-e-requisições) · [Treinamento](../validacao-live/2026-11-04-documento-obter.md) |
| `documento.salvar` | — | — | Pendente |
| `grupo_acompanhamento.alterar` | — | — | Pendente |
| `grupo_acompanhamento.criar` | — | — | Pendente |
| `grupo_acompanhamento.excluir` | — | — | Pendente |
| `grupo_bloco.alterar` | Alteração de nome com releitura do catálogo | 4 na prévia e 8 na confirmação | [Bancada](../../tests/aies_bloco_cli/grupo_criar.rs#L109) |
| `grupo_bloco.criar` | Catálogo de grupos com releitura após criar | 4 na prévia e 8 na confirmação | [Bancada](../../tests/aies_bloco_cli/grupo_criar.rs#L67) |
| `grupo_bloco.excluir` | Exclusão por ID com releitura do catálogo | 3 na prévia e 7 na confirmação | [Bancada](../../tests/aies_bloco_cli/grupo_criar.rs#L176) |
| `grupo_contato.alterar` | Troca de membro e descrição | 5 na prévia e 9 na confirmação | [Bancada](../../tests/aies_grupo_contato_cli/alteracao.rs#L7) |
| `grupo_contato.criar` | Criação com resolução do membro e releitura por ID | 4 na prévia e 8 na confirmação | [Bancada](../../tests/aies_grupo_contato_excluir_cli.rs#L203) |
| `grupo_contato.excluir` | Prévia e confirmação do catálogo observado | 2 na prévia e 5 na confirmação | [Bancada](../../tests/aies_grupo_contato_excluir_cli.rs) |
| `grupo_contato.obter` | — | — | Pendente |
| `grupo_email.alterar` | Prévia e alteração com consulta do grupo relido | 3 na prévia e 6 na confirmação | [Bancada](../../tests/aies_grupo_email_criar_cli.rs#L121) |
| `grupo_email.criar` | Prévia e gravação com consulta do grupo relido | 3 na prévia e 6 na confirmação | [Bancada](../../tests/aies_grupo_email_criar_cli.rs#L108) |
| `grupo_email.excluir` | Prévia e exclusão com releitura da lista | 2 na prévia e 4 na confirmação | [Bancada](../../tests/aies_grupo_email_criar_cli.rs#L137) |
| `grupo_email.obter` | Catálogo e detalhe pelo ID | 3 | [Bancada](../../tests/aies_grupo_email_criar_cli.rs#L132) |
| `grupo_envio.alterar` | — | — | Pendente |
| `grupo_envio.criar` | — | — | Pendente |
| `grupo_envio.excluir` | — | — | Pendente |
| `grupo_envio.obter` | — | — | Pendente |
| `indice.caminho` | Descoberta do caminho do banco | 0 | [Contrato](../../contracts/cli/indice-caminho.md) |
| `indice.consultar` | Referência do Todos | — | [Evidência](../../contracts/evidencias/indice-consultar.md) · sem comando equivalente |
| `indice.resumo` | Referência do Todos | — | [Evidência](../../contracts/evidencias/indice-resumo.md) · sem comando equivalente |
| `marcador.alterar` | Alteração com releitura do detalhe | 3 na prévia e 6 na confirmação | [Bancada](../../tests/aies_marcadores_cli/criacao_confirmada.rs#L371) |
| `marcador.aplicar` | — | — | Pendente |
| `marcador.criar` | Prévia do cadastro e criação com releitura | 3 na prévia e 6 na confirmação | [Bancada](../../tests/aies_marcadores_cli/catalogo_unidade.rs#L233) · [Bancada](../../tests/aies_marcadores_cli/criacao_confirmada.rs#L327) |
| `marcador.desativar` | Prévia e desativação efetiva com releitura | 2 na prévia e 5 na confirmação | [Bancada](../../tests/aies_marcadores_cli/estado_confirmado.rs#L4) |
| `marcador.excluir` | Prévia e exclusão com releitura do catálogo | 3 na prévia e 5 na confirmação | [Bancada](../../tests/aies_marcadores_cli/excluir_confirmado.rs#L4) |
| `marcador.listar_processos` | Primeira página, ou página posterior com restauração | 5 ou 6 | [Contrato](../../contracts/cli/marcador-listar-processos.md) · fato derivado do fluxo |
| `marcador.reativar` | Prévia e reativação efetiva com releitura | 2 na prévia e 5 na confirmação | [Bancada](../../tests/aies_marcadores_cli/estado_confirmado.rs#L4) |
| `marcador.remover` | — | — | Pendente |
| `perfil.criar` | Assistente de perfil local | 0 | [Contrato](../../contracts/cli/wizard.md) |
| `processo.acessos_externos` | — | — | Pendente |
| `processo.acompanhar` | Abertura fria, confirmar inclusão ou retirada | 7 ou 6 | [Contrato](../../contracts/cli/processo-acompanhar.md) · bancada |
| `processo.alterar` | — | — | Pendente |
| `processo.andamento` | Abertura e histórico, seguidos pelo formulário | Abertura e histórico + 1 GET. Confirmar acrescenta 1 POST e releitura | [Contrato](../../contracts/cli/processo-andamento.md#orçamento) |
| `processo.anexar` | — | — | Pendente |
| `processo.anotar` | — | — | Pendente |
| `processo.atribuir` | Abertura fria com transporte injetado ou CLI com releitura integral | 4 na prévia e 6 na confirmação injetada. A confirmação na CLI usa 10 | [Contrato](../../contracts/cli/processo-atribuir.md) · [Bancada](../../tests/aies_atribuicao_cli/confirmacao.rs#L5) |
| `processo.buscar` | Primeira página com autocomplete da unidade geradora | 4 → 3 | [PEN3](https://github.com/franklinbaldo/ies/pull/1254) |
| `processo.cancelar_acesso_externo` | — | — | Pendente |
| `processo.ciente` | Prévia fria e ciência com prova na lista | 3 na prévia e 7 na confirmação | [Contrato](../../contracts/cli/processo-ciente.md#orçamento-de-requisições) · bancada |
| `processo.comentar` | — | — | Pendente |
| `processo.comentarios` | — | — | Pendente |
| `processo.concluir` | Abertura fria e confirmação com árvore guardada | 6 | [Contrato](../../contracts/cli/processo-concluir.md) · bancada |
| `processo.criar` | Prévia 4.0, confirmação 4.0 ou 4.1 | 3 na prévia e 6 ou 7 na confirmação | [Contrato](../../contracts/cli/processo-criar.md) · bancada |
| `processo.duplicar` | — | — | Pendente |
| `processo.enviar` | Um destino sem barra e abertura fria | 5 na prévia e 7 na confirmação | [Contrato](../../contracts/cli/processo-enviar.md) · bancada |
| `processo.enviar_email` | — | — | Pendente |
| `processo.excluir` | — | — | Pendente |
| `processo.exportar` | — | — | Pendente |
| `processo.juntar` | — | — | Pendente |
| `processo.liberar_acesso_externo` | — | — | Pendente |
| `processo.marcar` | Agregado | — | A aplicação e a retirada têm linhas próprias |
| `processo.obter` | Até a árvore, sem extras | 4 pelo Controle e pesquisa rápida, 3 por ID, 2 pelo link de trabalho, 1 pelo link da árvore | [Contrato](../../contracts/cli/processo-obter-arvore.md) · [Treinamento](../validacao-live/2026-11-03-processo-obter-arvore.md) |
| `processo.ponto_de_controle` | — | — | Pendente |
| `processo.pontos_de_controle` | — | — | Pendente |
| `processo.prazo` | Leitura ou confirmação sintética | Abertura + 1 na prévia e abertura + 3 na confirmação | [Contrato](../../contracts/cli/processo-prazo.md#caminho-e-orçamento) |
| `processo.reabrir` | Confirmação com índice frio ou link de trabalho conhecido | 6 → 5 | [Contrato](../../contracts/cli/processo-reabrir.md) · bancada |
| `processo.relacionar` | Abertura fria, adicionar ou remover vínculo | 7 para adicionar e 6 para remover | [Contrato](../../contracts/cli/processo-relacionar.md) · bancada |
| `processo.retomar` | — | — | Pendente |
| `processo.sobrestar` | — | — | Pendente |
| `repo.clonar` | Operação de repositório | — | Fora do tráfego SEI |
| `repo.criar` | Operação de repositório | — | Fora do tráfego SEI |
| `repo.excluir` | Operação de repositório | — | Fora do tráfego SEI |
| `repo.listar` | Operação de repositório | — | Fora do tráfego SEI |
| `repo.publicar` | Operação de repositório | — | Fora do tráfego SEI |
| `repo.receber` | Operação de repositório | — | Fora do tráfego SEI |
| `repo.sincronizar` | Operação de repositório | — | Fora do tráfego SEI |
| `repo.ver` | Operação de repositório | — | Fora do tráfego SEI |
| `sessao.login` | Sessão gravada e válida | 1 | [Contrato](../../contracts/cli/sessao-login.md) |
| `texto_padrao.alterar` | — | — | Pendente |
| `texto_padrao.criar` | — | — | Pendente |
| `texto_padrao.excluir` | — | — | Pendente |
| `texto_padrao.obter` | — | — | Pendente |
| `unidade.acervo` | Quadro vazio ou quadro com duas páginas | 3 ou 5 | [Bancada](../../tests/unidade_acervo_https.rs#L278) |
| `unidade.atual` | Unidade exibida no Controle | 1 | [Contrato](../../contracts/cli/unidade-atual.md) |
| `unidade.definir_colunas` | — | — | Pendente |
| `unidade.desempenho` | Período informado, relatório sem detalhamento | 3 | [Bancada](../../tests/unidade_desempenho_https.rs#L177) |
| `unidade.estatisticas` | Totais do período sem detalhamento | 3 | [Bancada](../../tests/unidade_acervo_https/estatisticas.rs#L52) |
| `unidade.listar` | Coleta completa de Goiás com 274 páginas, ou leitura local do mesmo snapshot | 278 → 0 | [Treinamento](../validacao-live/2026-11-05-unidades-falhas-contadas.md) |
| `unidade.listar_acompanhamentos` | — | — | Pendente |
| `unidade.listar_blocos` | Primeira página tipada ou página interna 2 | 2 ou 3 | [Contrato](../../contracts/cli/bloco-listar.md) |
| `unidade.listar_destinos` | Página filtrada na lupa de envio | 5 | [Contrato](../../contracts/cli/unidade-listar-destinos.md) |
| `unidade.listar_grupos_acompanhamento` | — | — | Pendente |
| `unidade.listar_grupos_bloco` | Controle, lista de blocos e lista de grupos | 3 | [Bancada](../../tests/aies_unidade_cli.rs) |
| `unidade.listar_grupos_contatos` | Lista da unidade | 2 | [Código](../../src/unidade_grupos_contatos/web.rs) |
| `unidade.listar_grupos_email` | Catálogo, inclusive vazio explícito | 2 | [Bancada](../../tests/aies_grupo_email_criar_cli.rs#L108) |
| `unidade.listar_grupos_envio` | — | — | Pendente |
| `unidade.listar_lixeira` | Lista da unidade | 2 | [Código](../../src/unidade_lixeira.rs) |
| `unidade.listar_marcadores` | Vista já adequada, ou troca e restauração | 2 ou 6 | [Contrato](../../contracts/cli/marcador-listar.md) |
| `unidade.listar_prazos` | Primeira lista da unidade | 2 | [Bancada](../../tests/aies_unidade_cli.rs) |
| `unidade.listar_processos` | Visão e página atuais, com POST se precisar navegar | 1 ou 2 | [Contrato](../../contracts/cli/unidade-listar-processos-paginas.md) |
| `unidade.listar_retornos` | Mês mostrado | 3 | [Contrato](../../contracts/cli/unidade-listar-retornos.md) |
| `unidade.listar_sobrestados` | Lista da unidade | 2 | [Contrato](../../contracts/cli/unidade-sobrestados.md) |
| `unidade.listar_textos_padrao` | — | — | Pendente |
| `unidade.painel` | Quadros da unidade ativa, com link guardado pelo Controle | 2 → 1 | [PEN3](../../contracts/cli/unidade-painel.md#teste-no-pen3) · [Bancada](../../tests/aies_comentarios_cli/unidade_painel.rs) |
| `unidade.pesquisar` | Consulta local após snapshot integral | 0 | [Treinamento](../validacao-live/2026-11-05-unidades-falhas-contadas.md) |
| `unidade.trocar` | Prévia e troca na UFRJ | 2 na prévia e 5 na confirmação | [Treinamento](../validacao-live/2026-11-05-unidade-trocar.md) |
| `usuario.listar_acessos` | — | — | Pendente |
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
| Lixeira e sobrestados | 2 → 1 em cada consulta | Reaproveitar o link do menu e conferir a unidade na tela atual. |
| Blocos tipados | 2 → 1 na listagem e 3 → 2 no detalhe | Reaproveitar o menu da lista e ler o bloco publicado na sessão. |
| Buscar e abrir processo | 1 a 2 requisições a menos na abertura | Colher o ID e o link das linhas verificadas da pesquisa. |
| Ler dois documentos do mesmo processo | 4 → 3 no caso medido na UnB | Compartilhar a árvore conferida dentro do lote. |

## Outros comandos

| Comando | Cenário | HTTP ao SEI | Fonte |
| --- | --- | --- | --- |
| `ies esquema` | Saída dos comandos locais | 0 | [Código](../../src/esquema_cli.rs) |
| `ies setup` | Configuração de arquivos de acesso | 0 | [Código](../../src/configuracao.rs) |
| `ies status` | Diagnóstico local ou verificação explícita do Controle | 0 ou 1 | [Matriz de capacidades](../matriz-derivacao-cli.md) |
| `ies unidade recebidos` e `gerados` | Visão e página já abertas | 1 | [Contrato](../../contracts/cli/unidade-recebidos-gerados.md) |
