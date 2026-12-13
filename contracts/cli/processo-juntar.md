---
type: CommandContract
title: Juntar documentos externos ao processo
operation: processo.juntar
command: ies processo juntar NUP --arquivo ARQUIVO --tipo TIPO [--formato nato-digital|digitalizado] [--tipo-conferencia CONFERENCIA] [--data DD/MM/AAAA] [--numero-documento NUMERO] [--nome-na-arvore TEXTO] [--observacao TEXTO] [--acesso publico|restrito] [--hipotese-legal ID#NOME] [--confirmar]
effect: write
implementation: partial
---

# Juntar documentos externos

```sh
ies processo juntar NUP --arquivo nota.html --arquivo anexo.pdf --tipo Anexo
ies processo juntar NUP --arquivo termo.txt --tipo Anexo --formato digitalizado --tipo-conferencia "Cópia simples" --confirmar
ies processo juntar NUP --arquivo anexo.pdf --tipo Anexo --acesso restrito --hipotese-legal "4#Informação Pessoal (Art. 31 da Lei nº 12.527/2011)"
```

A prévia consulta a oferta do cadastro e a extensão em `arrExt` para todos os arquivos. Com
`--confirmar`, a CLI envia cada arquivo, cadastra um documento externo
e confere o número SEI em uma nova abertura do processo. Se um cadastro
ficar incerto, o lote para e reporta o que já foi comprovado.

A implementação cobre arquivos externos permitidos na tela (`pdf`, `html`, `txt`, imagens, planilhas e demais formatos publicados em `arrExt`), formato `nato-digital` e `digitalizado` (com `--tipo-conferencia` resolvido por ID ou rótulo exato em `selTipoConferencia`), metadados opcionais (`--data`, `--numero-documento`, `--nome-na-arvore`, `--observacao`) e acesso `publico` ou `restrito` (`--hipotese-legal ID#NOME` conferida no AJAX `hipotese_legal_select_nome_base_legal`). Sem `--data`, usa a data devolvida pelo SEI no recibo. Validado ao vivo em 12/12/2026 (`pen1`, `ufrj`, `go` com `--confirmar`; `pen2..pen4` em prévia) e liberado em produção ([relatório](../../docs/validacao-live/2026-12-12-avanco-treinamento-prod.md)).

[Contrato do cadastro externo](documento-incluir-externo.md)
