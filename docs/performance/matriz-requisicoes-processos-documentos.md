# Requisições por operação de processo e documento

As contagens seguem os critérios da [matriz de requisições](matriz-requisicoes.md).
Quando uma linha usa “abertura”, some o custo de chegar à árvore pelo
caminho válido para o processo ou documento. Operações que conferem a
unidade exigem a abertura que publica essa identidade.

| Operação | Cenário | HTTP ao SEI | Fonte |
| --- | --- | --- | --- |
| `documento.agendar_publicacao` | Formulário de agendamento, releitura da árvore e da lista | Abertura + 1 na prévia, abertura + 3 + nova abertura na confirmação | [Código](../../src/documento_publicacoes/agendamento.rs#L336) |
| `documento.alterar` | Alterar a descrição e reler o cadastro | Abertura + 1 na prévia, abertura + 3 na confirmação | [Código](../../src/propriedades_documento/alterar.rs#L245) |
| `documento.assinar` | Processo informado, antes e depois de confirmar | 5 na prévia e 7 na confirmação | [Contrato](../../contracts/cli/documento-assinar.md) · bancada |
| `documento.assinaturas_externas` | Lista servida para o documento | Abertura + 1 | [Código](../../src/documento_assinaturas_externas.rs#L220) |
| `documento.baixar` | PDF em `--saida` com link da árvore guardado | 2 | [UnB](../validacao-live/2026-11-09-documento-incluir-externo-unb.md#segundo-ensaio-binário-corrigido-09112026-2130-utc) |
| `documento.buscar` | Sem autocomplete, páginas 1 e 2 | 3 → 2 na primeira e 4 → 3 na segunda | [PEN3](https://github.com/franklinbaldo/ies/pull/1254) |
| `documento.cancelar` | Prévia e cancelamento com releitura | 5 na prévia e 10 na confirmação | [Bancada](../../tests/aies_documento_cli/testes_cancelamento.rs#L5) |
| `documento.cancelar_assinatura_externa` | Lista, modal e confirmação com releitura | Abertura + 2 na prévia, abertura + 4 na confirmação | [Código](../../src/documento_assinaturas_externas/cancelamento.rs#L259) |
| `documento.cancelar_publicacao` | Lista de agendamentos e releitura da árvore | Abertura + 1 na prévia, abertura + 2 + nova abertura na confirmação | [Código](../../src/documento_publicacoes/cancelamento.rs#L234) |
| `documento.ciente` | Prévia e ciência com lista e releitura | 4 na prévia e 11 na confirmação | [Bancada](../../tests/aies_documento_cli/testes_ciencia.rs#L6) |
| `documento.comentar` | Cadastro, POST e releitura da lista com o comentário | Abertura + 2 na prévia, abertura + 4 na confirmação | [Código](../../src/documento_comentarios/comentar.rs#L114) · [Bancada](../../tests/aies_comentarios_cli/documento.rs#L11) |
| `documento.comentarios` | Lista ou redirecionamento para o cadastro vazio | Abertura + 1 ou + 2 | [Código](../../src/documento_comentarios.rs#L152) |
| `documento.criar` | Documento interno no processo | 5 na prévia e 7 na confirmação | [Teste de transporte](../../src/documento_criar/tests_integracao.rs#L130) |
| `documento.criar_relacionada` | Cadastro do documento de origem e releitura da árvore sem índice | Abertura + 1 na prévia, abertura + 2 + nova abertura na confirmação | [Código](../../src/documento_criar/relacionada.rs#L180) · [Releitura](../../src/documento_criar/confirmacao.rs#L121) |
| `documento.enviar_email` | Janela, formulário e conferência no histórico | Abertura + 2 na prévia, abertura + 5 na confirmação | [Código](../../src/documento_email.rs) · [Releitura](../../src/documento_email/web.rs#L327) |
| `documento.excluir` | Oferta na árvore, exclusão e releitura com índice desligado | Abertura na prévia, abertura + 2 + nova abertura na confirmação | [Código](../../src/documento_excluir/confirmacao.rs#L51) · [Bancada](../../tests/aies_documento_criar_cli/exclusao.rs) |
| `documento.incluir` | Documento interno em lote de processos do Controle | 2 na prévia, 3 mais duas aberturas por processo na confirmação | [Código](../../src/documento_incluir.rs#L189) |
| `documento.incluir-externo` | PDF no tipo Anexo, com prévia local ou Web | 0 local, 5 na prévia Web e 8 na confirmação | [Contrato](../../contracts/cli/documento-incluir-externo.md) · [UnB](../validacao-live/2026-11-09-documento-incluir-externo-unb.md#segundo-ensaio-binário-corrigido-09112026-2130-utc) |
| `documento.liberar_assinatura_externa` | Lista e autocomplete do destinatário | Abertura + 2 na prévia, abertura + 4 na confirmação | [Código](../../src/documento_assinaturas_externas/liberacao.rs#L274) |
| `documento.listar_publicacoes` | Lista de publicações do documento | Abertura + 1 | [Código](../../src/documento_publicacoes.rs#L179) |
| `documento.listar_versoes` | Histórico publicado, sem baixar o conteúdo | 5 | [Bancada](../../tests/aies_documento_cli/positivos.rs#L4) |
| `documento.mover` | Seleção do destino e releitura das duas árvores | Abertura + 2 na prévia, abertura + 3 + as duas releituras na confirmação | [Código](../../src/documento_mover.rs#L208) |
| `documento.obter` | Documento interno, sem pastas fechadas, versões ou propriedades | 5 pela pesquisa rápida via Controle, 4 por ID, 3 pelo link de trabalho, 2 pelo link da árvore. No lote de dois: 8 → 4 | [Contrato](../../contracts/cli/documento-obter-web.md#caminho-e-requisições) · [Treinamento](../validacao-live/2026-11-04-documento-obter.md) |
| `documento.salvar` | Comparação local ou confirmação pelo editor de uma seção | 0 na prévia local e 10 na confirmação do roteiro sintético | [Contrato](../../contracts/cli/documento-salvar.md#base-não-verificada) · [Bancada](../../tests/aies_documento_cli/testes_editor.rs#L144) |
| `processo.acessos_externos` | Primeira leitura fria e repetição na mesma sessão com `--unidade`; reusa o link publicado de `procedimento_trabalhar` e confere identidade e unidade antes de ler a árvore | 4 → 3 (25% menos); a segunda leitura dispensa apenas `procedimento_controlar` | [Bancada](../../tests/aies_comentarios_cli/acessos_externos.rs) |
| `processo.acompanhar` | Abertura fria, confirmar inclusão ou retirada | 7 ou 6 | [Contrato](../../contracts/cli/processo-acompanhar.md) · bancada |
| `processo.alterar` | Alterar especificação sem consultas de catálogo | Abertura + 1 na prévia, abertura + 3 + nova abertura na confirmação | [Código](../../src/propriedades_processo/alteracao.rs#L326) |
| `processo.andamento` | Abertura e histórico, seguidos pelo formulário | Abertura e histórico + 1 GET. Confirmar acrescenta 1 POST e releitura | [Contrato](../../contracts/cli/processo-andamento.md#orçamento) |
| `processo.anexar` | Formulário, duas consultas e releitura da lista e da árvore | Abertura + 3 na prévia, abertura + 5 + nova abertura na confirmação | [Código](../../src/processo_anexar/fluxo.rs#L166) · [Releitura](../../src/processo_anexar/fluxo/escrita.rs#L46) |
| `processo.anotar` | Formulário de anotação, com releitura após gravar | Abertura + 1 na consulta ou prévia, abertura + 3 na confirmação | [Código](../../src/processo_anotar.rs#L104) · [Bancada](../../tests/aies_anotacao_cli.rs#L264) |
| `processo.atribuir` | Abertura fria com transporte injetado ou CLI com releitura integral | 4 na prévia e 6 na confirmação injetada. A confirmação na CLI usa 10 | [Contrato](../../contracts/cli/processo-atribuir.md) · [Bancada](../../tests/aies_atribuicao_cli/confirmacao.rs#L5) |
| `processo.buscar` | Páginas 1 e 2 sem autocomplete, mais primeira página com autocomplete da unidade geradora | Sem índice: 3 na página 1 e 4 na página 2; com índice: 2 e 3. Com autocomplete: 4 → 3 na página 1. A busca colhe o link de trabalho para `processo.obter` | [Treinamento](../validacao-live/2026-11-03-processo-buscar.md) · [PEN3](../validacao-live/2026-11-04-processo-buscar.md) · [Autocomplete](https://github.com/franklinbaldo/ies/pull/1254) · [Bancada](../../src/pesquisa_web/tests_colheita_resultados.rs) |
| `processo.cancelar_acesso_externo` | Lista, modal e confirmação com releitura | Abertura + 2 na prévia, abertura + 4 na confirmação | [Código](../../src/processo_acessos_externos/cancelamento.rs#L163) |
| `processo.ciente` | Prévia fria e ciência com prova na lista | 3 na prévia e 7 na confirmação | [Contrato](../../contracts/cli/processo-ciente.md#orçamento-de-requisições) · bancada |
| `processo.comentar` | Cadastro, POST e releitura da lista com o comentário | Abertura + 2 na prévia, abertura + 4 na confirmação | [Código](../../src/processo_comentar_web.rs#L244) |
| `processo.comentarios` | Lista repetida na mesma sessão com `--unidade`; reusa `procedimento_trabalhar` publicado e confere identidade e unidade antes da árvore | 4 → 3 (25% menos); a segunda leitura dispensa apenas `procedimento_controlar`. Lista vazia ainda pode somar 1 GET de cadastro | [Bancada](../../tests/aies_comentarios_cli.rs) · [Código](../../src/processo_comentarios_web.rs#L58) |
| `processo.concluir` | Abertura fria e confirmação com árvore guardada | 6 | [Contrato](../../contracts/cli/processo-concluir.md) · bancada |
| `processo.criar` | Prévia 4.0, confirmação 4.0 ou 4.1 | 3 na prévia e 6 ou 7 na confirmação | [Contrato](../../contracts/cli/processo-criar.md) · bancada |
| `processo.duplicar` | Um documento escolhido e releitura da cópia | Abertura + 1 na prévia, abertura + 4 na confirmação | [Código](../../src/processo_duplicar.rs#L179) · [Bancada](../../tests/aies_processo_criar_cli/duplicacao.rs#L120) |
| `processo.enviar` | Um destino sem barra e abertura fria | 5 na prévia e 7 na confirmação | [Contrato](../../contracts/cli/processo-enviar.md) · bancada |
| `processo.enviar_email` | Janela, formulário e conferência no histórico | Abertura + 2 na prévia, abertura + 5 na confirmação | [Código](../../src/processo_email.rs#L98) · [Releitura](../../src/documento_email/web.rs#L327) |
| `processo.excluir` | Oferta na árvore e verificação pela pesquisa do NUP | Abertura na prévia, abertura + 3 na confirmação | [Bancada](../../tests/aies_processo_criar_cli/exclusao.rs#L95) |
| `processo.exportar` | PDF ou ZIP, depois de abrir o processo na unidade | Abertura + 3, ou 5 com link de trabalho guardado | [Código](../../src/processo_exportar.rs#L274) |
| `processo.juntar` | Um PDF público do tipo Anexo, pelo fluxo de inclusão externa | 5 na prévia Web e 8 na confirmação no cenário da UnB | [Código](../../src/documento_externo_incluir_cli.rs#L87) · [Medição do fluxo](../validacao-live/2026-11-09-documento-incluir-externo-unb.md#segundo-ensaio-binário-corrigido-09112026-2130-utc) |
| `processo.liberar_acesso_externo` | Lista e duas consultas para identificar o destinatário | Abertura + 3 na prévia, abertura + 5 na confirmação | [Código](../../src/processo_acessos_externos/liberacao.rs#L312) · [Consultas](../../src/processo_acessos_externos/liberacao.rs#L170) |
| `processo.marcar` | Agregado | — | A aplicação e a retirada têm linhas próprias |
| `processo.obter` | Até a árvore, sem extras | 4 pelo Controle e pesquisa rápida, 3 por ID, 2 pelo link de trabalho (também colhido pela pesquisa), 1 pelo link da árvore | [Contrato](../../contracts/cli/processo-obter-arvore.md) · [Treinamento](../validacao-live/2026-11-03-processo-obter-arvore.md) · [Teste da colheita](../../src/pesquisa_web/tests_colheita_resultados.rs) |
| `processo.ponto_de_controle` | Seleção ou retirada que altera o ponto | Abertura + 1 na prévia, abertura + 3 na confirmação | [Código](../../src/processo_pontos_de_controle/alterar.rs#L134) · [Bancada](../../tests/aies_comentarios_cli/pontos_de_controle.rs#L139) |
| `processo.pontos_de_controle` | Opções e histórico, primeira leitura fria e repetição na mesma sessão com `--unidade`; reusa `procedimento_trabalhar` e confere identidade e unidade | 4 → 3 (25% menos); a segunda leitura dispensa apenas `procedimento_controlar` | [Bancada](../../tests/aies_comentarios_cli/pontos_de_controle.rs) |
| `processo.prazo` | Leitura ou confirmação sintética | Abertura + 1 na prévia e abertura + 3 na confirmação | [Contrato](../../contracts/cli/processo-prazo.md#caminho-e-orçamento) |
| `processo.reabrir` | Confirmação com índice frio ou link de trabalho conhecido | 6 → 5 | [Contrato](../../contracts/cli/processo-reabrir.md) · bancada |
| `processo.relacionar` | Abertura fria, adicionar ou remover vínculo | 7 para adicionar e 6 para remover | [Contrato](../../contracts/cli/processo-relacionar.md) · bancada |
| `processo.retomar` | Prévia fria ou com link de trabalho, confirmação fria | 3 → 2 na prévia, 6 na confirmação | [Contrato](../../contracts/cli/processo-sobrestar.md#requisições-e-evidências) |
| `processo.sobrestar` | Prévia fria ou com link de trabalho, confirmação fria | 3 → 2 na prévia, 6 na confirmação | [Contrato](../../contracts/cli/processo-sobrestar.md#requisições-e-evidências) |
