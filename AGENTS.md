---
type: Instructions
title: Instruções para contribuir com o IES
description: Desenvolvimento, validação e operação da CLI para o SEI
---

# Contribuir com o IES

- Em trabalho paralelo, use uma branch e um checkout por tarefa a partir de `origin/main`. Integre quando passarem os checks aplicáveis ao commit da PR. [Política de CI](docs/ci.md)
- Limite cada arquivo de texto a 20.000 bytes, exceto arquivos `.lock`. Divida por responsabilidade.
- Se mudar a interface pública, atualize o [contrato da CLI](contracts/cli.md).

## Validar capacidades Web

- Para uma capacidade nova, comece com uma cassette verificada de uma instalação de treinamento. Use a mesma gravação para validar o IES e o anti-IES pela CLI. [Ciclo de cassettes](docs/anti-ies/ciclo-cassettes.md)
- Derive campos e links da tela servida. Registre a origem de cada prova e as validações pendentes conforme o ciclo de cassettes.
- Reuse a sessão e os links encontrados durante a navegação. Antes de usar um link do índice, confirme instalação, geração da sessão, unidade e identidade do alvo. Se a resposta contradisser esses dados, descarte a entrada e volte ao caminho normal.
- Se mudar a navegação, compare a mesma operação com e sem índice, incluindo a entrada sem `infra_hash` quando documentada. Registre cenário, contagens e evidência na [matriz de requisições](docs/performance/matriz-requisicoes.md).

## Operar o SEI

- Use instalações autorizadas de treinamento ou homologação. Mantenha credenciais, URLs assinadas e tokens fora de argumentos, logs, saídas, fixtures e commits.
- Verifique se a ação altera estado, inclusive quando usa GET. Para uma escrita, faça a prévia, execute uma vez com `--confirmar` e verifique o efeito por releitura independente. Se a releitura falhar, informe que o efeito segue sem confirmação.
