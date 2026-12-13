---
type: CommandContract
title: Acompanhamento Especial por prévia e confirmação observada
description: Prévia de inclusão e retirada; confirmação causal com POST único e releitura verificada
operation: processo.acompanhar
command: ies processo acompanhar NUP [--grupo G] [--observacao T] [--id ID] [--alterar] [--deixar] [--confirmar]
effect: write-process-state
implementation: partial
---

# `ies processo acompanhar NUP` — prévia e confirmação por leitura (Refs #254, #348)

O comando abre a árvore do processo e confere a unidade da sessão.
Lê o link assinado `acompanhamento_gerenciar` publicado na barra da raiz.
O GET pode retornar 302 para `acompanhamento_cadastrar` quando não existe
acompanhamento naquela unidade; este redirecionamento é **dado**, não
seguido automaticamente, e o destino é verificado pelo processo, ação,
origem e assinatura antes de fazer um GET explícito.

Com acompanhamentos, a página publica a tabela com resumo
`Tabela de Acompanhamentos.` e `btnAdicionar`, cuja URL vem da própria
tela. A lista incompleta não prova ausência. O grupo é escolhido pelo
**nome exato** entre as opções habilitadas de `selGrupoAcompanhamento`.
Grupo ausente ou repetido é erro tipado. O nome vazio usa a opção em
branco servida; não se inventa seu valor.

`--deixar` seleciona uma linha pela identidade; na ausência de
`--grupo`, exige no máximo uma. Se nenhum acompanhamento existe,
a prévia informa ausência de efeito. `--observacao` não combina com
`--deixar`. Uma inclusão de grupo já presente informa que nada deve
ser enviado, independentemente da observação.

`--alterar` exige `--grupo` ou `--observacao`, seleciona um único
acompanhamento existente (opcionalmente por `--id` quando houver mais de
uma linha na unidade), lê a oferta assinada `acompanhamento_alterar` na
linha escolhida e deriva uma única submissão `acompanhamento_alterar`
(`hdnIdAcompanhamento`, `selGrupoAcompanhamento`, `txaObservacao`,
`sbmAlterarAcompanhamento`). Se grupo e observação já coincidirem com a
linha selecionada, retorna `ja_estava: true` sem POST. Na releitura do
gerenciador, comprova que o item alterado manteve o ID com grupo e
observação esperados e que os demais acompanhamentos não mudaram.

## Estado desta fatia

- **Prévia:** implementada com leituras reais da interface Web. A saída
  informa `numero`, `unidade`, `operacao`, `grupo`, `observacao`,
  `id_acompanhamento` quando houver, `ja_estava`, `confirmado`,
  `alterado`, `origem:web` e `requisicoes`.
- **Inclusão `--confirmar`:** a tela servida é validada e dela é
  derivada exatamente uma submissão `acompanhamento_cadastrar`, com
  `selGrupoAcompanhamento` oferecido, `txaObservacao`, ocultos e botão
  observados. Um POST no máximo, sem retry e sem seguir 302. Releitura
  explícita do gerenciador prova uma única linha nova com grupo e
  observação pedidos, preservadas as linhas anteriores. Falha no POST
  também exige releitura: se a alteração não puder ser comprovada,
  saída **1**, sem retry. A causa segue a mesma regra da retirada:
  `ReleituraFalhou` para transporte/decodificação, 302 como
  `RedirecionamentoDeAcompanhamentoInesperado`, lista ilegível com o
  erro do leitor e divergência de estado como `AcompanhamentoNaoConfirmado`.
  A inclusão já existente resulta em sucesso sem POST.
  O anti-IES serve o cadastro (GET e POST `acompanhamento_cadastrar`, com
  grupos semeados por unidade no SQLite) e `btnAdicionar` na lista; o E2E
  CLI ↔ anti-IES ↔ SQLite cobre a inclusão confirmada com um POST e a
  releitura 503 com `ReleituraFalhou`, sem reenvio. A forma da tela e o
  302 após o POST são hipótese sintética, sem confronto com cassette.
