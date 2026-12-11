---
type: Policy
title: Integração contínua do IES
description: Checks automáticos por mudança e replay de cassettes sob demanda
---

# Integração contínua

O [CI rápido](../.github/workflows/ci-rapido.yml) verifica o limite de
20.000 bytes por arquivo texto, exceto arquivos `.lock`, e o OKF em
abertura e atualização de PRs, incluindo drafts. O README e a documentação geral em `docs/` aceitam Markdown comum.
Os contratos, as cassettes e os relatórios de validação continuam no OKF.
O CI rápido também confere a cobertura da matriz de requisições,
as fontes locais e as âncoras de linha.

O [workflow Rust](../.github/workflows/ci-rust.yml) roda nas PRs que
alteram código, testes, scripts, cassettes ou configuração relevante.
Ele verifica formatação, Clippy e a suíte Rust do workspace. Mudanças
apenas de documentação passam pelo CI rápido. O estado Draft indica que
a PR está em preparação e pode permanecer assim enquanto os checks rodam.

## Replay de cassettes

Para uma mudança Web com teste de acervo aplicável, execute o
[replay focal](../.github/workflows/replay-focal.yml) na branch da PR, informando um
filtro que identifique os testes ignorados de replay pertinentes. Vincule o
run do commit proposto na PR. Um filtro sem testes é erro.

Para diagnosticar uma bancada da CLI no Linux, informe também o alvo Cargo.
O workflow roda o teste selecionado e mostra a saída do teste, inclusive
contagens e trilhas que a bancada imprimir. Os checks da PR continuam
executando a suíte completa.

```sh
gh workflow run replay-focal.yml --ref minha-branch \
  -f alvo_cli=aies_processo_enviar_cli -f filtro=bdd_333_custo
```

Use o [CI de acervo](../.github/workflows/ci.yml) para executar a suíte
completa e gerar o binário Linux. Use essa execução para verificação ampla, investigação ou
preparação de release. Os jobs usam cassettes verificadas e rodam sem
sessão no SEI.

Para transições complementares ainda sem captura, use teste sintético
e registre a lacuna de evidência. Para capacidades novas, grave primeiro
uma sessão conforme o [ciclo de cassettes](anti-ies/ciclo-cassettes.md). Execute regressões existentes que cubram o caminho
afetado. Veja o [ciclo de cassettes](anti-ies/ciclo-cassettes.md).

## Merge e release

No commit que será integrado, confira que `Tamanho e OKF` foi concluído
com sucesso. Quando a mudança acionar o workflow Rust, confira também
o job `testes`. Um check pode demorar a aparecer na PR. Aguarde os jobs
aplicáveis pelo nome antes de integrar por squash.
Atualize a branch quando houver conflito ou quando a mudança da base
afetar a validação. Use `prek` localmente para executar os hooks relevantes.

Os [wheels](../.github/workflows/wheel-uvx.yml) e a
[publicação](../.github/workflows/release-uvx.yml) têm workflows próprios.
A política de credenciais e ensaios em treinamento está no
[AGENTS.md](../AGENTS.md).
