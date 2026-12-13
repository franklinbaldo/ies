---
type: CommandContract
title: Excluir bloco vazio
description: Prévia e exclusão singular confirmada de bloco vazio
operation: bloco.excluir
command: ies bloco excluir BLOCO [--tipo assinatura|interno|reuniao] [--confirmar]
effect: write
implementation: implemented
---

# ies bloco excluir BLOCO [--tipo assinatura|interno|reuniao] [--confirmar]

Suportado no SEI real (ação inline `acaoExcluir` para `bloco_excluir` em `frmBlocoLista` para blocos de `assinatura`, `interno` ou `reuniao`, com padrão `assinatura`) e na bancada sintética `https://sei.test/sei`. Identidade lexical, estado Gerado, oferta singular na linha e detalhe vazio observado. Sem confirmar, somente leituras. Com confirmação, um POST singular sem seguir Location nem repetir a escrita; confere ausência inclusive com `Concluído` habilitado e restaura o filtro padrão de quatro estados no SEI real.
JSON: unidade, bloco (fotografia anterior), excluido. Falha não implica
ausência de efeito. Cadastro e destinos do alvo são retirados; identidade
não reutilizada. Não exclui bloco com documentos ou vínculos receptores.

A CLI reutiliza a oferta da lista quando a resposta confirma o escopo da
sessão e da unidade. Se precisar reencontrar a oferta, consulta o Controle.
Com a oferta no índice, a prévia faz duas requisições e a confirmação faz
cinco. Sem índice, esses caminhos fazem três e sete requisições.

Hipótese sintética, não replay da ação PEN3. #876.
