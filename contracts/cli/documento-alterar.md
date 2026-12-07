---
type: CommandContract
title: Alterar a descrição de um documento
operation: documento.alterar
command: ies documento --processo NUP alterar NUMERO --descricao TEXTO [--confirmar]
effect: write
implementation: partial
---

# Alterar a descrição de um documento

```sh
ies --json documento --processo NUP alterar NUMERO --descricao "Nova descrição"
ies --json documento --processo NUP alterar NUMERO --descricao "Nova descrição" --confirmar
```

A prévia mostra a descrição que o documento interno tem e o valor pedido.
Para limpar a descrição, passe `--descricao ""`. Se a descrição já
corresponder ao pedido, a CLI retorna `sem_alteracao`.

A confirmação em treinamento envia o formulário publicado para o mesmo
documento e processo, preserva os outros controles e relê o cadastro.
A CLI confirma a nova descrição e compara tipo, acesso, nome na árvore
e observações com os valores anteriores.

O [replay de Goiás](../../cassettes/go/documento-escritas-go--16f83179ecaa.md)
cobre a oferta, o retorno `302` e o cadastro relido. O corpo do POST
original está ausente. Ensaio da CLI em treinamento `NOT_RUN`.
