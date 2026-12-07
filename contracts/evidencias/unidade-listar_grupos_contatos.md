---
type: OperationEvidence
title: unidade.listar_grupos_contatos
operation: unidade.listar_grupos_contatos
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: false
ies_implemented: true
upstream_steps: 7
unresolved_steps: 0
---

# unidade.listar_grupos_contatos

O IES lê as listas preenchidas de uma página pelo menu do Controle. O candidato #1173 acrescenta reconhecimento da forma vazia sem contador, observada na inspeção UnB/PEN2. Os estados por instalação vêm da matriz de demonstrações do Todos. [Contrato do comando](../cli/unidade-listar-grupos-contatos.md).

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-unb#4` → [grupo-contato-ciclo-unb--8b63c99ba09a.md](../../cassettes/unb/grupo-contato-ciclo-unb--8b63c99ba09a.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-pen1#4` → [grupo-contato-ciclo-pen1--bedf3697cd6e.md](../../cassettes/pen1/grupo-contato-ciclo-pen1--bedf3697cd6e.md)
- `grupo-contato-obter-pen1#1` → [grupo-contato-obter-pen1--4ed412e59d10.md](../../cassettes/pen1/grupo-contato-obter-pen1--4ed412e59d10.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-pen2#4` → [grupo-contato-ciclo-pen2--41a81f6551bb.md](../../cassettes/pen2/grupo-contato-ciclo-pen2--41a81f6551bb.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-ufrj#4` → [grupo-contato-ciclo-ufrj--26ab74662672.md](../../cassettes/ufrj/grupo-contato-ciclo-ufrj--26ab74662672.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-pen3#4` → [grupo-contato-ciclo-pen3--ef478028ecd9.md](../../cassettes/pen3/grupo-contato-ciclo-pen3--ef478028ecd9.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `grupo-contato-ciclo-pen4#4` → [grupo-contato-ciclo-pen4--c678fbf5b6dc.md](../../cassettes/pen4/grupo-contato-ciclo-pen4--c678fbf5b6dc.md)

## go

Estado registrado no Todos: **na**.

Motivo registrado: o menu do GO não publica Grupos de Contatos (grupo_contato_listar): nenhuma tela gravada do GO a tem, e as outras seis instalações têm (grupo-contato-ciclo, 2026-10-20)

Nenhum passo de prova publicado nesta célula.


## Respostas de leitura

Os roteiros registram 65 GETs 200 da URL do menu com tabela e contador. A UnB tem de seis a sete linhas por lista. O PEN1 tem de uma a duas. O PEN2, o PEN3, o PEN4 e a UFRJ têm uma linha nas listas preenchidas e quatro respostas de menu sem conteúdo na área da tabela nem contador. As listas preenchidas observadas têm uma página.

A gravação de consulta do PEN1 também contém duas respostas de **Consultar Grupo de Contatos**, com formulário `frmGrupoContatoCadastro`. A CLI usa o link de consulta para conferir a identidade da linha e encerra a leitura na lista. O Controle registrado em `unidade-listagens-go` não oferece o menu. [Cassette de Goiás](../../cassettes/go/unidade-listagens-go--2ea07a6d26ed.md).

O replay `unidade_grupos_contatos::acervo::replay_listar_grupos_contatos_original` lê as respostas da lista e verifica separadamente listas positivas, catálogos vazios e recusa do menu ausente. A inspeção estrutural de [UnB/PEN2](https://github.com/franklinbaldo/ies/actions/runs/47881687012/job/146847818029) conferiu os hashes das 60 interações; PEN2 contém quatro vazios da URL do menu e um retorno com ação de origem. Replay Rust do novo reconhecimento ainda NOT_RUN. As transições de escrita dos roteiros ficam fora do replay. Ensaio novo no SEI de treinamento `NOT_RUN`.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
