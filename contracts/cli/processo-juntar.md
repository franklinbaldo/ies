---
type: CommandContract
title: Juntar documentos externos ao processo
operation: processo.juntar
command: ies processo juntar NUP --arquivo PDF --tipo TIPO [--acesso publico|restrito] [--hipotese-legal ID#NOME]
effect: write
implementation: partial
---

# Juntar documentos externos

```sh
ies processo juntar NUP --arquivo peticao.pdf --arquivo anexo.pdf --tipo Anexo
ies processo juntar NUP --arquivo peticao.pdf --tipo Anexo --acesso restrito --hipotese-legal "ID#NOME" --confirmar
```

A prévia consulta a oferta do cadastro para todos os PDFs (e valida
`--hipotese-legal` sem `--acesso restrito` antes de abrir sessão). Com
`--confirmar`, a CLI envia cada arquivo, resolve a hipótese legal no
cadastro quando `--acesso restrito`, cadastra um documento externo e
confere o número SEI em uma nova abertura do processo. Se um cadastro
ficar incerto, o lote para e reporta o que já foi comprovado.

A implementação cobre PDFs nato-digitais com acesso público ou restrito
(mediante `--hipotese-legal ID#NOME`) e usa a data devolvida pelo SEI
no recibo. Digitalização e tipos de arquivo diferentes seguem pendentes.

[Contrato do cadastro externo](documento-incluir-externo.md)
