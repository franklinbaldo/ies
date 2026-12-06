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
Controle e lista padrão; se alvo oculto, consulta filtro inclusivo por POST
de sessão, sem restaurar. A prévia pode consultar filtro, mas não altera
o bloco. Exige estado Concluído e oferta singular na própria linha.

Com --confirmar, um GET mutador da oferta observada, sem retry nem seguir
Location. O 302 não é recibo: reler Controle e lista padrão, mesma unidade,
identidade e descrição, estado Gerado e link de detalhe concordantes.

JSON: unidade, bloco, alterado, filtro_consultado. Alterado true somente
após releitura positiva; erro após envio não exclui efeito.

Fonte: [card UnB](../../cassettes/unb/bloco-concluir-unb--2b056fc99dad.md).
Hipótese sintética, não replay do GET original nem paridade externa.
