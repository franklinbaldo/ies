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

Em uma instalação de treinamento, use `--confirmar` para enviar um único
POST. A CLI confere o redirecionamento e relê o processo. A confirmação
exige um novo documento do tipo oferecido e a preservação dos documentos
anteriores. Se houver falha, consulte a árvore antes de repetir a operação.

## Evidência

A [cassette da UnB](../../cassettes/unb/documento-publicacao-relacionada-unb--d5d4ce4596d1.md)
preserva a oferta, o formulário, a resposta 302 e a releitura. O corpo do
POST fica como `NOT_RUN` para comparação com o navegador. A bancada local
persiste a relação entre o documento de origem e o criado na mesma
transação e exercita o comando com TLS em loopback.
