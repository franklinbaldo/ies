---
type: CommandContract
title: Reabrir bloco de assinatura
description: Prévia e confirmação sintéticas da reabertura individual
operation: bloco.reabrir
command: ies bloco reabrir BLOCO [--confirmar]
effect: write
implementation: partial
---

# ies bloco reabrir BLOCO [--confirmar]

Somente na bancada `https://sei.test/sei`. Identidade lexical.
Consulta a lista padrão. Se o alvo estiver oculto, consulta filtro inclusivo por POST
de sessão, sem restaurar. A prévia pode consultar filtro, mas não altera
o bloco. Exige estado Concluído e oferta singular na própria linha.

Com --confirmar, um GET mutador da oferta observada, sem retry nem seguir
Location. O 302 não é recibo: reler a lista padrão, mesma unidade,
identidade e descrição, estado Gerado e link de detalhe concordantes.

A CLI usa a oferta da lista quando a página recém-lida confirma a sessão e
a unidade. Se precisar reencontrar a oferta, consulta o Controle. Com filtro
e link da lista no índice, a prévia faz duas requisições e a confirmação faz
quatro. Sem índice, esses caminhos fazem três e seis requisições.

Na hipótese sintética R525, após conclusão de um bloco integralmente retornado,
a reabertura reinicia as flags dos vínculos próprios na mesma transação,
preservando IDs, destinos e documentos. Retorno parcial é recusado.
Isso permite nova rodada de disponibilização, não comprovada pelo replay UnB.

JSON: unidade, bloco, alterado, filtro_consultado. Alterado true somente
após releitura positiva; erro após envio não exclui efeito.

O replay da UnB confere o link de reabertura publicado na linha do
bloco Concluído, a requisição GET correspondente e a releitura como
Gerado após o 302. A confirmação pela CLI em treinamento segue
`NOT_RUN`.
[Cassette da UnB](../../cassettes/unb/bloco-concluir-unb--2b056fc99dad.md) ·
[Replay da UnB](../../src/bloco/acervo/conclusao.rs)
