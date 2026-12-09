---
type: Guide
title: Custo de listar assinaturas externas
description: Medição CLI fria e repetida com a árvore assinada do documento no índice local
---

# Custo de listar assinaturas externas

O ensaio executa `ies documento assinaturas-externas 0011519` sem `--unidade`.
Cada chamada é um processo CLI novo, com a mesma sessão e instalação
sintéticas, mesmo diretório privado e o mesmo SQLite do índice. A fixture
oferece uma liberação para conferir que a lista resultante permanece igual.

## Medição

| Cenário | Requisições | Sequência HTTP observada |
| --- | ---: | --- |
| Índice desligado | 5 | Confirmada pela bancada; mesma sequência da primeira indexada |
| Primeira chamada com índice | 5 | Caminho frio; grava a árvore assinada e a identidade do documento |
| Repetição com a árvore assinada no índice | 2 | `GET procedimento_visualizar` → `GET assinatura_externa_gerenciar` |

A repetição lê a árvore assinada guardada na sessão e, dela, colhe novamente o
link de gerenciamento publicado para o documento. A saída compara número,
processo e liberações em todos os cenários; a contagem JSON coincide com as
requisições vistas no proxy local. Não há unidade explícita nem GET de
Controle ou pesquisa na repetição. A bancada também confere que a entrada
assinada da árvore foi persistida no índice antes de executar a chamada quente.

[Bancada CLI](../../tests/aies_documento_assinaturas_externas_cli/ensaio.rs) ·
[Código](../../src/documento_assinaturas_externas.rs#L220)
