---
type: SEIObservation
title: Criação, edição, releitura e PDF da minuta em Goiás
description: Ensaio da CLI com referência nativa e confronto dos oito campos do editor
---

# Jornada documental em Goiás

Em 8 de dezembro de 2026, a CLI criou o despacho `8448780` no processo
descartável `202611867000128`, no SEI de treinamento de Goiás 5.0.3,
unidade CGE/GETEC-18153. A prévia e a confirmação usaram o build de
`86c40332`. A releitura da árvore confirmou uma criação.

O build `8d290c8d` encontrou a referência `SEI 8447744` na prévia.
Após uma confirmação, o editor apresentou a versão 2 com o marcador
`JORNADA-IES-GO-20261208` e a âncora `lnkSei8461706`.

| Verificação | Resultado |
| --- | --- |
| Histórico | `documento listar-versoes` confirmou as versões 1 e 2. |
| Versão anterior | `documento --versao 1 --sem-cache --saida` produziu a mesma foto da criação. |
| Versão nova | `documento --versao 2 --sem-cache` leu o marcador. A opção `--saida` recusou o HTML com uma URL assinada do vínculo. |
| PDF integral | O exportador baixou 90.689 bytes. A extração confirmou três páginas, o NUP, os dois números SEI e o marcador da edição. |

A CLI sinalizou `SecoesVizinhasNaoComprovadas`. As duas montagens
originais publicaram as mesmas oito seções. Na releitura das sete
vizinhas, quatro conservaram as quebras de linha originais e três
voltaram com as quebras já canônicas. As sete conferem quando a
comparação normaliza as quebras nos dois lados.

Para conferir as montagens no leitor, aponte `IES_EDITOR_GO_JORNADA`
para o diretório privado da captura e execute
`cargo test --locked --bin ies replay_editor_go_jornada -- --ignored`.

| Artefato privado | SHA-256 |
| --- | --- |
| Foto da versão 1 | `43b9a2505aace497bd9bb2f54f7b6a6a9e66051cc647a2b9b1b1531a6b3da47e` |
| Montagem do editor, versão 1 | `5ce45bb875b5ccfc92104fc90479df4f43b0680389437632436a217e5db04dce` |
| Montagem do editor, versão 2 | `e9933d616b41679bf9a35ab05a48b3b801c84f15b6e420195c0546db591556ec` |
| PDF integral | `3fd617db01e5489162b2f358924c7baa3d9dbafb7f49574714744ed57844b3b1` |
| Visualização da versão 2 | `150ab74e3ad8d32232de0fb2a1987cf317c99187c868487bec37d6963d96923e` |

Na visualização da versão 2, o SEI publicou um `href` assinado e
`target="_blank"` na referência. A montagem do editor publicou a
mesma âncora e o mesmo texto sem esses dois atributos. A captura fica
privada e alimenta o replay da cópia editável.

[Build da criação](https://github.com/franklinbaldo/ies/actions/runs/48006473770) ·
[Build da edição e exportação](https://github.com/franklinbaldo/ies/actions/runs/48009159615)
