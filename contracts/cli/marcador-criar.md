---
type: Contract
title: Prévia experimental de criação de marcador
description: Observação GET do formulário de criação e da cor publicada, sem submissão
---

# `ies marcador criar --nome N --cor C [--descricao D] [--confirmar]` (#880)

Fatia experimental da gestão de marcadores da unidade, não de sua aplicação
ao processo. Usa a sessão já existente sem relogin ou troca de unidade.

- `--confirmar` é recusado antes de abrir arquivos de acesso ou rede.
- Sem confirmação: nome não vazio (limite 50 unidades UTF-16), descrição
  opcional (limite 250, hipótese de comprimento conforme JS publicado),
  rótulo de cor literal oferecido pelo formulário.
- GET Controle → catálogo misto publicado → botão Novo publicado
  (`marcador_cadastrar`), com links relativos assinados da mesma instalação.
  Botões Novo idênticos repetidos são uma oferta; divergência é recusa.
  Não alterna/restaura filtro nem percorre páginas. Recusa nome ativo já
  observado na página; ausência não prova unicidade global.
- Confere unidade do formulário e controles publicados `txtNome`,
  `txaDescricao`, `hdnStaIcone`, `selStaIcone`, `sbmCadastrarMarcador`.
  A cor é selecionada pelo rótulo e conserva o código literal (inclusive 0).
  Dois rótulos distintos podem ter o mesmo código; não afirmar que são
  distintos após eventual gravação.
- JSON: unidade, nome, cor, codigo_cor, descricao, previa=true, criado=false,
  requisicoes=3. Texto humano indica que nada foi criado.
- Sem POST, payload, escrita, migration ou promessa de aceitação pelo SEI.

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
