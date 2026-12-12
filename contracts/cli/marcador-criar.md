---
type: Contract
title: Prévia e criação de marcador da unidade
description: Prévia GET sem escrita e criação confirmada liberada após validação em treinamento
---

# `ies marcador criar --nome N --cor C [--descricao D] [--confirmar]` (#880)

Gestão de marcadores da unidade (não da aplicação ao processo). Usa a
sessão já existente sem relogin ou troca de unidade.

## Prévia (sem `--confirmar`)

- Sem confirmação: nome não vazio (limite 50 unidades UTF-16), descrição
  opcional (limite 250, hipótese de comprimento conforme JS publicado),
  rótulo de cor literal oferecido pelo formulário.
- GET da oferta `marcador_listar` guardada para a mesma sessão e unidade, ou
  GET Controle → catálogo publicado (com filtro `hdnMarcadoresFiltro` S/N no SEI
  real ou vista mista na bancada) → botão Novo publicado (`marcador_cadastrar`)
  quando não há oferta válida. Links relativos assinados permanecem vinculados
  à mesma instalação. Botões Novo idênticos repetidos são uma oferta;
  divergência é recusa. Não alterna/restaura filtro na prévia. Recusa nome
  ativo já observado na página; ausência não prova unicidade global.
- Confere unidade do formulário e controles publicados `txtNome`,
  `txaDescricao`, `hdnStaIcone`, `selStaIcone`, `sbmCadastrarMarcador`.
  A cor é selecionada pelo rótulo e conserva o código literal (inclusive 0).
  Dois rótulos distintos podem ter o mesmo código; não afirmar que são
  distintos após eventual gravação.
- JSON: unidade, nome, cor, codigo_cor, descricao, previa=true, criado=false;
  `requisicoes` é a contagem observada. Texto humano indica que nada foi criado.
- Sem POST, payload, escrita, migration ou promessa de aceitação pelo SEI.

## Confirmação (`--confirmar`)

- Liberada para produção (`Escrita::MarcadorCriar`) após ensaios ao vivo
  aprovados em `pen1`, `pen2`, `pen3`, `pen4`, `ufrj` e `go` (`unb`
  `NOT_RUN`; ver [registro vivo](../../docs/validacao-live/2026-12-12-promocao-capacidades-treinamento.md)).
- Exige catálogo anterior integral e unidade coerente. Além dos limites da
  prévia, recusa nome com controles ou espaços periféricos e descrição com
  CR ou NUL: não normaliza silenciosamente valores sem releitura literal.
- Envia um único POST derivado do formulário (`hdnStaIcone`, `txtNome`,
  `txaDescricao`, ocultos do formulário e `sbmCadastrarMarcador`) e faz GET
  independente do catálogo posterior e GET do detalhe publicado. Não segue
  Location nem repete POST.
- O retorno (`marcador_listar&...id_marcador=ID#ID-ID` no SEI real ou
  `marcador_alterar&id_marcador=ID` na bancada) fornece o ID candidato.
  Exige exatamente um ID novo ativo, igual ao retorno, preservação das linhas
  anteriores na projeção do catálogo e releitura do detalhe vinculado ao ID,
  com unidade, nome, código literal de cor e descrição conferidos.
- JSON de sucesso: unidade, id, nome, codigo_cor, descricao, rotulo,
  criado=true, `requisicoes`. Falha durante ou após tentativa de POST implica
  resultado incerto: conferir antes de repetir; não emitir recibo de sucesso
  nem inferir ausência de escrita. Sem retry automático.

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
