---
type: CommandContract
title: Repositórios Git em Textos Padrão
operation: repo.sincronizar
command: ies repo <listar|ver|criar|publicar|clonar|receber>
effect: unknown
implementation: partial
---

# Repositórios Git em Textos Padrão

`ies repo` guarda repositórios Git inteiros (refs e histórico em `git bundle` v2) dentro de Textos Padrão da unidade ativa no SEI, em envelope HTML ASCII compatível com ISO-8859-1. O executável `git-remote-ies` implementa o protocolo `gitremote-helpers` para o endereço `ies::<host>/<unidade>/<nome>`.

## Formato do envelope HTML

1. Primeiro parágrafo `<p>`: aviso legível para humanos em português.
2. Segundo parágrafo `<p>`: cabeçalho JSON ASCII (`formato`: `"ies-git-bundle"`, `versao`: `1`, `codec`: `"base64url"`, `sha256`, `bytes`, `refs`, `head`).
3. Demais parágrafos `<p>`: carga `base64url` sem padding, em blocos de até 2.000 caracteres.

Na leitura, o IES exige forma canônica do `base64url` (rejeita bits de enchimento adulterados), confere `bytes` e `sha256` e aceita o HTML escapado uma única vez.

## Subcomandos

- `ies repo listar`: lista os textos padrão da unidade que contêm um repositório Git válido.
- `ies repo ver <NOME>`: exibe metadados, endereço remoto `ies::<host>/<unidade>/<nome>`, `HEAD` e refs.
- `ies repo criar <NOME> [--confirmar]`: prévia (ou criação) de um texto padrão com repositório vazio.
- `ies repo publicar <NOME> [PASTA] [--esperado SHA256] [--confirmar]`: prévia (ou publicação) do bundle local; recusa se `--esperado` divergir do SHA-256 atual no servidor.
- `ies repo clonar <NOME> <DESTINO>`: clona o bundle para pasta inexistente ou vazia, configurando `origin` como `ies::<host>/<unidade>/<nome>`.
- `ies repo receber <NOME> [PASTA]`: importa os objetos do bundle para o repositório local via `git bundle unbundle`.

As operações de escrita delegam às mesmas conferências e releitura de `texto-padrao` (`criar` e `alterar`).
