---
type: CommandContract
title: Alterar propriedades cadastrais de um documento
operation: documento.alterar
command: ies documento --processo NUP alterar NUMERO [--descricao TEXTO] [--observacao TEXTO] [--nome-arvore TEXTO] [--numero TEXTO] [--data DD/MM/AAAA] [--nivel publico|restrito [--hipotese-legal ID#NOME]] [--confirmar]
effect: write
implementation: complete
---

# Alterar propriedades cadastrais de um documento

```sh
ies --json documento --processo NUP alterar NUMERO --descricao "Nova descrição"
ies --json documento --processo NUP alterar NUMERO --observacao "Observação" --nome-arvore "Rótulo" --numero "001/2026" --data 10/12/2026 --nivel restrito --hipotese-legal "ID#NOME" --confirmar
```

Exige ao menos uma entre `--descricao`, `--observacao`, `--nome-arvore`,
`--numero`, `--data` ou `--nivel`. A prévia mostra os valores atuais e os
pedidos. Funciona tanto para documentos internos (`documento_alterar`)
quanto para documentos externos (`documento_alterar_recebido`). Quando
`txtNumero` ou `txtDataElaboracao` estiverem ocultos pelo SEI no formulário
(`display:none`, como em documentos internos numerados automaticamente),
`--numero` e `--data` recusam com `NumeroSemEdicao` ou `DataSemEdicao`
antes de enviar POST. Para limpar texto (incluindo `--numero`), passe `""`.
Para `--nivel restrito`, informe `--hipotese-legal ID#NOME` exata conforme
o AJAX publicado no cadastro; `--nivel publico` limpa a hipótese. Quebras
de linha em `--observacao` são normalizadas para LF na comparação e na
leitura, e enviadas em CRLF no formulário. Se todos os campos pedidos já
corresponderem aos atuais, a CLI retorna `sem_alteracao` sem POST.

A confirmação envia o formulário publicado para o mesmo documento e processo,
preserva os outros controles e relê o cadastro. A CLI confirma cada campo
alterado, inclusive a hipótese selecionada em nível restrito, e compara os
demais campos (tipo, acesso/hipótese, nome na árvore, descrição, número, data
e observações) com os valores anteriores. No JSON, apenas os pares
`<campo>_anterior` e `<campo>` dos campos solicitados são emitidos
(`descricao`, `observacao`, `nome_arvore`, `numero_documento`, `data`,
`nivel`).

Na mesma sessão e unidade, a prévia pode guardar a URL assinada do
cadastro. Sem `--unidade`, a confirmação lê o formulário por essa URL,
confere o documento, o processo e a unidade numérica, envia um POST e
relê o cadastro. Se a oferta divergir, a CLI volta pela árvore antes de
enviar. Consulte as [contagens de requisições](../../docs/performance/matriz-requisicoes-documentos-edicao.md).

O [replay de Goiás](../../cassettes/go/documento-escritas-go--16f83179ecaa.md)
cobre a oferta, o retorno `302` e o cadastro relido. A suíte contra o
[anti-IES](../../tests/aies_documento_criar_cli/alterar_cadastro.rs) verifica
edição combinada, nível restrito via AJAX e retorno a público. Validado ao
vivo em 2026-12-12 em `pen1`, `pen2`, `pen3`, `pen4`, `ufrj` e `go` (`unb`
`NOT_RUN`); uso em produção liberado.
