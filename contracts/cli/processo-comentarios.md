---
type: CommandContract
operation: processo.comentarios
implementation: partial
title: Leitura e escrita de comentários em processos
description: Contrato da operação processo comentarios e processo comentar com leitura da tabela e reconciliação da escrita
---

# Comentários do processo (#257)

`ies processo comentarios NUP --json` está conectado à leitura Web:
reutiliza uma oferta `comentario_listar` somente quando o índice a associa à
mesma instalação, sessão, unidade e identidade de processo. A resposta direta
precisa provar ação, ID e unidade numérica; caso contrário, o comando volta à
abertura da árvore e exige a oferta nela publicada. Só declara
`lista_completa=true` quando a tabela e o total foram integralmente conferidos
ou quando o caminho normal confirma um 302 para o cadastro do mesmo processo
e lê o formulário vazio. A ausência de link não vira lista vazia.
`ies processo comentar NUP --texto T` tem **prévia de leitura**
para lista já publicada com comentários ou cadastro vazio: abre o link
`Novo` servido pela lista ou segue o 302 validado,
confere o formulário `frmComentarioCadastro` e os controles de descrição e
cadastro sem realizar POST. `--confirmar` envia um único POST (aprovado nas
instalações alcançáveis de treinamento em 05/12/2026 e liberado também em
produção; [relatório](../../docs/validacao-live/2026-12-05-promocao-escritas-6-instalacoes.md))
e exige uma releitura completa com o id aceito e o texto exato.

## Observação

Oráculo: Todos `src/todos/comentarios.py` e
`tests/test_comentarios_010.py` @323eb01, observação de UFRJ 4.1,
GO 5.0 e [acervo UnB](../../cassettes/unb/comentarios-ciclo-unb--c7d0c8a53b5e.md).

O link da barra da árvore usa `comentario_listar`, extraído sem montar URL e validado quanto à origem, identidade do processo e unicidade. Sem comentários,
a lista redireciona ao formulário `frmComentarioCadastro`, contendo
`txaDescricao` e botão `sbmCadastrarComentario`. Com comentários,
a tela contém `form#frmComentarioLista` e `table#tblComentarios`,
cujo caption declara o total. A visão `hdnVisualizacao` vale P
(processo) ou T (processo e documentos). No 4.x a linha de dados
vem seguida de `tr.trComentario`; no 5.0 há coluna Texto na
própria linha.

## Leitura

Leitura (`processo comentarios NUP [--todos] [--pagina N | --todas]`) tenta primeiro a oferta indexada quando `--unidade` está ausente;
sem oferta elegível, abre o processo por um caminho autorizado já observado
e segue exclusivamente o link publicado na árvore conferida, sem reconstruir
assinaturas. Projeta id, data/hora, unidade, usuário e texto; protocolo
e tipo apenas quando publicados. Sem `--unidade`, o índice pode reutilizar
diretamente a oferta `comentario_listar` publicada por uma árvore conferida
na mesma instalação, sessão, unidade e processo. O formulário retornado deve
confirmar ação, ID do processo e unidade numérica; oferta recusada é esquecida
condicionalmente e volta à abertura pela árvore. Com `--unidade`, o comando
mantém a tela de trabalho e a árvore para conferir a unidade.

Flags adicionais de leitura:
- `--todos`: quando a tela abre na visão `P` e publica o controle `ancVisualizacao` (`verComentarios('T')`), envia um POST em `frmComentarioLista` com `hdnVisualizacao=T` para incluir comentários dos documentos vinculados ao processo; se a sessão já estiver em `T`, não repete o POST. Em cadastro vazio (`CadastroSemComentarios`, sem tabela nem alternância), recusa com erro tipado para não silenciar comentários documentais invisíveis.
- `--pagina N` (1-based) e `--todas`: navegam pela paginação Infra (`hdnInfraPaginaAtual`, `selInfraPaginacaoSuperior`/`Inferior`) sobre a tabela de comentários (`frmComentarioLista`), conferindo unidade compatível, continuidade de faixas, total estável e ausência de IDs duplicados; `--todas` restaura a página inicial ao final e garante `lista_completa: true`. Sem `--pagina` nem `--todas`, listas paginadas devolvem a página atual com `faixa_observada` e `lista_completa: false`.

O leitor estrutural:
- recusa lista sem tabela, cabeçalho, legenda ou visão identificável;
- recusa ids duplicados, texto sem linha correspondente ou divergência entre a faixa/total da legenda e o número de linhas da página lida;
- no atalho indexado, reconhece cadastro vazio somente após 302 cuja
  localização confirma ação, identidade e unidade numérica e GET do cadastro
  com a mesma prova; se a oferta não passar, volta ao percurso normal;
- no percurso normal, preserva a conferência anterior do processo e a leitura
  estrutural do cadastro, sem recusar uma leitura válida só porque a unidade
  não está publicada numericamente;
- não transforma `null` ou tabela ausente em lista vazia.

