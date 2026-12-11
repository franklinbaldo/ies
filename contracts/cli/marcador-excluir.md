---
type: Contract
title: Exclusão definitiva sintética de marcador
description: Prévia identificada e exclusão de uma identidade do catálogo por releitura
---

# `ies marcador excluir --id ID [--confirmar]` (#880)

Somente bancada `https://sei.test/sei`. A lista mista integral e o detalhe
publicado identificam a unidade, ID, nome e estado. A prévia não envia POST;
a confirmação exige o formulário sintético de exclusão oferecido para
a identidade exata. Aceita ativos e inativos na bancada. O receptor
condiciona a remoção a unidade atual, ID, nome e estado. Identidade ausente
é recusa, não confirmação de exclusão. O ID não é reutilizado.

Um POST seguido de GET independente comprova o desaparecimento apenas
do ID solicitado, com todas as outras linhas intactas. Retorno 302 sozinho
não comprova efeito; falha após tentativa não emite recibo nem repete POST.
JSON: unidade, id, nome, estado_anterior, previa, excluido, requisicoes.
Prévia três requisições; confirmação nominal cinco.

## Conferir uma confirmação incerta

Se a confirmação falhar depois da tentativa de envio, não repita a exclusão
com base no retorno HTTP ou na ausência do marcador na vista padrão.
Na mesma unidade e bancada, consulte:

```sh
ies --json marcador listar
ies --json marcador listar --inativos
```

Confirme a unidade, `total_observado == total_declarado` em ambas as
leituras e procure o ID exato nas duas seleções. Um marcador inativo não
aparece na seleção padrão. Se a leitura falhar, for parcial ou contraditória,
o estado continua incerto. Se o ID estiver ausente das duas leituras
completas, há evidência de ausência atual no catálogo, não um recibo
retroativo da tentativa anterior. Não há reserva entre a prévia e uma
invocação posterior com `--confirmar`.

## Evidência e limites

Se faltar o aceite depois da tentativa de envio, o erro conserva a causa
e o resultado da releitura do catálogo sintético. A confirmação exige o
redirecionamento esperado e a ausência do alvo, com as outras linhas
preservadas.

[Card](../evidencias/marcador-excluir.md) indexa gravações do Todos. O
Todos deriva `acaoExcluir` da linha da lista; o formulário de detalhe
é hipótese sintética, não paridade do wire externo. O cadastro sintético é independente das associações processuais observadas
(0031) e do catálogo de opções de atribuição (0034). Esta fatia não comprova
recusa de exclusão de marcador em uso, nem efeito sobre vínculos processuais
no SEI real ou suporte a filtro persistente.
