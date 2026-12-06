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

## Evidência e limites

[Card](../evidencias/marcador-excluir.md) indexa gravações do Todos. O
Todos deriva `acaoExcluir` da linha da lista; o formulário de detalhe
é hipótese sintética, não paridade do wire externo. Não comprova efeito
sobre vínculos processuais no SEI real, nem suporte a filtro persistente.
