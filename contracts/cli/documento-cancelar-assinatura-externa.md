---
type: CommandContract
title: Cancelar uma liberação de assinatura externa
operation: documento.cancelar_assinatura_externa
command: ies documento cancelar-assinatura-externa DOC --acesso ID --motivo TEXTO [--confirmar]
effect: write
implementation: complete
---

# Cancelar uma liberação de assinatura externa

Use o ID publicado por `ies documento assinaturas-externas DOC`.
Informe o motivo com `--motivo`. A prévia confere a liberação ativa
e abre o formulário de cancelamento.

Com `--confirmar`, envia
o formulário uma vez. A CLI relê a lista pelo link da árvore e só
confirma o cancelamento quando a mesma linha apresenta a data de
cancelamento, a ação desaparece e as demais liberações permanecem
iguais. Se o resultado ficar incerto, consulte a lista antes de
tentar novamente.

A [cassette da UFRJ](../../cassettes/ufrj/documento-assinatura-externa-ufrj--7e09a1815b35.md)
preserva a oferta, o formulário, a resposta ao POST e a releitura.
Validado ao vivo em 2026-12-12 em `ufrj` e `go` com releitura independente
(`pen1..pen4` sem usuários externos cadastrados; `unb` `NOT_RUN`); uso em
produção liberado.
