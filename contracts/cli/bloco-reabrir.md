---
type: CommandContract
title: Reabrir bloco de assinatura
description: Prévia e confirmação da reabertura individual de bloco concluído
operation: bloco.reabrir
command: ies bloco reabrir BLOCO [--confirmar]
effect: write
implementation: partial
---

# ies bloco reabrir BLOCO [--confirmar]

Opera no SEI real (validado em treinamento e liberado em produção) e na bancada
sintética. Identidade lexical. Consulta a lista padrão; se o alvo estiver
oculto, consulta filtro inclusivo por POST de sessão, sem restaurar. A prévia
pode consultar filtro, mas não altera o bloco. Exige estado `Concluído` e
oferta singular na própria linha (`bloco_reabrir` no SEI real ou oferta
sintética).

Com --confirmar, executa um GET mutador da oferta observada, sem retry nem
seguir Location. O 302 não é recibo: relê a lista padrão (ou o filtro completo
para evitar falso negativo de estado na sessão), conferindo mesma unidade,
identidade, descrição, estado `Gerado` e link de detalhe concordantes.

JSON: `unidade`, `bloco`, `alterado`, `filtro_consultado`. `alterado` true
somente após releitura positiva; erro após envio não exclui efeito.

[Cassette da UnB](../../cassettes/unb/bloco-concluir-unb--2b056fc99dad.md) ·
[Replay da UnB](../../src/bloco/acervo/conclusao.rs) ·
[Validação ao vivo](../../docs/validacao-live/2026-12-12-avanco-blocos-documentos.md)
