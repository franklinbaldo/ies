---
type: OperationEvidence
title: bloco.anotar
operation: bloco.anotar
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 9
unresolved_steps: 0
---

# bloco.anotar

O IES oferece prévia e confirmação na bancada sintética para documentos de um
bloco de assinatura Gerado na unidade geradora. A gravação e a limpeza conferem
o texto publicado no formulário e na lista de documentos recarregada. Consulte
o [contrato do comando](../cli/bloco-anotar.md).

Os estados por instalação vêm da matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-unb#11` → [bloco-ciclo-unb--5b7bceedf419.md](../../cassettes/unb/bloco-ciclo-unb--5b7bceedf419.md)
- `bloco-incluir-anotar-retirar-unb#6,9` → [bloco-incluir-anotar-retirar-unb--c3232a87e814.md](../../cassettes/unb/bloco-incluir-anotar-retirar-unb--c3232a87e814.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-pen1#11` → [bloco-ciclo-pen1--64e3be726ee5.md](../../cassettes/pen1/bloco-ciclo-pen1--64e3be726ee5.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-pen2#11` → [bloco-ciclo-pen2--1b3b82ded33b.md](../../cassettes/pen2/bloco-ciclo-pen2--1b3b82ded33b.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-ufrj#11` → [bloco-ciclo-ufrj--9119d6015d02.md](../../cassettes/ufrj/bloco-ciclo-ufrj--9119d6015d02.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-pen3#11` → [bloco-ciclo-pen3--de556c70c2ad.md](../../cassettes/pen3/bloco-ciclo-pen3--de556c70c2ad.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-pen4#11` → [bloco-ciclo-pen4--76a9c903dca6.md](../../cassettes/pen4/bloco-ciclo-pen4--76a9c903dca6.md)

## go

Estado registrado no Todos: **demonstrada**.

- `bloco-ciclo-go#11` → [bloco-ciclo-go--9c382ec43dd0.md](../../cassettes/go/bloco-ciclo-go--9c382ec43dd0.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).

## Gravação e limpeza no bloco de assinatura da UnB

O replay acompanha um documento de um bloco em estado **Gerado**. Os números abaixo são interações HTTP numeradas a partir de 1. [Cassette da UnB](../../cassettes/unb/bloco-incluir-anotar-retirar-unb--c3232a87e814.md).

| Evidência | Antes de gravar | Antes de limpar |
| --- | --- | --- |
| Abertura de **Anotações** sem POST | 78 → 79 | 111 → 112 |
| Lista de documentos, formulário e salvamento | 82 → 83 → 84 | 115 → 116 → 117 |
| Releitura independente pela lista de blocos | 89 → 90 | 122 → 123 |
| Coluna **Anotações** na releitura | Mesmo texto publicado no HTML do POST | Célula vazia |

As quatro ofertas da linha usam `acaoAlterar` no `onclick` para abrir a janela modal. O GET de `rel_bloco_protocolo_alterar` identifica o documento em `id_documento` e o bloco em `id_bloco` e `id_bloco_anotacao`. A janela modal não tem barra de unidade. O formulário `frmRelBlocoProtocoloCadastro` publica `hdnInfraTipoPagina=2`, `hdnIdProtocolo` com a identidade do documento, `hdnIdBloco`, `txtAnotacao` editável com `maxlength=2000` e o botão `sbmAlterarRelBlocoProtocolo=Salvar`. A ação do formulário mantém o bloco e a unidade e usa `acao_origem=rel_bloco_protocolo_alterar`. Os GETs mostram o texto anterior na textarea, inclusive quando está vazia.

Os dois POSTs retornam HTTP 200 com HTML ISO-8859-1 e a textarea atualizada. O JavaScript publica `window.parent.location` para `rel_bloco_protocolo_listar` com origem `rel_bloco_protocolo_alterar`, parâmetro alfanumérico `seiRandom` e fragmento `#ID-<id_documento>-<id_bloco>`. Esse fragmento corresponde à âncora da linha. O GET independente da lista de documentos é oferecido pela lista de blocos de assinatura e usa `acao_origem=bloco_assinatura_listar`. O replay confere o mesmo bloco, a mesma unidade e o mesmo documento e compara o texto pelo leitor literal da coluna **Anotações**.

A inspeção dos sete roteiros `bloco-ciclo` listados por instalação encontrou os mesmos nomes de campos e um POST 200 com retorno JavaScript por roteiro. Em cada caso, a textarea do GET coincide com a anotação da lista anterior. O POST então publica um texto diferente, confirmado pelo GET seguinte dos documentos.

### Corpo de requisição

Nos dois POSTs, a gravação guarda método, operação, parâmetro de operação e caminho. O corpo da requisição está ausente. A ação do formulário e os controles servidos descrevem a oferta de envio. A inclusão do botão, a ordem dos campos e a codificação dos bytes transmitidos dependem de uma captura do corpo.

O teste `bloco::acervo::anotar::replay_da_anotacao_e_limpeza_de_documento_no_bloco_unb` executa offline. A escrita pela CLI, a reprodução no anti-IES e um ensaio novo no SEI de treinamento ficam `NOT_RUN` nesta evidência.
