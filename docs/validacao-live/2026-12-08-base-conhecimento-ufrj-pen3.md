---
type: SEIObservation
title: Pesquisa e leitura da Base de Conhecimento na UFRJ e no PEN3
description: Formulário, busca com resultado, busca vazia e abertura de artigo em treinamento
---

# Base de Conhecimento na UFRJ e no PEN3

Em 8 de dezembro de 2026, o Controle da UFRJ 4.1.5, na unidade FCC,
e o do PEN3 5.0.4, na unidade TESTE, publicaram o link
`base_conhecimento_pesquisar`. O Controle de Goiás 5.0.3, na unidade
CGE/GETEC-18153, não publicou o link.

O formulário `frmPesquisaBaseConhecimento` enviou um POST de consulta
para a ação publicada. O corpo continha `hdnInfraTipoPagina=1`,
`q`, `partialfields=` e `hdnInicio=0`, nessa ordem.

| Instalação | Consulta | Abertura do artigo |
| --- | --- | --- |
| UFRJ | HTTP 200, seis linhas e cinco IDs distintos | GET pelo link de uma linha, HTTP 200. O HTML declara ISO-8859-1 no `meta`. |
| PEN3 | HTTP 200, aviso “Nenhum resultado encontrado” | GET publicado em **Minha Base**, HTTP 200. |

Os arquivos brutos ficam privados. Os SHA-256 dos manifestos são
`4ca9554223cc32754b3aa39637a8774868623c8a3e0a024cc87e1d4563cbe76c` (UFRJ)
e `156fa7bba200f8bf5fc30a7716e7876d2c038f8455643142a89308a60316eb2a` (PEN3).

Para executar o replay privado, aponte `IES_CAPTURAS_BASE_CONHECIMENTO`
para o diretório que contém `2026-12-08-ufrj-base-conhecimento` e
`2026-12-08-pen3-base-conhecimento`.

```sh
cargo test --locked --bin ies replay_base_conhecimento_ufrj_e_pen3 -- --ignored
```

[Issue #344](https://github.com/franklinbaldo/ies/issues/344) ·
[Manual do PEN](https://manuais.processoeletronico.gov.br/pt-br/latest/SEI/Acompanhando_e_recuperando_informacoes_de_processos.html#consultando-a-base-de-conhecimento)
