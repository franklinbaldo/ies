---
type: CommandContract
title: Consultar unidades de destino na lupa do SEI
operation: unidade.listar_destinos
command: ies unidade listar-destinos [--para envio|bloco] [--orgao NOME] [--sigla TEXTO] [--descricao TEXTO] [--pagina N | --todas]
effect: read
implementation: full
---

# Consultar unidades de destino na lupa do SEI

Use `ies unidade listar-destinos --sigla TERMO` para procurar as
unidades que o SEI oferece como destino. Por padrão, a CLI abre a
lupa pelo cadastro de grupos de envio. Use `--para bloco` para abrir
a lupa pelo cadastro de blocos de assinatura.

Use `--orgao NOME` com um nome publicado na lupa. Use `--descricao`
e `--sigla` para filtrar os respectivos campos. A primeira página
é 1. Com `--todas` (incompatível com `--pagina`), a CLI inicia na
página 1 e percorre todas as páginas em sequência via POST de navegação,
conferindo estabilidade de `total`/`paginas`, unicidade de IDs e contagem
final igual ao `total`, omitindo a chave `pagina` no JSON. A resposta JSON
inclui `total`, `paginas`, `orgaos`, `itens` (IDs como texto), `requisicoes`
e `origem` (além de `pagina` quando sem `--todas`). Uma busca vazia retorna
zero quando o SEI publica a mensagem de ausência de resultados.

Sem o link no índice, a CLI abre quatro telas por GET. Com a oferta
indexada para a mesma sessão e unidade, faz só o GET da lupa e confere o
escopo do formulário. Se a resposta já contém a página e os filtros
pedidos, retorna essa lista. Caso contrário, envia um POST de pesquisa.
O SEI pode lembrar a página ou os filtros na sessão. Para atualizar o
snapshot integral do envio usado por consultas locais, execute
`ies unidade listar --atualizar` conforme o
[contrato do índice local](unidade-listar.md).

A [cassette da UnB](../../cassettes/unb/unidade-listar-destinos-unb--fc00b97f5488.md)
registra a consulta sem filtro, o filtro por sigla, o zero explícito
e a abertura pelo bloco. A bancada confirma os filtros, a segunda página
e `--todas` com dados sintéticos ([`lupa_go.rs`](../../tests/aies_grupo_envio_criar_cli/lupa_go.rs)).
Validado ao vivo com `--para envio` e `--para bloco` (`--todas`) em `pen1..pen4`,
`ufrj` e `go` (4 páginas, 171/172 unidades em `--sigla GER`); `unb` `NOT_RUN`
([relatório 13/12/2026](../../docs/validacao-live/2026-12-13-avanco-busca-destinos-duplicar-prod.md)).
