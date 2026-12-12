---
type: CommandContract
title: Juntar documentos externos ao processo
operation: processo.juntar
command: ies processo juntar NUP --arquivo PDF --tipo TIPO [--acesso publico|restrito] [--hipotese-legal ID#NOME] [--confirmar]
effect: write
implementation: partial
---

# Juntar documentos externos

```sh
ies processo juntar NUP --arquivo peticao.pdf --arquivo anexo.pdf --tipo Anexo
ies processo juntar NUP --arquivo anexo.pdf --tipo Anexo --acesso restrito --hipotese-legal "4#Informação Pessoal (Art. 31 da Lei nº 12.527/2011)"
```

A prévia consulta a oferta do cadastro para todos os PDFs. Com
`--confirmar`, a CLI envia cada arquivo, cadastra um documento externo
e confere o número SEI em uma nova abertura do processo. Se um cadastro
ficar incerto, o lote para e reporta o que já foi comprovado.

A implementação cobre PDFs nato-digitais com acesso `publico` e
`restrito` (mediante `--hipotese-legal ID#NOME` conferida no AJAX
`hipotese_legal_select_nome_base_legal`) e usa a data devolvida pelo
SEI no recibo. O nível `restrito` foi validado ao vivo em 12/12/2026
nas seis instalações alcançáveis de treinamento (`pen1`, `pen2`, `pen3`,
`pen4`, `ufrj`, `go`; `unb` `NOT_RUN` por timeout externo) e liberado em
produção ([relatório](../../docs/validacao-live/2026-12-12-avanco-treinamento-capacidades.md)).
Digitalização e outros formatos de arquivo seguem pendentes.

[Contrato do cadastro externo](documento-incluir-externo.md)
