---
type: Instructions
title: Instruções para contribuir com o IES
description: Desenvolvimento, validação e operação da CLI para o SEI
---

# Contribuir com o IES

- Para uma PR nova, atualize `origin/main` com `git fetch origin main` e
  use `origin/main` como base explícita do worktree. Confirme o commit
  de base antes de alterar ou auditar o código.
- Limite cada arquivo de texto a 20.000 bytes, exceto arquivos `.lock`. Divida por responsabilidade. Quando PRs em paralelo alterarem o mesmo arquivo, confira o tamanho na árvore resultante da integração.
- Se mudar a interface pública, atualize o [contrato da CLI](contracts/cli.md).
- Integre quando passarem os checks aplicáveis da [política de CI](docs/ci.md). Ao alterar Rust, rode `cargo clippy --locked --workspace --all-targets -- -D warnings` se o ambiente local permitir. Para rodar uma bancada CLI no replay focal, informe o arquivo de integração em `alvo_cli` (sem `.rs`) e o nome do teste em `filtro`. Sem `alvo_cli`, o workflow executa os testes de replay do binário marcados com `#[ignore]` para rodar com o acervo. Mantenha testes sintéticos autossuficientes na suíte normal. O job Rust também roda o Clippy sobre o código de produção e os testes. Use um tipo nomeado quando funções compartilham um retorno com tuplas aninhadas.
- Ao construir um erro em teste sintético, use a variante que o fluxo real devolve. Confira a declaração do enum e um ponto que produz o erro antes de gravar a asserção.
- Se um agente já verificou que a compilação local falha por falta de linker ou espaço, compartilhe esse resultado com os demais agentes e valide no CI Linux. Reserve a compilação local para quando o ambiente mudar. Para liberar espaço, remova apenas artefatos de compilação que a rodada criou.
- Ao mover um helper de teste para um módulo filho, confira a visibilidade exigida por cada reexportação. Um item `pub(super)` do filho só é acessível no módulo pai e seus descendentes.
- Ao adicionar uma migração do iesei, atualize `crates/iesei/tests/support/versao_banco_cassettes.rs` e rode `uv run --no-project python scripts/versao_cassettes.py`.

## Capacidades Web

