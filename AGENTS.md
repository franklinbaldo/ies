---
type: Instructions
title: Instruções para contribuir com o IES
description: Desenvolvimento, integração e operação da CLI Rust para o SEI
---

# Contribuir com o IES

O IES é uma CLI experimental para o SEI Web. Consulte o [contrato da CLI](contracts/cli.md) e use o Todos como referência de comportamento.

## Desenvolver e integrar

- Em trabalho paralelo, parta de `origin/main` atualizada e mantenha código, testes e documentação no checkout da sua branch.
- Corrija a mesma PR até passar nos checks do commit atual e integre por squash. Draft é opcional. A [política de CI](docs/ci.md) indica os checks aplicáveis.
- Limite arquivos de texto a 20.000 bytes, exceto arquivos `.lock`. Divida por responsabilidade.

## Validar

- Para uma capacidade Web nova, use uma [cassette verificada](docs/cassettes.md) ou grave primeiro o fluxo no SEI de treinamento. Uma instalação basta para a primeira fatia. Use a mesma gravação no IES e no anti-IES. [Ciclo de cassettes](docs/anti-ies/ciclo-cassettes.md)
- Derive campos e links da tela servida. Valide a regressão na CLI e use o replay aplicável. Registre cenário, instalação, commit e resultado. Identifique a evidência como bancada, replay ou ensaio no SEI e marque provas pendentes como `NOT_RUN`.
- Ao alterar imports, tipos ou reexports, confira os consumidores, inclusive em testes. Se o ambiente local não compilar Rust, use o CI para compilar e testar.
- Atualize o contrato quando mudar a saída ou o comportamento público. Use OKF nos contratos, cassettes e relatórios de validação.

## Operar o SEI

- Trabalhe em instalações autorizadas de treinamento ou homologação. Mantenha credenciais, URLs assinadas e tokens em armazenamento privado, fora de argumentos, logs, saídas, fixtures e commits.
- Confira os efeitos de cada requisição, inclusive GET. Escritas exigem prévia, `--confirmar`, uma execução e releitura independente. Se a releitura falhar, preserve a incerteza sobre o efeito.
- Reuse a sessão e colha links das telas que já precisa ler. Confira instalação, geração, unidade e identidade antes de usar a oferta guardada. Se a resposta contradisser a oferta, descarte-a e recupere pelo caminho normal. Passe ao formulário a unidade já conferida quando ele a publicar.
- Compare o mesmo resultado com e sem índice, incluindo a entrada sem `infra_hash` quando documentada. Conte cada tentativa e redirecionamento. Na [matriz de requisições](docs/performance/matriz-requisicoes.md), acrescente cenário, contagem e evidência à linha da operação. Rode `uv run --no-project python -m unittest discover -s scripts -p test_matriz_requisicoes.py`.
