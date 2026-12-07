---
type: CommandContract
title: Liberar assinatura externa de um documento
operation: documento.liberar_assinatura_externa
command: ies documento --processo NUP liberar-assinatura-externa DOC --usuario EMAIL --dias DIAS
effect: write
implementation: partial
---

# Liberar assinatura externa de um documento

Informe o e-mail cadastrado do usuário externo e a validade entre 1 e 9999 dias.
A CLI consulta o usuário e o remetente oferecidos pelo SEI no documento.
Se a tela oferecer múltiplos remetentes sem uma seleção, use `--de` com o rótulo exibido.

```sh
ies documento --processo NUP liberar-assinatura-externa DOC \
  --usuario externo@example.invalid --dias 15
```

Para confirmar em ambiente de treinamento ou na bancada, repita com `--confirmar`.
A CLI usa a senha do arquivo privado da sessão, envia um POST e relê a lista do
documento. O resultado `liberado` depende de uma linha ativa com a identidade
do aceite e o e-mail solicitado. Com `--json`, `id_liberacao` contém essa
identidade. Em caso de resultado incerto, consulte a lista antes de repetir.

O comando concede assinatura apenas para o documento indicado. A gravação da
UFRJ preserva a oferta, o aceite e as duas leituras da linha, com os corpos dos
POSTs omitidos. O ensaio da CLI em treinamento está pendente.
[Cassette da UFRJ](../../cassettes/ufrj/documento-assinatura-externa-ufrj--7e09a1815b35.md)
