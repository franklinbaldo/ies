---
type: Contract
title: Criação de marcador da unidade
description: Prévia GET e criação confirmada no SEI real (misto ou S/N) e na bancada sintética
---

# `ies marcador criar --nome N --cor C [--descricao D] [--confirmar]` (#880)

Criação de marcador no catálogo da unidade ativa. Usa a sessão existente
sem trocar de unidade. Validado ao vivo nas 6 instalações públicas
alcançáveis de treinamento (`pen1`..`pen4`, `ufrj`, `go`) e promovido para
uso em produção.

## Prévia (sem `--confirmar`)

- Sem confirmação: nome não vazio (limite 50 unidades UTF-16), descrição
  opcional (limite 250, hipótese de comprimento conforme JS publicado),
  rótulo de cor literal oferecido pelo formulário.
- GET da oferta `marcador_listar` guardada para a mesma sessão e unidade, ou
  GET Controle → catálogo publicado (`misto` ou vista `S/N`) → botão Novo
  publicado (`marcador_cadastrar`) quando não há oferta válida. No filtro
  `S/N` quando a sessão está em `N`, consulta `S` temporariamente por POST
  e restaura `N`. Recusa nome ativo já observado na página.
- Confere unidade do formulário e controles publicados `txtNome`,
  `txaDescricao`, `hdnStaIcone`, `selStaIcone`, `sbmCadastrarMarcador`.
  Ignora eventual opção placeholder `value="null"` em `selStaIcone`.
- JSON: unidade, nome, cor, codigo_cor, descricao, previa=true, criado=false;
  `requisicoes` é 3 no caminho frio e 2 com a oferta válida (acrescendo troca
  e restauração quando a vista inicial for `N`). Texto humano indica que
  nenhum marcador foi criado.
- Sem POST de criação nem promessa de gravação.

## Confirmação (`--confirmar`)

- Autorizada em treinamento e produção (`origem_de_treinamento::exigir`).
- Exige catálogo anterior integral e unidade coerente. Além dos limites da
  prévia, recusa nome com controles ou espaços periféricos e descrição com
  CR ou NUL: não normaliza silenciosamente valores sem releitura literal.
- Envia um único POST derivado de `frmMarcadorCadastro`, exige 302 com
  `id_marcador` na mesma instalação (`marcador_alterar` na bancada ou
  `marcador_listar` sem fragmento no SEI real) e relê catálogo + detalhe.
  Em vista `S/N`, garante abertura em `S`, confere em `S` e restaura a vista
  inicial caso fosse `N`.
- JSON de sucesso: unidade, id, nome, codigo_cor, cor/rotulo, descricao,
  criado=true. Falha durante ou após tentativa de POST implica resultado
  incerto: conferir antes de repetir; sem retry automático.

## Evidência

[HTML versionado Todos](https://github.com/franklinbaldo/todos/blob/caabe699bcf13b61b12dc5863638c8d90c0155c1/tests/paginas_reais/marcador_da_unidade_novo.html)
(blob 4128ecfec26072e904347bb7648f10c6e46ea87f) contém 32 opções não vazias
com 31 códigos distintos (Cinza/Cinza Escuro = 2; Preto = 0).
[Oráculo de comportamento](https://github.com/franklinbaldo/todos/blob/caabe699bcf13b61b12dc5863638c8d90c0155c1/src/todos/marcadores.py).
Os cards [UnB](../../cassettes/unb/marcador-ciclo-completo-unb--b24fe5a425ac.md)
e [GO](../../cassettes/go/marcador-ciclo-completo-go--ee16e8e455ef.md)
indexam as ações; os corpos originais foram conferidos no replay offline
da [CI 46183644949](https://github.com/franklinbaldo/ies/actions/runs/46183644949),
HEAD `4b5e9fab`, checkout de composição `dd1d55e6`. O [log nominal](https://github.com/franklinbaldo/ies/actions/runs/46183644949/job/141098585222)
de `cassette_previa_criacao_marcador_unb_go` (filtro `cassette_`) registra
UnB 4/4 e GO 3/3 GETs de cadastro com forma reconhecida e Preto=0;
respectivamente 39/0 listas mistas reconhecidas e 4/0 links consecutivos
lista→formulário. O teste exige GET de cadastro nas duas instalações e
alguma forma reconhecida na UnB; os demais números são observações,
não gates. Não demonstra cadeia original Controle→lista→Novo completa,
identidade de unidade em cada captura nem compatibilidade de escrita.
A suíte Rust oficial abrangeu os E2E loopback sintéticos em Ubuntu
(evidência agregada, não resultado nominal individual). Sem POST real.
