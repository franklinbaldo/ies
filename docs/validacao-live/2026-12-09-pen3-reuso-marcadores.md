---
type: SEIObservation
title: Reuso da lista de marcadores no PEN3
description: Confirma unidade, escopo e contagem da CLI em sessão de treinamento
---

# PEN3: reuso da lista de marcadores

Em 9 de dezembro de 2026, a sessão de treinamento PEN3 existente permaneceu ativa. Sem autenticar novamente, `marcador listar` foi executado com índice desabilitado: 2 requisições HTTP, estado ativo e 2 itens observados. A resposta apresentou unidade e escopo, e o valor da unidade foi conferido com o Controle. Os nomes, valores, cookie e URL assinada ficaram locais e não foram registrados.

O Controle publica a oferta de `marcador_listar` com identificadores de sistema e unidade. O reuso agora exige que ambos coincidam com a sessão; depois do GET, a resposta também precisa confirmar a unidade publicada e conter o formulário/filtro conhecido. Se qualquer prova faltar, o link é descartado e a leitura volta ao caminho normal, sem repetir POST em erro.

O ensaio de CLI anti-IES cobre a mesma saída fria e quente, a igualdade da unidade, estado, itens, total observado/declarado e escopo/faixa; espera 2 GETs a frio, 1 a quente e 3 no fallback após uma oferta desmentida. A validação executável corre no CI do PR. A matriz registra esses valores como ensaio anti-IES, enquanto a observação live confirma a tela e o orçamento frio.
