---
type: CommandContract
title: Criar documento relacionado a documento publicado
operation: documento.criar_relacionada
command: ies documento criar-relacionada NUMERO --processo NUP [--descricao TEXTO] [--numero TEXTO] [--nome-arvore TEXTO] [--observacao TEXTO] [--nivel publico|restrito] [--hipotese-legal ID#NOME] [--texto-padrao NOME | --modelo NUMERO] [--copia-editavel PASTA] [--confirmar]
effect: write
implementation: complete
---

# Criar documento relacionado a documento publicado

Abre o processo pela via de escrita na unidade ativa e verifica que o documento
de origem está publicado na árvore com link para `publicacao_gerar_relacionada`.
Sem link publicado na árvore do documento de origem, recusa antes de abrir o
formulário de geração.

A prévia abre o formulário publicado e valida tipo, controles de nível, campos
extras solicitados (`--numero`, `--nome-arvore`, `--observacao`), hipótese legal
via AJAX (`--nivel restrito --hipotese-legal ID#NOME`) e texto inicial
(`--texto-padrao NOME` via `texto_padrao_auto_completar` ou `--modelo NUMERO`
via `txtProtocoloDocumentoTextoBase`), sem enviar o POST criador. Em telas que
não declaram autocomplete de texto padrão para criação relacionada, `--texto-padrao`
é recusado com `AutocompletarNaoDeclarado` antes de qualquer gravação.

Combinações inválidas (`--hipotese-legal` sem `--nivel restrito`, `--nivel restrito`
sem `--hipotese-legal` na confirmação, `--nivel sigiloso`, ou `--texto-padrao`
com `--modelo`) são recusadas antes de qualquer requisição de rede.

Com `--confirmar`, deriva e envia um único POST `publicacao_gerar_relacionada`,
relê a árvore do processo para comprovar o novo documento (`numero_sei`, unicidade
e preservação dos anteriores; quando `--numero` ou `--nome-arvore` são informados,
confere a presença no rótulo publicado da árvore) e, com `--copia-editavel PASTA`,
prepara a cópia editável HTML privada após a confirmação.

Uso em produção liberado em `src/origem_de_treinamento.rs` (`Escrita::DocumentoCriarRelacionada`).
Validado em treinamento e replay offline (`tests/aies_documento_criar_cli/relacionada.rs`) e
ao vivo na UFRJ (`FCC`, `2026-12-13`, `--descricao`, `--observacao`, `--nivel restrito`,
`--hipotese-legal`, `--modelo` em prévia e `--copia-editavel`).

## Replay focal

Use a cassette [UnB](../../cassettes/unb/documento-publicacao-relacionada-unb--d5d4ce4596d1.md)
ou [UFRJ](../../cassettes/ufrj/documento-publicacao-relacionada-ufrj--3679271ff804.md) no
diretório referenciado por `IES_ACERVO_CACHE` e execute o replay.

```sh
cargo test --locked --bin ies replay_original_documento_criar_relacionada_unb -- --ignored
```
