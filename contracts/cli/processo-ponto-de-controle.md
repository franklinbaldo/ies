---
type: Contract
title: Alterar ponto de controle de um processo
description: Seleciona ou retira um ponto oferecido na unidade e relê o histórico
---

# Alterar ponto de controle de um processo

```sh
ies --json processo ponto-de-controle NUP --ponto ID_OU_ROTULO
ies --json processo ponto-de-controle NUP --ponto ID_OU_ROTULO --confirmar
ies --json processo ponto-de-controle NUP --retirar --confirmar
```

Use um ID literal ou um rótulo completo que identifique uma única opção da lista.
O comando padrão mostra uma prévia. Para conferir a unidade, passe
`--unidade SIGLA` antes de `processo`.
A confirmação está disponível em treinamento, produção e no anti-IES quando
a unidade oferece pontos de controle (`PontosDeControleNaoOferecidos` caso contrário).

O envio usa o formulário publicado para o mesmo processo e a mesma unidade.
Após o redirecionamento esperado, o IES relê a tela de gerenciamento. A
seleção, a nova linha no topo do histórico e a preservação das linhas
anteriores precisam coincidir. Se o estado solicitado já estiver selecionado,
o comando retorna `sem_alteracao` sem enviar o formulário.

A resposta JSON inclui `nup`, `id_procedimento`, `unidade`, `ponto_anterior`,
`ponto_solicitado`, `estado` e `requisicoes`. O ponto sem seleção é `null`.

A [gravação da UFRJ](../../cassettes/ufrj/processo-ponto-de-controle-ufrj--5fb44c4e6a8b.md)
preserva os formulários, os redirecionamentos e as releituras de seleção e
remoção. Validado ao vivo na `ufrj` (seleção e retirada com releitura) e
recusa fechada nas unidades sem pontos configurados (`pen1..pen4`, `go`;
`unb` `NOT_RUN`) em 2026-12-12; uso em produção liberado.
