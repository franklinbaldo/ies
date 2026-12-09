# Requisições por operação de processo e documento

As contagens seguem os critérios da [matriz de requisições](matriz-requisicoes.md).

| Operação | Cenário | HTTP ao SEI | Fonte |
| --- | --- | --- | --- |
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
| `documento.criar` | Documento interno no processo | 5 na prévia e 7 na confirmação | [Teste de transporte](../../src/documento_criar/tests_integracao.rs#L130) |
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
| `processo.acessos_externos` | Lista de acessos, abertura pelo Controle | 4 | [Bancada](../../tests/aies_comentarios_cli/acessos_externos.rs#L54) |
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
| `processo.pontos_de_controle` | Opções e histórico, abertura pelo Controle | 4 | [Bancada](../../tests/aies_comentarios_cli/pontos_de_controle.rs#L88) |
| `processo.prazo` | Leitura ou confirmação sintética | Abertura + 1 na prévia e abertura + 3 na confirmação | [Contrato](../../contracts/cli/processo-prazo.md#caminho-e-orçamento) |
| `processo.reabrir` | Confirmação com índice frio ou link de trabalho conhecido | 6 → 5 | [Contrato](../../contracts/cli/processo-reabrir.md) · bancada |
| `processo.relacionar` | Abertura fria, adicionar ou remover vínculo | 7 para adicionar e 6 para remover | [Contrato](../../contracts/cli/processo-relacionar.md) · bancada |
| `processo.retomar` | Prévia fria ou com link de trabalho, confirmação fria | 3 → 2 na prévia, 6 na confirmação | [Contrato](../../contracts/cli/processo-sobrestar.md#requisições-e-evidências) |
| `processo.sobrestar` | Prévia fria ou com link de trabalho, confirmação fria | 3 → 2 na prévia, 6 na confirmação | [Contrato](../../contracts/cli/processo-sobrestar.md#requisições-e-evidências) |
