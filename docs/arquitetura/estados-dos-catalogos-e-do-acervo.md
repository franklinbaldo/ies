---
type: Guide
title: Estados dos catálogos e do acervo do IES
description: Consultas auxiliares e verificação das fontes de replay
---

# Estados dos catálogos e do acervo do IES

## Consultas auxiliares

| Consulta | Transições e evidência | Referência |
| --- | --- | --- |
| Assunto e contato | O autocomplete depende da sessão e da unidade da pesquisa. A saída distingue a lista de sugestões vazia e a falha de consulta. O complemento, quando publicado, acompanha a identidade da sugestão. | [Catálogos da pesquisa](../../src/catalogo_buscar_cli.rs) |
| Base de conhecimento | O IES pode usar a oferta guardada se conseguir derivar um formulário no mesmo escopo. Se isso falhar, busca outra oferta no Controle. A abertura opcional de um artigo usa a linha correspondente da lista recebida. | [Consulta e abertura de artigo](../../src/base_conhecimento_cli.rs) |
| Texto padrão | A oferta guardada só é usada depois de conferir formulário, ação e unidade. O catálogo lido publica as ofertas de detalhe para consultas posteriores. | [Catálogo de textos](../../src/unidade_textos_padrao.rs) |
| Acervo e estatísticas da unidade | O formulário observado vincula a consulta ao período e à unidade. O acervo pode devolver total zero ou oferecer a lista. Quando há lista, cada página precisa conferir com o total e a posição observados até completar a leitura. | [Acervo da unidade](../../src/unidade_acervo/web.rs) |
| Usuário | Sessão, acessos informados pelo SEI, pesquisas salvas e unidades oferecidas são consultas distintas. `usuario` despacha cada uma para seu próprio leitor. | [Comandos do usuário](../../src/usuario_cli.rs) · [Pesquisas salvas](../../src/pesquisas_salvas.rs) |

## Acervo de cassettes e replay

1. A coleta privada gera os dados que serão avaliados. Para entrar no
   acervo, uma gravação precisa passar pelo saneamento e ser vinculada a
   um card de evidência. [Ciclo de cassettes](../anti-ies/ciclo-cassettes.md)
2. No replay, o card identifica a instalação pública, o ZIP e o membro
   JSON. O leitor verifica o digest de ambos, o tamanho do membro, a
   versão do esquema, a marca de gravação completa e a instalação. ZIP
   ausente ou evidência inválida interrompe a preparação. [Conferência
   da cassette](../../src/cassette/conferencia.rs)
3. O replay classifica separadamente resposta lida, recusada ou fora do
   caso que o leitor verifica. A tabela agrega esses resultados por
   leitor e instalação. [Classificação e agregação](../../src/cassette/acervo.rs)

O estado do replay descreve a evidência que o teste conseguiu interpretar.
Para confirmar um efeito de escrita, confira também a transição exigida
no contrato da operação e o nível de validação na [matriz de
capacidades](../matriz-derivacao-cli.md).
