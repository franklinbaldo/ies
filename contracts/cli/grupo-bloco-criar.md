---
type: CommandContract
title: Criar um grupo de blocos
operation: grupo_bloco.criar
command: ies grupo-bloco criar --nome NOME [--confirmar]
effect: write
implementation: partial
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
---

# Criar um grupo de blocos

```sh
ies --unidade SIGLA grupo-bloco criar --nome 'Equipe de triagem'
```

A prévia abre os blocos de assinatura da sessão, lê o catálogo completo de
grupos e carrega o formulário **Novo**. Use um nome de até 100 unidades UTF-16.
O comando preserva o texto informado no formulário.

Para criar o grupo na bancada sintética, acrescente `--confirmar`. O comando
envia um POST e volta ao Controle para reler o catálogo. A confirmação confere
se o ID novo do retorno aparece com o nome esperado e se os grupos anteriores
continuam publicados. Se faltar o aceite, o erro conserva a causa e informa
o ID candidato quando a releitura encontra apenas um novo grupo com o nome
esperado e preserva os anteriores. Consulte `ies unidade listar-grupos-bloco`
antes de repetir.

Com `--json`, o recibo contém `unidade`, `nome`, `id_grupo`, `confirmado` e
`requisicoes`. Na prévia, `id_grupo` é `null` e a consulta faz quatro GETs. Na
confirmação, faz sete GETs e um POST.

Os replays da UnB, de Goiás e da UFRJ verificam a derivação do corpo, o retorno
e a releitura. O roteiro da UFRJ começa com o catálogo vazio. As cassettes
preservam as respostas do SEI. O corpo da requisição POST está ausente do
acervo. [Evidência do cadastro de grupo de blocos](../evidencias/grupo_bloco-criar.md).
