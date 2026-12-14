---
type: CommandContract
title: Alterar propriedades cadastrais de um documento
operation: documento.alterar
command: ies documento --processo NUP alterar NUMERO [--descricao TEXTO] [--observacao TEXTO] [--nome-arvore TEXTO] [--numero TEXTO] [--data DD/MM/AAAA] [--nivel publico|restrito [--hipotese-legal ID#NOME]] [--interessado CONTATO]... [--retirar-interessado CONTATO]... [--destinatario CONTATO]... [--retirar-destinatario CONTATO]... [--assunto ASSUNTO]... [--retirar-assunto ASSUNTO]... [--remetente CONTATO] [--confirmar]
effect: write
implementation: complete
---

# Alterar propriedades cadastrais de um documento

```sh
ies --json documento --processo NUP alterar NUMERO --descricao "Nova descrição"
ies --json documento --processo NUP alterar NUMERO --observacao "Observação" --nome-arvore "Rótulo" --numero "001/2026" --data 10/12/2026 --nivel restrito --hipotese-legal "ID#NOME" --confirmar
ies --json documento --processo NUP alterar NUMERO --interessado "Pessoa A" --destinatario "Pessoa B" --assunto "000.01" --confirmar
```

Aceita qualquer combinação de `--descricao`, `--observacao`, `--nome-arvore`,
`--numero`, `--data`, `--nivel`, `--interessado`, `--retirar-interessado`,
`--destinatario`, `--retirar-destinatario`, `--assunto`, `--retirar-assunto` e
`--remetente`. A prévia mostra os valores atuais e os pedidos. Funciona tanto
para documentos internos (`documento_alterar`) quanto para documentos externos
(`documento_alterar_recebido`). Quando `txtNumero`, `txtDataElaboracao`,
`divInteressados`, `divDestinatarios`, `divAssuntos` ou `divRemetente`
estiverem ocultos pelo SEI no formulário (`display:none`, como `divRemetente` em
documentos internos ou `divDestinatarios` em externos) ou sem edição habilitada,
a flag recusa com `NumeroSemEdicao`, `DataSemEdicao`, `InteressadosSemEdicao`,
`DestinatariosSemEdicao`, `AssuntosSemEdicao` ou `RemetenteSemEdicao` antes de
enviar POST. Para limpar texto (incluindo `--numero` e `--remetente`), passe `""`.

`--interessado`, `--destinatario` e `--remetente` (não vazio) consultam o
autocomplete `contato_auto_completar_contexto_RI1225` publicado na tela e
exigem correspondência exata e unívoca (normalização de espaços e caixa).
`--assunto` consulta `assunto_auto_completar_RI1223` publicado na tela e aceita
o código exato antes de `" - "` ou o rótulo completo unívoco.
`--retirar-interessado`, `--retirar-destinatario` e `--retirar-assunto` aceitam
ID lexical exato ou rótulo (ou código no caso de assunto) unívoco dentre os itens
atuais; se o item não constar no documento, a retirada não produz alteração.
Para `--nivel restrito`, informe `--hipotese-legal ID#NOME` exata conforme o
AJAX publicado no cadastro; `--nivel publico` limpa a hipótese. Quebras de
linha em `--observacao` são normalizadas para LF na comparação e na leitura, e
enviadas em CRLF no formulário. Se todos os campos pedidos já corresponderem aos
atuais, a CLI retorna `sem_alteracao` sem AJAX ou POST extra.

A confirmação envia o formulário publicado para o mesmo documento e processo,
preserva os outros controles (inclusive listas preexistentes de `selInteressados`,
`selDestinatarios` e `selAssuntos` via `valor_da_lupa`), e relê o cadastro. A
CLI confirma cada campo alterado, inclusive hipótese, interessados,
destinatários, assuntos e remetente, e compara todos os campos anteriores. No
JSON, apenas os pares `<campo>_anterior` e `<campo>` dos campos solicitados são
emitidos (`descricao`, `observacao`, `nome_arvore`, `numero_documento`, `data`,
`nivel`, `interessados`, `destinatarios`, `assuntos`, `remetente`).

Na mesma sessão e unidade, a prévia pode guardar a URL assinada do
cadastro. Sem `--unidade`, a confirmação lê o formulário por essa URL,
confere o documento, o processo e a unidade numérica, envia um POST e
relê o cadastro. Se a oferta divergir, a CLI volta pela árvore antes de
enviar. Consulte as [contagens de requisições](../../docs/performance/matriz-requisicoes-documentos-edicao.md).

O [replay de Goiás](../../cassettes/go/documento-escritas-go--16f83179ecaa.md)
cobre a oferta, o retorno `302` e o cadastro relido. A suíte contra o
[anti-IES](../../tests/aies_documento_criar_cli/alterar_cadastro.rs) verifica
edição combinada, interessados, destinatários, assuntos, nível restrito via AJAX
e retorno a público. Validado ao vivo em `pen1`, `pen2`, `pen3`, `pen4`,
`ufrj` e `go` (`unb` `NOT_RUN`); uso em produção liberado.
