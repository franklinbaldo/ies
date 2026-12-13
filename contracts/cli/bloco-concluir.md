---
type: CommandContract
title: Concluir bloco
description: Prévia e confirmação da conclusão individual de bloco gerado ou retornado
operation: bloco.concluir
command: ies bloco concluir BLOCO [--tipo assinatura|interno|reuniao] [--confirmar]
effect: write
implementation: implemented
---

# ies bloco concluir BLOCO [--tipo assinatura|interno|reuniao] [--confirmar]

Suportado no SEI real (ação inline `acaoConcluir` para `bloco_concluir` em `frmBlocoLista` para blocos de `assinatura`, `interno` ou `reuniao`, com padrão `assinatura`) e na bancada sintética `https://sei.test/sei`. Identidade lexical. Lê a lista do tipo informado; exige estado Gerado ou Retornado, link de detalhe concordante e oferta individual única na mesma linha. No SEI real preserva o filtro ativo e, quando o filtro é ampliado para incluir `Concluído` na releitura, restaura o filtro padrão de quatro estados em seguida.

A CLI usa a oferta da lista quando a página recém-lida confirma a sessão e a
unidade. Se precisar reencontrar a oferta, consulta o Controle. Com o link no
índice, a prévia faz um GET e a confirmação com filtro faz quatro requisições.
Sem índice, esses caminhos fazem duas e seis requisições.

JSON: unidade, bloco, alterado (false na prévia, true somente após
confirmação positiva; estado Concluído após releitura). Saída 1 sem
recibo em caso de erro, inclusive efeito incerto após POST.

A projeção de estados incide apenas sobre página sintética integral.
Na hipótese sintética R525, Retornado exige todos os vínculos próprios
retornados e cobertura dos destinos; a conclusão preserva flags e vínculos.
Retorno parcial é recusado. O replay UnB não comprova essa transição.
O efeito persistente do filtro além da resposta não foi demonstrado.

Fonte: [card UnB](../../cassettes/unb/bloco-concluir-unb--2b056fc99dad.md),
HTML Todos `tests/paginas_reais/blocos_da_unidade2.html` (blob a283bc86)
e `menu_blocos.html` (8c1195a4). A função individual altera campo
singular e action antes de submit. O replay da UnB lê o mesmo bloco de
assinatura como Gerado antes da conclusão e como Concluído depois, no
filtro que inclui esse estado. A gravação preserva a resposta 302. O
corpo do POST original está ausente e a submissão da CLI continua na
bancada. [Replay da UnB](../../src/bloco/acervo/conclusao.rs)
