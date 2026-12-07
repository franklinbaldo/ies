---
type: CommandContract
title: Juntar documentos externos ao processo
operation: processo.juntar
command: ies processo juntar NUP --arquivo PDF --tipo TIPO
effect: write
implementation: partial
---

# Juntar documentos externos

```sh
ies processo juntar NUP --arquivo peticao.pdf --arquivo anexo.pdf --tipo Anexo
```

A prévia consulta a oferta do cadastro para todos os PDFs. Com
`--confirmar`, a CLI envia cada arquivo, cadastra um documento externo
e confere o número SEI em uma nova abertura do processo. Se um cadastro
ficar incerto, o lote para e reporta o que já foi comprovado.

A implementação cobre PDFs nato-digitais com acesso público e usa
a data devolvida pelo SEI no recibo. Acesso restrito, digitalização e
tipos de arquivo diferentes seguem pendentes.

[Contrato do cadastro externo](documento-incluir-externo.md)
