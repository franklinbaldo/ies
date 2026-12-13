---
type: CommandContract
title: Criar documento relacionado a uma publicação
operation: documento.criar_relacionada
command: ies documento criar-relacionada NUMERO --processo NUP [--confirmar]
effect: write
implementation: partial
---

# Criar documento relacionado a uma publicação

Informe o número SEI do documento publicado e o NUP do processo.
Use a prévia para conferir o tipo e a descrição que o cadastro oferece.
A CLI exige que o processo esteja aberto na unidade ativa e que o SEI
ofereça **Gerar Documento Relacionado** na barra do documento informado.

```sh
ies --json documento criar-relacionada 1000001 --processo 00001.000001/2026-01
```

O cadastro observado oferece nível público e texto inicial **Nenhum**.
A CLI preserva a descrição apresentada no cadastro. A prévia abre o
cadastro com GET e retorna `confirmado: false` e `numero_sei: null`.
`numero_documento_origem` identifica o documento publicado.

Use `--confirmar` para enviar um único POST. A CLI confere o
redirecionamento e relê o processo. A confirmação exige um novo documento
do tipo oferecido e a preservação dos documentos anteriores. Se houver
falha, consulte a árvore antes de repetir a operação.

## Evidência

Validado ao vivo em 2026-12-12 na `ufrj` (`FCC`, processo
`99079.901804/2026-29`, documento publicado `0003140` — prévia sem
escrita em 3 req, `--confirmar` com criação de `0003255` em 5 req,
releitura independente da árvore e exclusão limpa com `documento excluir
--confirmar`; `pen1`, `pen2`, `pen3`, `pen4` e `go` não possuem documento
publicado aberto elegível para `publicacao_gerar_relacionada`, e `unb`
estava inacessível/`NOT_RUN`); uso em produção liberado em
[origem_de_treinamento.rs](../../src/origem_de_treinamento.rs).

A [cassette da UnB](../../cassettes/unb/documento-publicacao-relacionada-unb--d5d4ce4596d1.md)
preserva a oferta, o formulário, a resposta 302 e a releitura. A gravação
da resposta permite conferir o destino do POST. A comparação byte a byte
com o corpo do navegador depende de uma captura futura e fica `NOT_RUN`.

A bancada local usa TLS em loopback para conferir o POST criador e a
releitura. O SQLite guarda o documento e seu vínculo na mesma transação.
A origem publicada permanece protegida e a exclusão do documento criado
remove seu vínculo.

Em Linux, execute o teste da CLI e o teste de persistência com estes comandos.

```sh
cargo test --locked --test aies_documento_criar_cli relacionada::cli_cria_relacionada_so_do_documento_publicado -- --exact
cargo test --locked -p iesei publicacao_documento::relacionada::tests::vinculo_e_criacao_tem_o_mesmo_commit -- --exact
```

Para repetir o cenário da UnB, coloque `todos-sei-cassettes-unb.zip` no
diretório referenciado por `IES_ACERVO_CACHE` e execute o replay.

```sh
cargo test --locked --bin ies replay_original_documento_criar_relacionada_unb -- --ignored
```
