---
type: SEIObservation
title: Número próprio e nome na árvore na pesquisa documental do PEN3
description: Duas consultas pareadas com POSTs e HTMLs integrais de treinamento
---

# Número próprio e nome na árvore no PEN3

Em 7 de dezembro de 2026, o navegador executou duas consultas de
documentos gerados no PEN3 5.0.4. O texto `2` e as demais opções
permaneceram iguais. A consulta mudou apenas o campo que recebeu
o valor.

| Campo preenchido | Resultado observado |
| --- | --- |
| Número próprio, `txtNumeroDocumentoPesquisa` | Dois documentos em processos distintos, faixa 1–2 |
| Nome na árvore, `txtNomeArvoreDocumentoPesquisa` | Aviso explícito de nenhum resultado |

Nenhuma das duas buscas ofereceu uma segunda página. A CLI Windows
de `0a63ca5e` confirmou as respostas em treinamento. O replay
offline leu os HTMLs integrais via TLS local e comparou o campo
enviado. Os POSTs da CLI omitem controles vazios e os padrões
inativos dessa consulta.
[Build Windows](https://github.com/franklinbaldo/ies/actions/runs/47718775052) ·
[Binário do replay](https://github.com/franklinbaldo/ies/actions/runs/47751992421)

Os oráculos preservam os POSTs e usam identificadores sintéticos
para as linhas observadas. Os testes com a CLI e o anti-IES
conferem os dois resultados no mesmo SQLite e a recusa da
combinação ainda sem observação.
[POSTs](../../tests/aies_documento_buscar_cli/documental_paginada/pen3_identificadores.rs) ·
[Testes](../../tests/aies_documento_buscar_cli/documental_paginada/identificadores.rs)

A cassette privada reúne o Controle, os formulários e os corpos
HTTP originais em ISO-8859-1. SHA-256 do pacote
`18ea79a6b0846152ac62155199061b7a54baf8697a18d16b871ed802809edc5b`.

## Um documento externo pelo nome na árvore

A busca por `--nome-na-arvore teste --tipo-documental externos`
produziu um HTTP 302 para `procedimento_trabalhar`, com o documento
e o processo no destino. O corpo da resposta estava vazio. A CLI
de `0a63ca5e` retornou `documento_unico` em três requisições e
confirmou as mesmas identidades da resposta original. A captura
e a verificação são de treinamento. A bancada reproduz o mesmo
302 e guarda os dois IDs lexicais do destino. O caso vale para a
busca inicial pelo nome observado em externos. Os testes da CLI
conferem `documento_unico` e a recusa de página 2 sem seguir o
redirecionamento. Os testes usam IDs sintéticos.
[POST e destino saneados](../../tests/aies_documento_buscar_cli/documental_paginada/pen3_externo_unico.rs) ·
[Testes de replay](../../tests/aies_documento_buscar_cli/documental_paginada/externo_unico.rs)

A gravação complementar permanece privada. SHA-256
`10c4a1accb59eab33ef2343f9db99bd573f515cfa56d4475e57aba1dd75fadd2`.