- **Retirada `--deixar --confirmar`:** aprovada nas instalações alcançáveis
  de treinamento em 05/12/2026 ([relatório](../../docs/validacao-live/2026-12-05-promocao-escritas-6-instalacoes.md))
  e liberada também em produção. A oferta da linha (`acaoExcluir` isolada no
  `<script>`) e a action assinada `acompanhamento_excluir` são reconhecidas
  na própria tela servida. O envio reescreve somente `hdnInfraItemId`,
  executa **um POST** e faz GET novo do gerenciador: quando restam itens,
  confirma quando exatamente a identidade solicitada desapareceu e todas as
  outras foram preservadas; quando havia um único item (`antes.len() == 1`),
  aceita o 302 verificado de `acompanhamento_gerenciar` para
  `acompanhamento_cadastrar` com GET explícito e confirmação do formulário sem
  o grupo retirado. Grupo solicitado já ausente é no-op sem POST. Resposta/estado
  incerto produz saída **1**, sem retry. Falha de transporte/decodificação na
  releitura posterior ao POST mantém o efeito incerto e a causa tipada
  `ReleituraFalhou`. Uma lista ilegível propaga seu erro de leitura; divergência
  de estado permanece `AcompanhamentoNaoConfirmado`.
- **Orçamento:** confirmação fria usa **8 requisições** na inclusão e **7**
  na retirada. Quando `processo NUP` já abriu a árvore, a oferta assinada do
  gerenciador pode ser reutilizada na mesma instalação, geração de sessão,
  unidade numérica e ID do processo: a confirmação usa **4** na inclusão e
  **3** na retirada. Jornada completa medida: 12/11 sem índice e 8/7 com a
  oferta aquecida (abertura = 4). A sigla precisa ter sido observada no
  Controle da mesma geração; `--unidade`, quando informada, deve coincidir.
  O GET do gerenciador segue fresco e sua action confirma ID/unidade; a leitura
  posterior ao POST continua obrigatória. Oferta recusada por 404/410 ou tela
  fora do escopo é esquecida e segue pela abertura normal. Login, WAF e 5xx
  são terminais. Nunca há retry do POST.
- **Fonte:** observação histórica do Todos na UnB em 15/10/2026
  (`tests/test_processo_acompanhar_010.py` @323eb01), cassettes
  `processo-acompanhar-*` e as demais gravações dessa operação.