- Para uma capacidade nova, comece com uma cassette verificada de treinamento. Valide o IES e o anti-IES pela CLI conforme o [ciclo de cassettes](docs/anti-ies/ciclo-cassettes.md).
- Reuse a sessão e os links oferecidos pelo SEI. Valide instalação, sessão, unidade e alvo antes de usar um link do índice. Se ele falhar nessa validação, descarte-o e retome a navegação normal.
- Em uma leitura que renova a própria sessão, aproveite a tela do Controle já recebida no login quando ela servir à operação. Use a tela só se URL e cookie coincidirem com o retrato da sessão reaberto pelo comando. Se outro processo renovou a sessão ou a lista oferecida já foi recusada, consulte um Controle fresco. Ao medir uma lista após relogin, compare com e sem índice: o próprio login já pode ter guardado a oferta no SQLite.
- Se uma resposta desmentir um link do índice, passe a URL consultada para `esquecer_link_lido`. Assim uma oferta publicada por outro comando continua disponível.
- O índice guarda URLs absolutas. Antes de usar um validador de links relativos, confira a base da instalação e passe só o caminho e a consulta esperados pelo validador.
- Reserve `ler_tela_via` para o Controle. Para um destino publicado, confira a ação e o escopo e use `ler_tela_contada` ou, com transporte injetado, `decodificar_tela_get`.
- Se mudar a navegação, meça o efeito e atualize a linha da operação na [matriz de requisições](docs/performance/matriz-requisicoes.md). Reúna as variantes de sessão, índice e unidade nessa linha e rode `uv run --no-project python scripts/test_matriz_requisicoes.py` antes de publicar.
- Na matriz, diferencie o subtotal do transporte da jornada completa da CLI. Conte abertura, escrita e releitura pela trilha observada. Ao testar uma jornada, colete as trilhas de todas as etapas antes de comparar os totais. Se a trilha ficar em um `Mutex`, leia-a uma vez após encerrar os ouvintes e calcule os totais a partir da mesma cópia. Em caso de divergência, mostre as contagens e ações HTTP de cada etapa. Se a bancada executar um comando extra para validar o estado final, delimite a trilha da operação para que essa consulta conte apenas quando fizer parte da jornada medida.
- Se uma mudança ampliar o reúso, compare a mesma jornada antes e depois com a mesma configuração e o mesmo estado inicial do índice. Registre à parte o efeito de ligar o índice. Atribua a economia à etapa em que a requisição deixa de ocorrer. Ao alterar um helper de navegação, procure todos os chamadores e meça os comandos cujo percurso mudou. Busque a ação HTTP nas outras bancadas para encontrar asserções de contagem afetadas pelo mesmo percurso.
- Em testes de reúso pela CLI, confira o ambiente efetivo de cada subprocesso, inclusive se o ajudante da bancada define `IES_SEM_INDICE` para aquele comando. Use uma URL fictícia do Controle com a unidade numérica das ofertas e compare as trilhas com o índice desligado e ligado. Ao estender uma bancada, confira o estado que ela já prepara, o contrato da CLI e o formato do recibo JSON.
- Se faltar uma requisição no roteiro da bancada, confira o erro da CLI antes de aguardar o servidor. Uma tela incompleta pode falhar na validação antes de disparar o próximo POST. Reuse uma fixture que já passe pelo leitor da tela e mostre o erro da CLI junto da trilha do teste sintético.
- Ao simular sessão expirada, recuse o cookie antigo até completar o relogin. Uma recusa isolada pode acionar descoberta alternativa e deixar a mesma sessão seguir válida na bancada.
- Nos testes anti-IES, ponha `IES_INDICE_FILE` em um subdiretório inicialmente ausente da pasta privada temporária (por exemplo `indice/ies.sqlite3`); o IES não habilita o índice se a pasta existente não for privada.
- Se a bancada anti-IES abre um processo pelo NUP, registre o processo com o mesmo ID e unidade da árvore esperada. Registre também os documentos que a CLI deve ler. Os dados da pesquisa documental podem existir sem o cadastro do processo. Para simular o Controle que o login devolve, reutilize uma bancada que já passa pelo leitor do Controle. Ao adaptar uma bancada, preserve a estrutura que o leitor reconhece, incluindo classes da linha do processo, atributos `type=hidden` e a disposição das declarações `Nos[i]` no JavaScript.
- Em trilhas HTTP, identifique o POST mutador pela ação; busca e filtro também podem usar POST.
- Antes de eliminar o GET de uma tela, confirme na cassette em qual resposta o SEI publicou o link ou formulário necessário. Se a oferta só aparece na tela que você queria pular, mantenha essa leitura. Antes de acrescentar uma oferta na bancada anti-IES, confira se o renderizador já a publica pela função compartilhada. Duas cópias do mesmo link deixam a oferta ambígua. Corrija o ponto de geração no simulador e preserve a validação do IES. Se o anti-IES omitir `infra_sistema` ou `infra_unidade_atual` que a gravação publica no link ou no formulário, reproduza o campo na bancada; quando o leitor também exige a sigla da unidade no HTML, reproduza-a (por exemplo, `lnkInfraUnidade` na lista de prazos). Se o acervo mostrar telas com e sem o campo, ensaie as duas formas e confirme de onde vem o escopo em cada uma.

## Ensaios no SEI

- Ao revisar a interpretação de um ensaio anterior, confira o commit que produziu o binário e a trilha registrada. Compare com o commit que introduziu o comportamento em questão. Registre otimizações posteriores na matriz com a evidência correspondente.
- Use instalações autorizadas de treinamento ou homologação. Mantenha credenciais, URLs assinadas e tokens fora de argumentos, logs, saídas, fixtures e commits.
- Identifique se a ação altera estado, inclusive quando usa GET. Para uma escrita, faça a prévia, confirme uma vez com `--confirmar` e releia o estado de forma independente. Se a releitura falhar, informe que o efeito segue sem confirmação.
- Ao reconciliar uma escrita, preserve a validação explícita do SEI como recusa, mesmo se a releitura mostrar o estado desejado. Guarde as observações de cada destino quando outra releitura falhar.
