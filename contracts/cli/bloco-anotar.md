---
type: CommandContract
title: Anotação de documento ou processo em bloco
operation: bloco.anotar
command: ies bloco anotar BLOCO [--tipo assinatura|interno|reuniao] (--documento DOC | --processo NUP) --texto TEXTO [--confirmar]
effect: write
implementation: implemented
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
---

# Anotar um documento ou processo do bloco

Para conferir uma anotação em um bloco gerado, execute `ies bloco anotar BLOCO --documento DOC --texto 'Texto da anotação'` (para blocos de assinatura, padrão) ou `ies bloco anotar BLOCO --tipo interno|reuniao --processo NUP --texto 'Texto da anotação'` (para blocos internos ou de reunião). A prévia lê a unidade, o bloco, a página integral do detalhe e o formulário oferecido na linha. Confira o texto anterior e o solicitado.

Para aplicar a anotação, acrescente `--confirmar`. Para limpar a anotação, use `--texto ''`. `BLOCO`, `DOC` e `NUP` preservam zeros à esquerda e formatação literal. A CLI confere o alvo na linha e usa o identificador interno publicado pelo link e pelo formulário (`id_documento` ou `id_procedimento`/`hdnIdProtocolo`). Se o texto coincide literalmente com o anterior, a CLI retorna sem POST.

Uma escrita faz um POST e consulta de novo a lista e o detalhe do bloco para reler a coluna **Anotações**. A CLI usa o link da lista quando ele confere com a sessão e a unidade. Se precisar reencontrar o link, consulta o Controle. A CLI confere a unidade, o alvo e os demais itens do bloco antes de emitir o recibo. O endereço JavaScript do modal fica fora desse caminho de releitura.

Em `--json`, o resultado contém `unidade`, `tipo`, `bloco`, `documento` (ou `processo` quando aplicável), `anotacao_anterior`, `anotacao`, `confirmado`, `alterado` e `requisicoes`. Sem índice, a prévia faz quatro GETs e a confirmação com alteração faz sete GETs e um POST. Com o link da lista já disponível no índice, a prévia faz três GETs e a confirmação faz cinco GETs e um POST. Se a escrita ficar incerta, a CLI sai com código 1. Consulte o bloco antes de repetir.

O anti-IES oferece a anotação para blocos gerados (`assinatura` com `--documento` e `interno`/`reuniao` com `--processo`) na unidade geradora quando a identidade do alvo pode ser conferida no SQLite. A submissão na bancada usa UTF-8. A gravação da UnB preserva o formulário e a resposta do POST, com o corpo da requisição ausente. [Evidência original](../evidencias/bloco-anotar.md).
