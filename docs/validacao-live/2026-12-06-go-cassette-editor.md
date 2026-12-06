---
type: SEIObservation
title: Cassette do salvamento no CKEditor 5 de Goiás
description: Captura privada do POST, aceite e releitura da versão 5 no SEI de treinamento
---

# Cassette do CKEditor 5 em Goiás

Em 6 de dezembro de 2026, uma sessão manual em Goiás 5.0.3, na unidade
CGE/GETEC-18153, retomou a [minuta anterior](2026-12-06-go-editor-exportacao.md),
documento `8447744`, versão 4. O navegador executou um salvamento de conteúdo.
A sessão de treinamento confirmou a versão 5 por duas leituras independentes.

| Etapa | Resultado observado |
| --- | --- |
| Montagem anterior | Versão 4 e seção principal `txaEditor_478`; sem indicação de assinatura |
| Envio | Um POST `controlador_rest.php`, ação `editor_salvar_conteudo`, MIME `application/json` |
| Corpo | `versao` numérica 4, `ignorarNovaVersao: "N"`, oito itens em `secoesConteudo` e `comentarios` com lista vazia e `hashPosicoes: null` |
| Aceite | HTTP 200, `versao` numérica 5, `comentariosAtualizados: false` e `hashPosicoes: null` |
| Releitura do documento | HTTP 200, mesmo documento, versão 5, marcadores antigo e novo presentes, sem indicação de assinatura |
| Nova montagem | Versão 5, as mesmas oito raízes e o mesmo identificador da seção principal |

A seção principal e a seção de endereçamento/assunto voltaram idênticas ao
HTML enviado. Seis seções divergiram mesmo após normalizar as quebras de
linha: quatro marcadas como somente leitura, a data e o rodapé. A data e
o rodapé ficaram iguais ao decodificar as entidades HTML. O ensaio
confirma o salvamento no navegador. O replay privado testa a comparação
estrita do [IES](../../src/documento_salvar_cli/nativo_releitura.rs).

A cassette privada `editor-v4-v5.json` contém o corpo original do POST, a
resposta JSON, o `initialData` relido e a comparação de cada seção. As
informações de sessão e os valores dos parâmetros da URL ficaram fora do
arquivo. SHA-256 da cassette:
`be891cfc89bcadb7d0bd37b625454da28d12b769f7ef90682cd70a2e939866f1`.

## Replay privado da releitura

Em uma máquina autorizada com a cassette privada, configure
`IES_CASSETTE_EDITOR_GO` com o caminho do arquivo e execute:

```sh
cargo test --locked --bin ies replay_editor_go_privado_confere_prova_parcial -- --ignored
```

O teste usa o corpo do POST para projetar o conteúdo esperado e a montagem
relida para projetar a resposta. O teste espera que o leitor real do IES
classifique o resultado como prova parcial. A cassette não contém o HTML bruto anterior à edição.
O teste verifica a comparação pós-POST, sem reexecutar o salvamento nem
reconstruir o estado anterior do documento.

O replay privado passou no Windows com a cassette original e retornou
`PrincipalComprovada` para a versão 5. A regressão sintética também passou.
O [build Windows](https://github.com/franklinbaldo/ies/actions/runs/47674633224)
compilou os testes da [PR #980](https://github.com/franklinbaldo/ies/pull/980).
A execução com a cassette ocorreu localmente, com o JSON fora do CI.
