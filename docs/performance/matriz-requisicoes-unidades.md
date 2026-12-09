# Requisições das operações de unidade

Consulte a [matriz de requisições do IES](matriz-requisicoes.md) para interpretar as contagens e consultar as demais operações.

| Operação | Cenário | HTTP ao SEI | Fonte |
| --- | --- | --- | --- |
| `unidade.acervo` | Quadro vazio ou quadro com duas páginas, sem e com o menu da consulta indexado | 3 → 2 se vazio, 5 → 4 com duas páginas. No PEN3, 10 → 9 | [PEN3](https://github.com/franklinbaldo/ies/pull/1286) · [Bancada](../../tests/unidade_acervo_https.rs#L278) |
| `unidade.atual` | Unidade exibida no Controle | 1 | [Contrato](../../contracts/cli/unidade-atual.md) |
| `unidade.definir_colunas` | Sessão em visão detalhada (D) ou resumida (R) | 2 em D ou 3 em R na prévia, 4 em D ou 5 em R na confirmação | [Contrato](../../contracts/cli/unidade-definir-colunas.md#sequência-e-orçamento) |
| `unidade.desempenho` | Período informado, relatório sem detalhamento com e sem menu indexado | 3 → 2 (GET do formulário e POST da consulta no caminho indexado) | [Bancada](../../tests/unidade_desempenho_https.rs#L177) |
| `unidade.estatisticas` | Totais do período sem detalhamento, sem e com o menu da consulta indexado | 3 → 2 (GET do formulário e POST da consulta no caminho indexado) | [PEN3](https://github.com/franklinbaldo/ies/pull/1286) · [Bancada](../../tests/unidade_acervo_https/estatisticas.rs#L52) |
| `unidade.listar` | Coleta completa de Goiás com 274 páginas, ou leitura local do mesmo snapshot | 278 → 0 | [Treinamento](../validacao-live/2026-11-05-unidades-falhas-contadas.md) |
| `unidade.listar_acompanhamentos` | Lista vazia ou duas páginas com retorno à primeira | 2 ou 4 | [Bancada](../../tests/aies_acompanhamento_cli/listagem.rs) |
| `unidade.listar_blocos` | Primeira página tipada ou página interna 2 | 2 → 1 ou 3 → 2, como em `bloco.listar` | [Contrato](../../contracts/cli/bloco-listar.md) |
| `unidade.listar_destinos` | Página filtrada na lupa de envio ou de bloco, sem e com a oferta direta no índice | 4 → 1 GET quando a lupa já publica os filtros e a página pedidos; 5 → 2 quando precisa consultar pelo POST; tentativa indexada rejeitada soma um GET | [Replay UnB](../../src/unidade_lupa/fluxo/destinos/acervo.rs) · [Bancada](../../tests/aies_grupo_envio_criar_cli/lupa_go.rs) |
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
