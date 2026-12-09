---
type: CommandContract
title: Anotação de documento em bloco de assinatura
operation: bloco.anotar
command: ies bloco anotar
effect: write
implementation: partial
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
---

# Anotar um documento do bloco de assinatura

Para conferir uma anotação em um bloco gerado, execute `ies bloco anotar BLOCO --documento DOC --texto 'Texto da anotação'`. A prévia lê a unidade, o bloco, a página integral de documentos e o formulário oferecido na linha. Confira o texto anterior e o solicitado.

Para aplicar a anotação na bancada sintética, acrescente `--confirmar`. Para limpar a anotação, use `--texto ''`. `BLOCO` e `DOC` preservam zeros à esquerda. A CLI confere o número SEI na linha e usa o identificador interno publicado pelo link e pelo formulário. Se o texto coincide literalmente com o anterior, a CLI retorna sem POST.

Uma escrita faz um POST e consulta de novo a lista e o detalhe do bloco para reler a coluna **Anotações**. A CLI usa o link da lista quando ele confere com a sessão e a unidade. Se precisar reencontrar o link, consulta o Controle. A CLI confere a unidade, o documento e os demais itens do bloco antes de emitir o recibo. O endereço JavaScript do modal fica fora desse caminho de releitura.

Em `--json`, o resultado contém `unidade`, `bloco`, `documento`, `anotacao_anterior`, `anotacao`, `confirmado`, `alterado` e `requisicoes`. Sem índice, a prévia faz quatro GETs e a confirmação com alteração faz sete GETs e um POST. Com o link da lista já disponível no índice, a prévia faz três GETs e a confirmação faz cinco GETs e um POST. Se a escrita ficar incerta, a CLI sai com código 1. Consulte o bloco antes de repetir.

O anti-IES oferece a anotação para um bloco gerado na unidade geradora quando a identidade do documento pode ser conferida no SQLite. A submissão na bancada usa UTF-8. A gravação da UnB preserva o formulário e a resposta do POST, com o corpo da requisição ausente. [Evidência original](../evidencias/bloco-anotar.md).
