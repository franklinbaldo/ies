---
type: SEIObservation
title: Descrição e observação na pesquisa documental de Goiás e do PEN3
description: POSTs e respostas integrais, ensaios da CLI e reprodução no anti-IES
---

# Pesquisa documental por descrição e observação

O navegador gravou os POSTs e os corpos integrais das respostas do
SEI de treinamento em 7 de dezembro de 2026. As gravações mantêm o
charset `ISO-8859-1`. Os oráculos versionados preservam filtros,
contagens, faixas e vínculos entre documentos e processos com
identificadores sintéticos.

| Instalação e critérios | Resultado observado |
| --- | --- |
| Goiás, gerados, data de geração de 01/01 a 07/12/2026, 62 órgãos padrão, descrição `teste` | 68 declarados. Faixa 1–10 com quatro documentos em três processos e seis linhas ausentes. Faixa 11–20 sem linhas de documentos. |
| Goiás, mesma busca com observação `teste` | Zero explícito |
| Goiás, gerados, mesmo intervalo, restrição à CGE e texto `oficio` | 60 declarados. A primeira página contém dez documentos. Acrescentar descrição `teste` ou observação `teste`, em consultas separadas, devolve zero explícito. |
| PEN3 5.0.4, gerados, descrição `teste` | Quatro documentos em quatro processos, na faixa 1–4 |
| PEN3 5.0.4, gerados, observação `teste` | Zero explícito |
| PEN3 5.0.4, gerados, descrição e observação `teste` | Zero explícito |

Na segunda página de Goiás, o POST preserva `txtDescricaoPesquisa`
e os 62 órgãos, omite o botão de envio e altera `hdnInicio` para
`10`. A barra da resposta mantém o total 68. A lista informa dez
linhas ausentes nessa faixa.
[Oráculo de Goiás](../../tests/aies_documento_buscar_cli/documental_paginada/goias_texto.rs) ·
[Oráculo do PEN3](../../tests/aies_documento_buscar_cli/documental_paginada/pen3_texto.rs)

A CLI Windows confirmou os resultados em treinamento. A CLI usada
em Goiás veio do build `ec0152ac`, com o mesmo leitor da busca
documental de `main`. O PEN3 usou o build `0a63ca5e`. O replay
offline leu as respostas originais de 11 cenários via TLS local e
conferiu os filtros ativos enviados. A CLI omite controles vazios,
os papéis padrão sem contato e, no PEN3, o tipo de data padrão
sem intervalo.
[Build de Goiás](https://github.com/franklinbaldo/ies/actions/runs/47752419571) ·
[Build do PEN3](https://github.com/franklinbaldo/ies/actions/runs/47718775052) ·
[Binário do replay](https://github.com/franklinbaldo/ies/actions/runs/47751992421)

O anti-IES guarda descrição e observação em campos distintos da
chave SQLite. Isso vale também para documentos gerados em Goiás
com data de geração e grupo de órgãos. Os testes com a CLI
conferem a página seguinte, o zero registrado e a recusa quando
a combinação enviada não tem observação.
[Testes da CLI e do anti-IES](../../tests/aies_documento_buscar_cli/documental_paginada/textos.rs) ·
[PR #1027](https://github.com/franklinbaldo/ies/pull/1027)

| Pacote privado | Respostas integrais | SHA-256 |
| --- | ---: | --- |
| Goiás | 16 | `e0344d75e4bb0c8de1e49f16932eceea4d961f075ee007fa9098f77910e5a6f0` |
| PEN3 | 11 | `3f797bac31496098c316f246b2321534b08477df9f0f92c98fe6eaa4c867bd59` |
