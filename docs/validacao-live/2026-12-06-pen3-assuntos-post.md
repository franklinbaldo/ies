---
type: SEIObservation
title: Inclusão e retirada de assunto no SEI de treinamento PEN3
description: Corpos dos POSTs cadastrais, leitura de confirmação e ensaio da CLI
---

# Inclusão e retirada de assunto no PEN3

Em 2026-12-06, o navegador criou um processo sintético público com um
assunto na unidade TESTE do PEN3 5.0.4. O autocomplete ofereceu o código
`930.a`. A inclusão acrescentou o assunto à lista e a retirada repôs
o cadastro anterior. Cada etapa enviou um único POST cadastral.

| Etapa | Corpo de `procedimento_alterar` | Resposta | Releitura independente |
| --- | --- | --- | --- |
| Inclusão | 952 bytes, 29 campos | HTTP 302 para `arvore_visualizar` | HTTP 200, dois assuntos |
| Retirada | 856 bytes, 28 campos | HTTP 302 para `arvore_visualizar` | HTTP 200, assunto inicial |

As releituras confirmaram o mesmo processo e preservaram o restante
do cadastro. Os corpos usam `application/x-www-form-urlencoded`, com
`%B1` entre ID e rótulo e `%A5` entre os dois assuntos na inclusão.
O navegador leu o cadastro como Windows-1252. Na inclusão, o POST leva o ID
em `hdnIdAssunto` e `selAssuntos`. Na retirada, leva `hdnIdAssunto`
vazio e omite `selAssuntos`. A lista resultante vai em `hdnAssuntos`
nas duas etapas.

O registro privado `assuntos-post-releituras.json` fica em
`IES/capturas/2026-12-06-pen3-assuntos`.

| Conteúdo | SHA-256 |
| --- | --- |
| Registro | `280100c0b500b41d3d8d8be7930ecd371d6aabdb4b4110bcda9ac2c4d93305c6` |
| Corpo da inclusão | `6b7e40beae36150caff388eb85127a01611f327d6ba282279e44615c7298acca` |
| Corpo da retirada | `fd2c22800994a433bb4d45459866edb339826a904075c7d8fe8ba2a9291d69dd` |

## Ensaio da CLI

O binário Windows de `7aa17b98` autenticou em seis requisições. A
prévia de inclusão recusou a resposta do autocomplete antes de enviar
o POST cadastral. O leitor exigia um código formado só por algarismos e
pontos e rejeitava o sufixo lexical em `930.a`.

O binário Windows de `c43470512f9ee452ec9d31fd984181395b9b5b77`
passou no ensaio no mesmo processo. A CLI aceitou o código `930.a`,
fez uma confirmação de inclusão e outra de retirada. As sete chamadas
da CLI terminaram com saída 0 e somaram 30 requisições de aplicação,
sem contar o login.

| Chamada da CLI | Requisições | Observação |
| --- | --- | --- |
| Ler o cadastro inicial | 4 | Um assunto |
| Prévia da inclusão | 4 | Consulta ao autocomplete, sem POST cadastral |
| Confirmar inclusão | 8 | Um POST cadastral |
| Reler o processo | 2 | Dois assuntos |
| Prévia da retirada | 3 | Sem POST cadastral |
| Confirmar retirada | 7 | Um POST cadastral |
| Reler o processo | 2 | Lista inicial e demais propriedades restauradas |

A bancada compara os corpos no fio com a gravação do navegador,
substituindo a identidade do processo e a especificação por valores de
teste. Preserva a ordem e os bytes dos demais campos.
[PR #1014](https://github.com/franklinbaldo/ies/pull/1014) ·
[Build Windows](https://github.com/franklinbaldo/ies/actions/runs/47713877691)
