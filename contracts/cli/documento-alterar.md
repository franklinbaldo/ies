---
type: CommandContract
title: Alterar a descrição de um documento
operation: documento.alterar
command: ies documento --processo NUP alterar NUMERO --descricao TEXTO [--confirmar]
effect: write
implementation: complete
---

# Alterar a descrição de um documento

```sh
ies --json documento --processo NUP alterar NUMERO --descricao "Nova descrição"
ies --json documento --processo NUP alterar NUMERO --descricao "Nova descrição" --confirmar
```

A prévia mostra a descrição que o documento interno tem e o valor pedido.
Para limpar a descrição, passe `--descricao ""`. Se a descrição já
corresponder ao pedido, a CLI retorna `sem_alteracao`.

A confirmação envia o formulário publicado para o mesmo
documento e processo, preserva os outros controles e relê o cadastro.
A CLI confirma a nova descrição e compara tipo, acesso, nome na árvore
e observações com os valores anteriores.

Na mesma sessão e unidade, a prévia pode guardar a URL assinada do
cadastro. Sem `--unidade`, a confirmação lê o formulário por essa URL,
confere o documento, o processo e a unidade numérica, envia um POST e
relê o cadastro. Se a oferta divergir, a CLI volta pela árvore antes de
enviar. Consulte as [contagens de requisições](../../docs/performance/matriz-requisicoes-documentos-edicao.md).

O [replay de Goiás](../../cassettes/go/documento-escritas-go--16f83179ecaa.md)
cobre a oferta, o retorno `302` e o cadastro relido. Validado ao vivo em
2026-12-12 em `pen1`, `pen2`, `pen3`, `pen4`, `ufrj` e `go` (`unb`
`NOT_RUN`); uso em produção liberado.
