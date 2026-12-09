---
type: SEIObservation
title: Reuso da lista de marcadores no PEN3
description: Confirma unidade, escopo e contagem da CLI em sessão de treinamento
---

# PEN3: reuso da lista de marcadores

Em 9 de dezembro de 2026, a sessão de treinamento PEN3 existente permaneceu ativa. Sem autenticar novamente, `marcador listar` foi executado a frio com índice desabilitado: 2 requisições HTTP, estado ativo e 2 itens observados. Depois, em índice separado, `unidade atual` guardou a oferta do Controle e a mesma consulta usou 1 requisição. A comparação do JSON sem o campo de contagem foi igual; unidade e escopo estavam presentes, e a resposta publicou a mesma unidade da sessão. Nomes, valores, cookie, URL assinada e JSON integral ficaram locais.

A CLI Windows veio do wheel do workflow 48311939945, para o commit `d119685a77826716181b6143702f608778c77f27`; SHA-256 do executável: `8B181E5AC0E33DE33B500A6B9768460FFE2ECBABB3C0EB88AEB7B99668081737`. O binário contém a implementação desta alteração. Nenhum login foi feito.

O Controle publica a oferta de `marcador_listar` com identificadores de sistema e unidade. O reuso exige que ambos coincidam com a sessão; depois do GET, a resposta precisa confirmar a unidade publicada e conter o formulário/filtro conhecido. Se qualquer prova faltar, o link é descartado e a leitura volta ao caminho normal, sem repetir POST.

O ensaio de CLI anti-IES cobre a mesma saída fria e quente, mais o descarte por unidade divergente. Confere unidade, estado, itens, total observado/declarado e escopo/faixa; espera 2 GETs a frio, 1 a quente e 3 no fallback. Na troca de vista, mantém POST, releitura e restauração: 6 requisições a frio, 5 com oferta; o fallback por oferta desmentida soma um GET tentado: 7.
