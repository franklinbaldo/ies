---
type: Contract
title: Duplicação seletiva de processo
description: Prévia experimental de duplicação de um documento pelo número SEI
---

# processo duplicar

`ies processo duplicar NUP --documento NUMERO` abre a origem e o link assinado de duplicação publicado pelo SEI. Lê a tabela `tblDocumentos`, resolve um único número SEI lexical e publica a seleção. Não envia o POST criador. A confirmação, anti-IES e E2E estão pendentes nesta PR; não contar a escrita como implementada.

Referência: [card PEN1](../../cassettes/pen1/processo-duplicar-pen1--edfdba8a1991.md) e teste `test_processo_duplicar_010.py` do Todos fixado na [#1107](https://github.com/franklinbaldo/ies/issues/1107). A prova original é distinta da fixture sintética. Não afirmar equivalência do documento copiado por nome e quantidade, quando dois documentos da origem têm o mesmo nome.
