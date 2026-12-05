---
type: CommandContract
operation: processo.comentarios
implementation: partial
title: Leitura e escrita de comentários em processos
description: Contrato da operação processo comentarios e processo comentar com leitura da tabela e reconciliação da escrita
---

# Comentários do processo (#257)

`ies processo comentarios NUP --json` está conectado à leitura Web:
abre a árvore pela identidade do processo, exige o link `comentario_listar`
publicado na barra, faz um GET e só declara `lista_completa=true` quando a
tabela e o total foram integralmente conferidos. A ausência de link não vira
lista vazia. `ies processo comentar NUP --texto T` tem **prévia de leitura**:
abre o link `Novo` servido pela lista (ou segue o 302 validado de lista vazia para
`comentario_cadastrar`), confere o formulário `frmComentarioCadastro` e os controles de descrição e
cadastro sem realizar POST. `--confirmar` envia um único POST (aprovado para uso em produção após o
[ensaio de 05/12/2026](../../docs/validacao-live/2026-12-05-promocao-escritas-treinamento.md)),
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

A leitura abre o processo por um caminho autorizado já observado,
segue exclusivamente o link publicado na árvore conferida, sem reconstruir
assinaturas, e projeta id, data/hora, unidade, usuário e texto; protocolo
e tipo apenas quando publicados. O leitor estrutural:
- recusa lista sem tabela, cabeçalho, legenda ou visão identificável;
- recusa ids duplicados, texto sem linha correspondente, divergências
  entre total da legenda e número de linhas (inclusive paginação);
- distingue formulário de cadastro vazio (via 302 validado para `comentario_cadastrar`) de lista truncada;
- não transforma `null` ou tabela ausente em lista vazia.

Orçamento de leitura: abertura do processo pelo fluxo comum (a depender
do índice) e **um GET** `comentario_listar` quando a barra publica o link
(mais um GET validado ao cadastro quando responde `302` por lista vazia).
Lista truncada, ausência de ação, `302` fora de `comentario_cadastrar` e telas não
reconhecidas são recusadas com erro tipado, **sem afirmar lista vazia**.

## Escrita

A prévia implementada exige lista reconhecida com link único assinado de
`comentario_cadastrar` (ou `302` validado para `comentario_cadastrar` no mesmo processo) e formulário de
cadastro publicado. O fluxo de confirmação está liberado também em produção após o
[ensaio ao vivo de 05/12/2026](../../docs/validacao-live/2026-12-05-promocao-escritas-treinamento.md).
O modo `--confirmar` faz no máximo um POST observado, sem retry. A resposta aceita é 302 para `comentario_listar` com
`id_comentario`; isso sozinho **não comprova efeito**.
A reconciliação exige nova leitura completa com uma única ocorrência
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
| `ErroComentarios::LegendaDosComentariosInvalida` | total não legível |
| `ErroComentarios::CabecalhoDosComentariosInvalido` | colunas essenciais não identificadas |
| `ErroComentarios::LinhaDoComentarioInvalida` | linha fora da estrutura |
| `TextoDoComentarioNaoPublicado` | falta a linha de texto 4.x |
| `ErroComentarios::IdDoComentarioRepetido` | ID repetido |
| `ErroComentarios::ListaIncompleta` | total diferente do número de linhas |
| `FalhaDaConferencia::IdDoAceiteAusente` | id do 302 ausente |
| `ComentarioNaoVisivelNaReleitura` | id aceito não visto |
| `FalhaDaConferencia::ComentarioNovoRepetido` | mais de uma ocorrência |
| `FalhaDaConferencia::TextoDiferenteDoPedido` | texto não corresponde |

## Estado e gates

**Leitura Web (BDD-257-01) e prévia/confirmação local (BDD-257-02 sintético)**. O leitor offline
`src/processo_comentarios.rs` foi conectado em
`src/processo_comentarios_web.rs` / `src/processo_comentarios_cli.rs`,
com SQLite evolutivo v33 e projeção do anti-IES. Os testes de integração
`tests/aies_comentarios_cli.rs` exercitam CLI real ↔ HTTPS local ↔
anti-IES ↔ SQLite, incluindo recusa de foto desconhecida e página parcial.
São hipóteses **sintéticas** e não demonstram paridade independente com
respostas de cassette. A inspeção estrutural das cassettes UnB/GO soma 76
interações, SHA-1/SHA-256 conferidos; confronto semântico independente e
SEI live: **NOT_RUN**. O caso de lista vazia/redirecionamento permanece pendente. O BDD-257-03
possui regressão sintética de 503 durante a releitura após o POST,
com saída 1 e nenhuma repetição, e depende de gate verde no head final.
Não foi realizado teste live.
