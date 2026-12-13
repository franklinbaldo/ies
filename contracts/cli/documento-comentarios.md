---
type: Contract
title: Listar comentários de um documento
description: Leitura da lista de comentários publicada no nó documental da árvore
---

# Listar comentários de um documento

Use `ies documento comentarios DOC [--pagina N | --todas]` para consultar a lista publicada
na barra do documento. A CLI localiza o documento pelo número SEI na
árvore e usa o link `comentario_listar` do nó correspondente.
O formulário retornado deve confirmar o processo e a relação
`id_rel_protocolo_protocolo` publicados pelo link, além da visão de
protocolo `A`.

Quando a lista estiver paginada pela Infra (`N registros - I a F`), `--pagina N`
navega para a página 1-based solicitada e `--todas` percorre todas as páginas
em ordem, conferindo unicidade de IDs e restaurando a página inicial da sessão.

Sem `--unidade`, uma leitura prévia pode guardar o link na mesma sessão e
unidade numérica. A CLI confere o vínculo do número SEI ao documento e ao
processo e lê a lista atual. Ela confere processo, relação e unidade no
formulário retornado. Se a lista estiver vazia, confere essas identidades
também no redirecionamento para o cadastro. Se o escopo divergir, volta
pela árvore. Com `--unidade`, a CLI abre a tela que publica a sigla.

A lista de `ies processo comentarios NUP` vem da raiz do processo.
A CLI recusa uma lista processual ao consultar o documento. A saída
`--json` informa documento, processo, total, `lista_completa`, `faixa_observada`
(quando paginada ou com `--todas`), `pagina` (com `--pagina`), requisições e comentários.
Se o Controle responder com a tela de login reconhecida, a CLI faz um único
relogin com as credenciais configuradas e refaz a leitura desde o início.
Nesse caso `relogin: true` e `requisicoes` inclui tentativa vencida, login e
releitura. A ausência de credenciais preserva o erro original. O redirecionamento
302 da lista vazia para o cadastro continua sendo seguido por GET, sem relogin.

A [cassette UFRJ](../../cassettes/ufrj/comentarios-ciclo-ufrj--6a443c99186b.md)
registra um comentário documental e um processual no mesmo processo.
O replay confere a oferta da árvore, as listas e o caso vazio.
No caso vazio, a lista devolve HTTP 302 para o cadastro de comentários.
A CLI consulta o cadastro por GET quando o destino confirma o processo
e a relação do documento. Ela retorna zero se a página repete essas
identidades no formulário, oferece os controles de cadastro e não
contém tabela de comentários.
