---
type: Instructions
title: Instruções para contribuir com o IES
description: Desenvolvimento, integração e limites de operação da CLI Rust para o SEI
---

# Contribuir com o IES

O IES é uma CLI experimental que opera o SEI pela interface Web. O [contrato
da CLI](contracts/cli.md) descreve os comandos. Use o Todos como referência
de comportamento. Consulte a [fila do projeto](https://github.com/franklinbaldo/ies/issues/56)
e a [validação externa](https://github.com/franklinbaldo/ies/issues/583).

## Trabalhar e integrar

- Faça mudanças pequenas e use a mesma PR até concluir a fatia. Atualize a
  branch quando houver conflito ou quando mudanças na base afetarem o resultado.
- Coordene alterações concorrentes. O autor ou um mantenedor autorizado pode
  corrigir a PR existente e executar novamente os checks aplicáveis.
- Em uma frente paralela, comece pela `origin/main` atualizada. Faça
  código, testes e documentação no checkout da sua branch.
- Draft é opcional. Integre por squash quando os checks aplicáveis ao commit
  atual passarem. Use a [política de CI](docs/ci.md) para escolher a validação.
- Use as fichas em `team/`, o Cafezinho e as memórias quando ajudarem a
  coordenação. Registre descobertas relevantes na issue ou na PR.
  As fichas e os exemplos de automação seguem este guia e a política de CI.
- Mantenha arquivos de texto com até 20.000 bytes, exceto arquivos `.lock`.
  Divida arquivos grandes por responsabilidade. A partir de cerca de 16.000
  bytes, avalie se convém dividir na mesma PR.

## Desenvolver a partir de uma cassette

Para uma capacidade Web nova, comece com uma sessão em uma instalação
autorizada de treinamento cuja versão ofereça o fluxo. Reuse uma cassette
verificada se ela já demonstrar a capacidade. Caso contrário, execute o
fluxo pela interface do SEI, manualmente se necessário, e grave a sessão
antes de implementar. Uma instalação basta para a primeira fatia.

Use a mesma cassette para desenvolver o comando no IES e reproduzir o
comportamento no anti-IES. Veja o [ciclo de cassettes](docs/anti-ies/ciclo-cassettes.md)
para coleta, replay e verificação de estado.

## Validar comportamento

- Use os [contratos](contracts/cli.md) e as [cassettes](docs/cassettes.md)
  para orientar mudanças Web. Derive campos, ações e URLs da estrutura que
  o servidor publica. Cada captura comprova apenas o cenário observado.
- Teste a regressão no nível que a demonstra. Para mudanças de fluxo Web,
  execute o binário real e o replay pertinente quando houver captura.
  Use anti-IES e SQLite compartilhado quando precisar comprovar uma
  transição de estado. Documente hipóteses sem captura.
- Registre cenário, instalação, SHA e resultado quando certificar uma
  capacidade. Simulação, replay original e ensaio em treinamento são
  evidências distintas. Use `NOT_RUN` para provas pendentes.
- Atualize o contrato público quando mudar o comportamento exposto.
  Use OKF para contratos, cassettes, evidências e documentos que participam
  dessa base. Markdown comum serve para os demais textos.
- Preserve regressões existentes ou substitua-as por testes equivalentes.
  Documente o motivo quando precisar ignorar um teste.
- Ao mover ou reexportar tipos, funções ou imports Rust, procure os
  consumidores nos módulos filhos e nos testes. Confira os tipos usados
  em `derive` e os imports exclusivos de `#[cfg(test)]`. Rode a
  formatação e o teste focal antes de publicar, quando o ambiente permitir.
  Se o Windows estiver sem `link.exe`, faça as verificações independentes
  do linker e use o CI para compilar e testar. Registre o que rodou em
  cada ambiente.
- Ao atualizar a matriz, acrescente cenários à linha existente da operação.
  Rode `uv run --no-project python -m unittest discover -s scripts -p test_matriz_requisicoes.py`.
- Ao testar reuso, compare o mesmo resultado com e sem a entrada no índice
  e verifique qual requisição saiu. Cubra também a recuperação de uma
  entrada que a resposta contradiz. Quando o formulário publicar a
  unidade, passe a unidade já conferida ao leitor do formulário.

## Operar o SEI

- Agentes usam apenas instalações autorizadas de treinamento ou homologação.
  Para usuários, documente o suporte e as permissões por operação e instalação.
  Uma instalação indisponível fica registrada como `NOT_RUN`.
- Preserve cookies, senhas, URLs assinadas e tokens em armazenamento local
  privado com permissões adequadas à plataforma. Mantenha esses dados fora de
  argumentos, logs, saídas, fixtures e commits.
- Confira os efeitos de cada requisição, inclusive GET. Para escrever, exija
  prévia, `--confirmar`, uma única execução e verificação independente por
  releitura. Preserve a incerteza quando a releitura falhar e evite
  repetir automaticamente a escrita.
- Em cada capacidade, reduza as requisições reaproveitando a sessão e os
  links já publicados pelo SEI na mesma instalação, geração e unidade.
  Colha links de telas que a operação já precisa ler e consulte o índice
  automaticamente. Confira no SEI a tela e o estado exigidos pela operação.
  Compare também as entradas sem `infra_hash` documentadas para a operação
  e conte o redirecionamento. Registre o aceite por forma e instalação.
  Ao otimizar um fluxo, compare a contagem de requisições com e sem índice.
  Registre o cenário e a evidência na [matriz de requisições](docs/performance/matriz-requisicoes.md).
  Preserve erros relevantes, identidades opacas e campos opcionais.