- A/B da CLI anti-IES e auditoria de oito cassettes originais verificadas:
  [inclusão](../../tests/aies_acompanhamento_cli/inclusao.rs),
  [retirada](../../tests/aies_acompanhamento_cli/confirmacao.rs) e
  [resultado do replay focal](https://github.com/franklinbaldo/ies/actions/runs/48484236568).
  Não foi feita operação ao vivo no SEI.

Os erros (o stderr traz o nome do erro):
`ErroAcompanhar::LinkNaoPublicado`,
`ErroAcompanhar::CadastroDeOutroProcesso`,
`ErroAcompanhar::GruposNaoPublicados`,
`ErroAcompanhar::GrupoNaoOferecido`,
`ErroAcompanhar::GrupoAmbiguo`,
`ErroAcompanhar::ListaNaoPublicada`,
`linha_de_acompanhamento_invalida`,
`ErroAcompanhar::EscolhaDeAcompanhamentoAmbigua`, entre outros
em `src/processo_acompanhar.rs`.

Todos os URLs assinados e cookies ficam privados; nenhuma saída ou
fixture contém credencial real. Nenhuma operação é dirigida à produção.

## Inventário de erros tipados

A coluna é o que aparece no stderr: o erro tipado, com o tipo que o declara.

| Erro (stderr) | Condição |
| --- | --- |
| `ErroAcompanhar::AlteracaoNaoOferecida` | A linha escolhida não publica o link assinado `acompanhamento_alterar` |
| `ErroAcompanhar::AcompanhamentoNaoConfirmado` | A releitura não demonstrou a alteração exata; incerto |
| `ErroAcompanhar::ReleituraFalhou(FalhaTransporte)` | Falha de transporte/decodificação na releitura após POST; escrita incerta |
| `ErroAcompanhar::LinkNaoPublicado` | A barra do processo não oferece Acompanhamento Especial |
| `ErroAcompanhar::EscolhaDeAcompanhamentoAmbigua` | Mais de uma linha satisfaz a escolha de remoção |
| `ErroAcompanhar::Barra(ErroAcompanharNaBarra::Barra(ErroBarraDoProcesso::BarraDoProcessoForaDaFormaObservada))` | Barra fora do formato observado |
| `ErroAcompanhar::Barra(ErroAcompanharNaBarra::Barra(ErroBarraDoProcesso::BarrasDoProcessoRepetidasNaArvore))` | A árvore publica mais de uma barra para a raiz |
| `ErroAcompanhar::CadastroDeOutroProcesso` | Identidade do processo divergente no cadastro |
| `ErroAcompanhar::CadastroNaoPublicado` | Formulário de cadastro ausente |
| `ErroAcompanhar::ColunasDeAcompanhamentosInvalidas` | Cabeçalho da lista incompleto ou repetido |
| `ErroAcompanhar::FormulariosDeAcompanhamentoRepetidos` | Mais de um formulário para a operação |
| `ErroAcompanhar::GrupoAmbiguo` | O nome informado corresponde a mais de uma opção |
| `ErroAcompanhar::GrupoNaoOferecido` | Grupo solicitado não é oferecido na tela |
| `ErroAcompanhar::GrupoJaAcompanhado` | O grupo já aparece na lista anterior |
| `ErroAcompanhar::GruposNaoPublicados` | Select de grupos ausente ou sem opções |
| `ErroAcompanhar::HtmlDeAcompanhamentoInvalido` | HTML ilegível ou acima do limite |
| `ErroAcompanhar::IdDeAcompanhamentoRepetido` | A tabela repete a identidade de uma linha |
| `ErroAcompanhar::LinhaDeAcompanhamentoInvalida` | Colunas ou checkbox de uma linha fora da forma |
| `ErroAcompanhar::Barra(ErroAcompanharNaBarra::LinkDeOutroProcesso)` | Link assinado da barra indica outro processo |
| `ErroAcompanhar::Barra(ErroAcompanharNaBarra::LinkDeAcompanhamentoNaoReconhecido)` | Link da barra não segue a forma permitida |
| `ErroAcompanhar::Barra(ErroAcompanharNaBarra::LinksDeAcompanhamentoRepetidos)` | Mais de um link de acompanhamento na barra |
| `ErroAcompanhar::ListaNaoPublicada` | Não existe tabela comprovando a lista |
| `ErroAcompanhar::ListasDeAcompanhamentosRepetidas` | Mais de uma tabela de acompanhamento |
| `ErroAcompanhar::OpcoesDeGrupoDeAcompanhamentoInvalidas` | Option sem valor válido |
| `ErroAcompanhar::OrigemNaoAutorizada` | Origem da sessão inválida |
| `ErroAcompanhar::PedidoDeAcompanhamentoInvalido` | Combinação de opções inválida |
| `ErroAcompanhar::NenhumAcompanhamento` | Não há linha a selecionar para remoção |
| `ErroAcompanhar::RedirecionamentoDeAcompanhamentoInesperado` | Redirect não comprovado para o cadastro da mesma origem |
| `ErroAcompanhar::TelaDeAcompanhamentoInesperada` | Formato ou controle da tela divergente |
| `ErroAcompanhar::UnidadeNaoPublicada` | Unidade da tela não está publicada |
