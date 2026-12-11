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

Se o envio falhar antes de o POST ser chamado, a falha original é preservada
e a lista não é relida. Depois de uma tentativa de POST sem o aceite `302`
esperado, a CLI relê a lista uma vez. Se observar um único comentário novo,
informa o ID observado, mas não o atribui à tentativa nem confirma a escrita.
O recibo de sucesso exige o `302` aceito e a releitura com o ID, o texto e os
comentários anteriores conferidos. Confira a lista antes de repetir uma
tentativa sem recibo.

O replay de [Goiás](../../cassettes/go/comentarios-ciclo-go--76c984b41a29.md)
cobre a oferta vazia que leva ao cadastro, o formulário servido, o retorno
`302` e a releitura em visão documental. O corpo do POST original está ausente.
A bancada projeta os comentários pelo número do documento, a partir de uma
fotografia completa. Ensaio da CLI em treinamento `NOT_RUN`.
