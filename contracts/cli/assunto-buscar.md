---
type: CommandContract
title: Consultar sugestões de assunto no SEI
operation: assunto.buscar
command: ies assunto buscar TERMO [--unidade SIGLA] [--json]
effect: read
implementation: partial
---

# Consultar sugestões de assunto

Com uma sessão ativa, execute:

```sh
ies assunto buscar "orçamento" --json
```

O comando usa a sessão dos arquivos de [login](sessao-login.md) e confere
`--unidade` se você informar essa opção. Se houver uma oferta de autocomplete
para a instalação, sessão, unidade e ação, a CLI usa essa oferta. Caso
precise descobrir o autocomplete, a CLI abre a pesquisa pelo link publicado.
O POST só consulta sugestões.

Quando a sessão expira e há credenciais configuradas, a CLI
[renova a sessão e refaz a consulta uma vez](sessao-login.md#relogin-único-nas-leituras).
A consulta usa o Controle recebido no login quando ele corresponde à nova sessão.
Com o relogin, `requisicoes` inclui a tentativa anterior e a autenticação, e
`relogin: true` indica que este comando fez o login. Sem credenciais,
execute `ies login` antes de repetir a consulta.

Em JSON, a resposta contém `unidade`, `requisicoes` e `sugestoes` na ordem
devolvida pelo SEI. Cada sugestão contém `id` como texto, `rotulo` e, quando
presente, `complemento`. Uma lista vazia indica que a sessão recebeu zero
sugestões para o termo. Em texto, cada sugestão ocupa uma linha.

O replay usa o formulário e a resposta XML originais da
[cassette de cadastro e busca do PEN3](../../cassettes/pen3/cadastro-busca-pen3--ed36615e4ba4.md).
O formulário permite derivar a consulta de ensaio. A captura registra a
resposta do autocomplete; o corpo do POST original fica fora da gravação.