Se a leitura recebe uma página de login ou o redirecionamento tipado do
Controle para o login, o comando faz o relogin único configurado e recomeça
a leitura desde a abertura do processo, conferindo novamente a unidade quando
`--unidade` foi informado. A saída soma as requisições da tentativa inicial,
do login e da leitura refeita; inclui `relogin: true` somente quando este
processo realizou o login. Recusas 401/403, bloqueio WAF e outros
redirecionamentos não acionam relogin nem nova tentativa.

Orçamento de leitura: sem índice, 4 GETs no cenário completo; com apenas a
árvore aquecida, 2 GETs (árvore e lista); com oferta direta aquecida, 1 GET;
`--todos` soma +1 POST quando a lista abre em `P`; `--pagina N` e `--todas` somam os POSTs da navegação Infra.
A abertura de `processo NUP` pode publicar a oferta da barra na mesma sessão,
instalação, unidade e vínculo NUP→ID; seu custo de 3 GETs foi contado na jornada
5→4 (6→5 quando a lista é vazia). Lista vazia acrescenta um GET ao cadastro
em cada cenário. Com `--unidade`,
o caminho mantém trabalho e árvore frescos para conferência. Lista truncada, ausência de
ação, outros redirecionamentos e telas não reconhecidas são recusados com
erro tipado, **sem afirmar lista vazia**.

## Escrita

A prévia de `processo comentar` exige lista reconhecida ou 302 verificado de
`comentario_listar` para `comentario_cadastrar` com a mesma identidade do
processo (processo ainda sem comentários), link único assinado de
`comentario_cadastrar` e formulário de cadastro publicado. O modo
`--confirmar` é habilitado após validação em treinamento (05/12/2026) e faz
no máximo um POST observado, sem retry. A resposta aceita é 302 para
`comentario_listar` com `id_comentario`; isso sozinho **não comprova efeito**.
A reconciliação exige nova leitura da lista com uma única ocorrência
do id aceito **e texto igual byte a byte ao pedido**.
Resposta 5xx, falha de transporte após POST, ausência de id ou impossibilidade
de releitura resultam em **escrita não confirmada (saída 1)**, sem repetir escrita.

## Subcódigos desta fatia

| Erro (stderr) | Fato |
| --- | --- |
| `ErroLinkDosComentarios::Barra(ErroBarraDoProcesso::BarraDoProcessoForaDaFormaObservada)` | barra do processo fora da forma observada |
| `ErroLinkDosComentarios::Barra(ErroBarraDoProcesso::BarrasDoProcessoRepetidasNaArvore)` | mais de uma barra no nó PROCESSO |
| `ErroLinkDosComentarios::LinksDosComentariosRepetidosNaBarra` | links de comentários repetidos |
| `ErroLinkDosComentarios::EnderecoDosComentariosNaoReconhecido` | link fora do formato assinado observado |
| `ErroLinkDosComentarios::EnderecoDeOutroProcesso` | identidade do processo no link divergente |
| `ErroComentarios::HtmlDosComentariosNaoInterpretado` | HTML ou atributo inválido |
| `ErroComentarios::TelaDeComentariosNaoReconhecida` | nem lista nem cadastro publicado |
| `ErroComentarios::FormulariosDeComentariosRepetidos` | formulário repetido |
| `ErroComentarios::VisaoNaoPublicada` | P/T ausente ou inválida |
| `ErroComentarios::TabelaDeComentariosAusente` | tabela não publicada |
| `ErroComentarios::TabelasDeComentariosRepetidas` | tabela duplicada |
| `ErroComentarios::LegendaDosComentariosInvalida` | total ou faixa ilegível |
| `ErroComentarios::CabecalhoDosComentariosInvalido` | colunas essenciais não identificadas |
| `ErroComentarios::LinhaDoComentarioInvalida` | linha fora da estrutura |
| `TextoDoComentarioNaoPublicado` | falta a linha de texto 4.x |
| `ErroComentarios::IdDoComentarioRepetido` | ID repetido |
| `ErroComentarios::ListaIncompleta` | total ou faixa diverge do número de linhas |
| `VisualizacaoTodosNaoOferecida` | `--todos` sem alternância `P→T` publicada |
| `PaginaSolicitadaNaoOferecida` | `--pagina N` fora das páginas publicadas |
| `FalhaDaConferencia::IdDoAceiteAusente` | id do 302 ausente |
| `ComentarioNaoVisivelNaReleitura` | id aceito não visto |
| `FalhaDaConferencia::ComentarioNovoRepetido` | mais de uma ocorrência |
| `FalhaDaConferencia::TextoDiferenteDoPedido` | texto não corresponde |

## Estado e gates

Leitura (`P`, `--todos`, `--pagina`, `--todas`) e escrita (`processo comentar`) validadas ao vivo em treinamento (`pen1`..`pen4`, `ufrj`, `go`; `unb` inacessível `NOT_RUN`), com bancada sintética em [tests/aies_comentarios_cli.rs](../../tests/aies_comentarios_cli.rs) e [relatório live](../../docs/validacao-live/2026-12-13-avanco-comentarios-exportar-estatisticas-prod.md).
