---
type: CommandContract
title: Comentar em um documento
operation: documento.comentar
command: ies documento --processo NUP comentar NUMERO --texto TEXTO [--confirmar]
effect: write
implementation: partial
---

# Comentar em um documento

```sh
ies --json documento --processo NUP comentar NUMERO --texto "Comentário"
ies --json documento --processo NUP comentar NUMERO --texto "Comentário" --confirmar
```

A prévia abre a lista de comentários do documento e confere o formulário do
mesmo processo e da mesma relação documental. A confirmação em origem de
treinamento envia um POST e relê a lista documental pelo link original. A CLI
confere a identidade do comentário, o texto e a preservação dos itens anteriores.
Se a conferência falhar, consulte a lista antes de tentar de novo.

O replay de [Goiás](../../cassettes/go/comentarios-ciclo-go--76c984b41a29.md)
cobre a oferta vazia que leva ao cadastro, o formulário servido, o retorno
`302` e a releitura em visão documental. O corpo do POST original está ausente.
A bancada projeta os comentários pelo número do documento, a partir de uma
fotografia completa. Ensaio da CLI em treinamento `NOT_RUN`.
