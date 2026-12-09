# Requisições por operação de processo e documento

As contagens seguem os critérios da [matriz de requisições](matriz-requisicoes.md).
Quando uma linha usa “abertura”, some o custo de chegar à árvore pelo
caminho válido para o processo ou documento. Operações que conferem a
unidade exigem a abertura que publica essa identidade.

| Operação | Cenário | HTTP ao SEI | Fonte |
| --- | --- | --- | --- |
| `documento.agendar_publicacao` | — | — | Pendente |
| `documento.alterar` | — | — | Pendente |
| `documento.assinar` | Processo informado, antes e depois de confirmar | 5 na prévia e 7 na confirmação | [Contrato](../../contracts/cli/documento-assinar.md) · bancada |
| `documento.assinaturas_externas` | — | — | Pendente |
| `documento.baixar` | PDF em `--saida` com link da árvore guardado | 2 | [UnB](../validacao-live/2026-11-09-documento-incluir-externo-unb.md#segundo-ensaio-binário-corrigido-09112026-2130-utc) |
| `documento.buscar` | Sem autocomplete, páginas 1 e 2 | 3 → 2 na primeira e 4 → 3 na segunda | [PEN3](https://github.com/franklinbaldo/ies/pull/1254) |
| `documento.cancelar` | Prévia e cancelamento com releitura | 5 na prévia e 10 na confirmação | [Bancada](../../tests/aies_documento_cli/testes_cancelamento.rs#L5) |
| `documento.cancelar_assinatura_externa` | — | — | Pendente |
| `documento.cancelar_publicacao` | — | — | Pendente |
| `documento.ciente` | Prévia e ciência com lista e releitura | 4 na prévia e 11 na confirmação | [Bancada](../../tests/aies_documento_cli/testes_ciencia.rs#L6) |
| `documento.comentar` | Cadastro, POST e releitura da lista com o comentário | Abertura + 2 na prévia, abertura + 4 na confirmação | [Código](../../src/documento_comentarios/comentar.rs#L114) · [Bancada](../../tests/aies_comentarios_cli/documento.rs#L11) |
| `documento.comentarios` | Lista ou redirecionamento para o cadastro vazio | Abertura + 1 ou + 2 | [Código](../../src/documento_comentarios.rs#L152) |
| `documento.criar` | Documento interno no processo | 5 na prévia e 7 na confirmação | [Teste de transporte](../../src/documento_criar/tests_integracao.rs#L130) |
| `documento.criar_relacionada` | — | — | Pendente |
| `documento.enviar_email` | — | — | Pendente |
| `documento.excluir` | Oferta na árvore, exclusão e releitura com índice desligado | Abertura na prévia, abertura + 2 + nova abertura na confirmação | [Código](../../src/documento_excluir/confirmacao.rs#L51) · [Bancada](../../tests/aies_documento_criar_cli/exclusao.rs) |
| `documento.incluir` | — | — | Pendente |
| `documento.incluir-externo` | PDF no tipo Anexo, com prévia local ou Web | 0 local, 5 na prévia Web e 8 na confirmação | [Contrato](../../contracts/cli/documento-incluir-externo.md) · [UnB](../validacao-live/2026-11-09-documento-incluir-externo-unb.md#segundo-ensaio-binário-corrigido-09112026-2130-utc) |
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
| `processo.anotar` | Formulário de anotação, com releitura após gravar | Abertura + 1 na consulta ou prévia, abertura + 3 na confirmação | [Código](../../src/processo_anotar.rs#L104) · [Bancada](../../tests/aies_anotacao_cli.rs#L264) |
| `processo.atribuir` | Abertura fria com transporte injetado ou CLI com releitura integral | 4 na prévia e 6 na confirmação injetada. A confirmação na CLI usa 10 | [Contrato](../../contracts/cli/processo-atribuir.md) · [Bancada](../../tests/aies_atribuicao_cli/confirmacao.rs#L5) |
| `processo.buscar` | Primeira página com autocomplete da unidade geradora | 4 → 3 | [PEN3](https://github.com/franklinbaldo/ies/pull/1254) |
| `processo.cancelar_acesso_externo` | — | — | Pendente |
| `processo.ciente` | Prévia fria e ciência com prova na lista | 3 na prévia e 7 na confirmação | [Contrato](../../contracts/cli/processo-ciente.md#orçamento-de-requisições) · bancada |
| `processo.comentar` | Cadastro, POST e releitura da lista com o comentário | Abertura + 2 na prévia, abertura + 4 na confirmação | [Código](../../src/processo_comentar_web.rs#L244) |
| `processo.comentarios` | Lista ou redirecionamento para o cadastro vazio | Abertura + 1 ou + 2 | [Código](../../src/processo_comentarios_web.rs#L58) |
| `processo.concluir` | Abertura fria e confirmação com árvore guardada | 6 | [Contrato](../../contracts/cli/processo-concluir.md) · bancada |
| `processo.criar` | Prévia 4.0, confirmação 4.0 ou 4.1 | 3 na prévia e 6 ou 7 na confirmação | [Contrato](../../contracts/cli/processo-criar.md) · bancada |
| `processo.duplicar` | Um documento escolhido e releitura da cópia | Abertura + 1 na prévia, abertura + 4 na confirmação | [Código](../../src/processo_duplicar.rs#L179) · [Bancada](../../tests/aies_processo_criar_cli/duplicacao.rs#L120) |
| `processo.enviar` | Um destino sem barra e abertura fria | 5 na prévia e 7 na confirmação | [Contrato](../../contracts/cli/processo-enviar.md) · bancada |
| `processo.enviar_email` | — | — | Pendente |
| `processo.excluir` | Oferta na árvore e verificação pela pesquisa do NUP | Abertura na prévia, abertura + 3 na confirmação | [Bancada](../../tests/aies_processo_criar_cli/exclusao.rs#L95) |
| `processo.exportar` | PDF ou ZIP, depois de abrir o processo na unidade | Abertura + 3, ou 5 com link de trabalho guardado | [Código](../../src/processo_exportar.rs#L274) |
| `processo.juntar` | — | — | Pendente |
| `processo.liberar_acesso_externo` | — | — | Pendente |
| `processo.marcar` | Agregado | — | A aplicação e a retirada têm linhas próprias |
| `processo.obter` | Até a árvore, sem extras | 4 pelo Controle e pesquisa rápida, 3 por ID, 2 pelo link de trabalho, 1 pelo link da árvore | [Contrato](../../contracts/cli/processo-obter-arvore.md) · [Treinamento](../validacao-live/2026-11-03-processo-obter-arvore.md) |
| `processo.ponto_de_controle` | Seleção ou retirada que altera o ponto | Abertura + 1 na prévia, abertura + 3 na confirmação | [Código](../../src/processo_pontos_de_controle/alterar.rs#L134) · [Bancada](../../tests/aies_comentarios_cli/pontos_de_controle.rs#L139) |
| `processo.pontos_de_controle` | Opções e histórico, abertura pelo Controle | 4 | [Bancada](../../tests/aies_comentarios_cli/pontos_de_controle.rs#L88) |
| `processo.prazo` | Leitura ou confirmação sintética | Abertura + 1 na prévia e abertura + 3 na confirmação | [Contrato](../../contracts/cli/processo-prazo.md#caminho-e-orçamento) |
| `processo.reabrir` | Confirmação com índice frio ou link de trabalho conhecido | 6 → 5 | [Contrato](../../contracts/cli/processo-reabrir.md) · bancada |
| `processo.relacionar` | Abertura fria, adicionar ou remover vínculo | 7 para adicionar e 6 para remover | [Contrato](../../contracts/cli/processo-relacionar.md) · bancada |
| `processo.retomar` | Prévia fria ou com link de trabalho, confirmação fria | 3 → 2 na prévia, 6 na confirmação | [Contrato](../../contracts/cli/processo-sobrestar.md#requisições-e-evidências) |
| `processo.sobrestar` | Prévia fria ou com link de trabalho, confirmação fria | 3 → 2 na prévia, 6 na confirmação | [Contrato](../../contracts/cli/processo-sobrestar.md#requisições-e-evidências) |
