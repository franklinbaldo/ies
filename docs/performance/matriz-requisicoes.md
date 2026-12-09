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
| `bloco.anotar` | — | — | Pendente |
| `bloco.concluir` | — | — | Pendente |
| `bloco.criar` | — | — | Pendente |
| `bloco.devolver` | — | — | Pendente |
| `bloco.disponibilizar` | — | — | Pendente |
| `bloco.excluir` | — | — | Pendente |
| `bloco.incluir` | — | — | Pendente |
| `bloco.listar` | Primeira página ou página interna 2 | 2 ou 3 | [Bancada](../../tests/aies_bloco_cli.rs) |
| `bloco.obter` | Tipo e número informados, detalhe publicado | 3 | [Bancada](../../tests/aies_bloco_cli.rs) |
| `bloco.reabrir` | — | — | Pendente |
| `bloco.retirar` | — | — | Pendente |
| `cadastro.listar` | — | — | Pendente |
| `contato.buscar` | Autocomplete independente | 3 → 2 pelo caminho compartilhado | [Código](../../src/catalogo_buscar_cli.rs) · comparação em treinamento pendente |
| `credenciais.cofre` | Salvar, consultar ou excluir no cofre | 0 | [Contrato](../../contracts/cli/credenciais.md) |
| `documento.agendar_publicacao` | — | — | Pendente |
| `documento.alterar` | — | — | Pendente |
| `documento.assinar` | Processo informado, antes e depois de confirmar | 5 na prévia e 7 na confirmação | [Contrato](../../contracts/cli/documento-assinar.md) · bancada |
| `documento.assinaturas_externas` | — | — | Pendente |
| `documento.baixar` | — | — | Pendente |
| `documento.buscar` | Sem autocomplete, páginas 1 e 2 | 3 → 2 na primeira e 4 → 3 na segunda | [PEN3](https://github.com/franklinbaldo/ies/pull/1254) |
| `documento.cancelar` | — | — | Pendente |
| `documento.cancelar_assinatura_externa` | — | — | Pendente |
| `documento.cancelar_publicacao` | — | — | Pendente |
| `documento.ciente` | — | — | Pendente |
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
| `documento.listar_versoes` | — | — | Pendente |
| `documento.mover` | — | — | Pendente |
| `documento.obter` | Dois documentos internos do mesmo processo | 8 → 4 | [Treinamento](../validacao-live/2026-11-04-documento-obter.md) |
| `documento.salvar` | — | — | Pendente |
| `grupo_acompanhamento.alterar` | — | — | Pendente |
| `grupo_acompanhamento.criar` | — | — | Pendente |
| `grupo_acompanhamento.excluir` | — | — | Pendente |
| `grupo_bloco.alterar` | — | — | Pendente |
| `grupo_bloco.criar` | — | — | Pendente |
| `grupo_bloco.excluir` | — | — | Pendente |
| `grupo_contato.alterar` | — | — | Pendente |
| `grupo_contato.criar` | — | — | Pendente |
| `grupo_contato.excluir` | Prévia e confirmação do catálogo observado | 2 na prévia e 5 na confirmação | [Bancada](../../tests/aies_grupo_contato_excluir_cli.rs) |
| `grupo_contato.obter` | — | — | Pendente |
| `grupo_email.alterar` | — | — | Pendente |
| `grupo_email.criar` | — | — | Pendente |
| `grupo_email.excluir` | — | — | Pendente |
| `grupo_email.obter` | — | — | Pendente |
| `grupo_envio.alterar` | — | — | Pendente |
| `grupo_envio.criar` | — | — | Pendente |
| `grupo_envio.excluir` | — | — | Pendente |
| `grupo_envio.obter` | — | — | Pendente |
| `indice.caminho` | Descoberta do caminho do banco | 0 | [Contrato](../../contracts/cli/indice-caminho.md) |
| `indice.consultar` | Referência do Todos | — | [Evidência](../../contracts/evidencias/indice-consultar.md) · sem comando equivalente |
| `indice.resumo` | Referência do Todos | — | [Evidência](../../contracts/evidencias/indice-resumo.md) · sem comando equivalente |
| `marcador.alterar` | — | — | Pendente |
| `marcador.aplicar` | — | — | Pendente |
| `marcador.criar` | — | — | Pendente |
| `marcador.desativar` | — | — | Pendente |
| `marcador.excluir` | — | — | Pendente |
| `marcador.listar_processos` | Primeira página, ou página posterior com restauração | 5 ou 6 | [Contrato](../../contracts/cli/marcador-listar-processos.md) · fato derivado do fluxo |
| `marcador.reativar` | — | — | Pendente |
| `marcador.remover` | — | — | Pendente |
| `perfil.criar` | Assistente de perfil local | 0 | [Contrato](../../contracts/cli/wizard.md) |
| `processo.acessos_externos` | — | — | Pendente |
| `processo.acompanhar` | Abertura fria, confirmar inclusão ou retirada | 7 ou 6 | [Contrato](../../contracts/cli/processo-acompanhar.md) · bancada |
| `processo.alterar` | — | — | Pendente |
| `processo.andamento` | — | — | Pendente |
| `processo.anexar` | — | — | Pendente |
| `processo.anotar` | — | — | Pendente |
| `processo.atribuir` | Abertura fria, prévia e confirmar | 4 na prévia e 6 na confirmação | [Contrato](../../contracts/cli/processo-atribuir.md) · bancada |
| `processo.buscar` | Primeira página com autocomplete da unidade geradora | 4 → 3 | [PEN3](https://github.com/franklinbaldo/ies/pull/1254) |
| `processo.cancelar_acesso_externo` | — | — | Pendente |
| `processo.ciente` | — | — | Pendente |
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
| `processo.prazo` | — | — | Pendente |
| `processo.reabrir` | Confirmação com índice frio ou link de trabalho conhecido | 6 → 5 | [Contrato](../../contracts/cli/processo-reabrir.md) · bancada |
| `processo.relacionar` | — | — | Pendente |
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
| `unidade.acervo` | — | — | Pendente |
| `unidade.atual` | Unidade exibida no Controle | 1 | [Contrato](../../contracts/cli/unidade-atual.md) |
| `unidade.definir_colunas` | — | — | Pendente |
| `unidade.desempenho` | — | — | Pendente |
| `unidade.estatisticas` | — | — | Pendente |
| `unidade.listar` | Coleta completa de Goiás com 274 páginas, ou leitura local do mesmo snapshot | 278 → 0 | [Treinamento](../validacao-live/2026-11-05-unidades-falhas-contadas.md) |
| `unidade.listar_acompanhamentos` | — | — | Pendente |
| `unidade.listar_blocos` | Primeira página tipada ou página interna 2 | 2 ou 3 | [Contrato](../../contracts/cli/bloco-listar.md) |
| `unidade.listar_destinos` | Página filtrada na lupa de envio | 5 | [Contrato](../../contracts/cli/unidade-listar-destinos.md) |
| `unidade.listar_grupos_acompanhamento` | — | — | Pendente |
| `unidade.listar_grupos_bloco` | Controle, lista de blocos e lista de grupos | 3 | [Bancada](../../tests/aies_unidade_cli.rs) |
| `unidade.listar_grupos_contatos` | Lista da unidade | 2 | [Código](../../src/unidade_grupos_contatos/web.rs) |
| `unidade.listar_grupos_email` | — | — | Pendente |
| `unidade.listar_grupos_envio` | — | — | Pendente |
| `unidade.listar_lixeira` | Lista da unidade | 2 | [Código](../../src/unidade_lixeira.rs) |
| `unidade.listar_marcadores` | Vista já adequada, ou troca e restauração | 2 ou 6 | [Contrato](../../contracts/cli/marcador-listar.md) |
| `unidade.listar_prazos` | Primeira lista da unidade | 2 | [Bancada](../../tests/aies_unidade_cli.rs) |
| `unidade.listar_processos` | Visão e página atuais, com POST se precisar navegar | 1 ou 2 | [Contrato](../../contracts/cli/unidade-listar-processos-paginas.md) |
| `unidade.listar_retornos` | Mês mostrado | 3 | [Contrato](../../contracts/cli/unidade-listar-retornos.md) |
| `unidade.listar_sobrestados` | Lista da unidade | 2 | [Contrato](../../contracts/cli/unidade-sobrestados.md) |
| `unidade.listar_textos_padrao` | — | — | Pendente |
| `unidade.painel` | Quadros da unidade ativa | 2 | [Código](../../src/unidade_painel.rs) |
| `unidade.pesquisar` | Consulta local após snapshot integral | 0 | [Treinamento](../validacao-live/2026-11-05-unidades-falhas-contadas.md) |
| `unidade.trocar` | Prévia e troca na UFRJ | 2 na prévia e 5 na confirmação | [Treinamento](../validacao-live/2026-11-05-unidade-trocar.md) |
| `usuario.listar_acessos` | — | — | Pendente |
| `usuario.listar_pesquisas_salvas` | Lista da conta, com sessão válida | 3 → 2 | [Bancada](../../tests/aies_unidade_cli/pesquisas_salvas.rs) · [Contrato](../../contracts/cli/usuario-listar-pesquisas-salvas.md) |
| `usuario.listar_unidades` | Unidades oferecidas à conta | 2 | [Bancada](../../tests/aies_unidade_cli/unidades_permitidas.rs) |

## Rotas de abertura

As entradas autenticadas por ID interno custam 3 GETs até a árvore do
processo ou 4 requisições até o conteúdo do documento interno. O SEI
fornece o link assinado após a entrada. Se a árvore já tiver um endereço
válido no índice da sessão, os mesmos caminhos começam em 1 GET para o
processo e 2 para o documento. Use as contagens detalhadas dos
[contratos de processo](../../contracts/cli/processo-obter-arvore.md#orçamento-por-caminho)
e [documento](../../contracts/cli/documento-obter-web.md).

## Outros comandos

| Comando | Cenário | HTTP ao SEI | Fonte |
| --- | --- | --- | --- |
| `ies esquema` | Saída dos comandos locais | 0 | [Código](../../src/esquema_cli.rs) |
| `ies setup` | Configuração de arquivos de acesso | 0 | [Código](../../src/configuracao.rs) |
| `ies status` | Diagnóstico local ou verificação explícita do Controle | 0 ou 1 | [Matriz de capacidades](../matriz-derivacao-cli.md) |
| `ies unidade recebidos` e `gerados` | Visão e página já abertas | 1 | [Contrato](../../contracts/cli/unidade-recebidos-gerados.md) |
