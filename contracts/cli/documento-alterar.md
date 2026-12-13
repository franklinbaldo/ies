---
type: CommandContract
title: Alterar propriedades cadastrais de um documento
operation: documento.alterar
command: ies documento --processo NUP alterar NUMERO [--descricao TEXTO] [--numero TEXTO] [--observacao TEXTO] [--nome-arvore TEXTO] [--nivel publico|restrito [--hipotese-legal ID#NOME]] [--confirmar]
effect: write
implementation: complete
---

# Alterar propriedades cadastrais de um documento

```sh
ies --json documento --processo NUP alterar NUMERO --descricao "Nova descrição"
ies --json documento --processo NUP alterar NUMERO --numero "42/2026" --observacao "Observação" --nome-arvore "Rótulo" --nivel restrito --hipotese-legal "ID#NOME" --confirmar
```

Exige ao menos uma entre `--descricao`, `--numero`, `--observacao`,
`--nome-arvore` ou `--nivel`. A prévia mostra os valores atuais e os pedidos.
Para limpar texto, passe `""`. Para `--nivel restrito`, informe `--hipotese-legal ID#NOME` exata
conforme o AJAX publicado no cadastro; `--nivel publico` limpa a hipótese.
Quebras de linha em `--observacao` são normalizadas para LF na comparação e
na leitura, e enviadas em CRLF no formulário. Se todos os campos pedidos já
corresponderem aos atuais, a CLI retorna `sem_alteracao` sem POST.

A confirmação envia o formulário publicado para o mesmo documento e processo
(`documento_alterar` para internos ou `documento_alterar_recebido` para externos),
preserva os outros controles e relê o cadastro. A CLI confirma cada campo
alterado, inclusive a hipótese selecionada em nível restrito, e compara os
demais campos (tipo, número, acesso/hipótese, nome na árvore, descrição e
observações) com os valores anteriores. Em documentos internos de série com
numeração automática, o SEI recusa `--numero` com `ValidacaoRecusadaPeloSei`.
No JSON, apenas os pares `<campo>_anterior` e `<campo>` dos campos solicitados
são emitidos (`descricao`, `numero_documento`, `observacao`, `nome_arvore`,
`nivel`).

Na mesma sessão e unidade, a prévia pode guardar a URL assinada do
cadastro. Sem `--unidade`, a confirmação lê o formulário por essa URL,
confere o documento, o processo e a unidade numérica, envia um POST e
relê o cadastro. Se a oferta divergir, a CLI volta pela árvore antes de
enviar. Consulte as [contagens de requisições](../../docs/performance/matriz-requisicoes-documentos-edicao.md).

O [replay de Goiás](../../cassettes/go/documento-escritas-go--16f83179ecaa.md)
cobre a oferta, o retorno `302` e o cadastro relido. A suíte contra o
[anti-IES](../../tests/aies_documento_criar_cli/alterar_cadastro.rs) verifica
edição combinada (`--numero`, `--observacao`, `--nome-arvore`, `--nivel`), nível
restrito via AJAX e retorno a público. Validado ao vivo em 2026-12-13 em
`pen1`, `pen2`, `pen3`, `pen4`, `ufrj` e `go` (`unb` `NOT_RUN`); uso em produção
liberado.
