---
type: Project
title: IES
description: CLI Rust para operar o SEI pela interface Web
---

# IES

O IES é uma CLI experimental para consultar processos, documentos e
caixas de unidade no Sistema Eletrônico de Informações (SEI). Também
implementa operações de cadastro, tramitação e blocos com cobertura
variável por instalação. Execute o binário na sua máquina com uma conta
da instalação em que você tem acesso.
[Contrato da CLI](contracts/cli.md) ·
[Matriz de capacidades](docs/matriz-derivacao-cli.md)

## Instalar

Com Rust e Cargo, instale o executável a partir deste repositório.

```sh
cargo install --locked --path . --bin ies
ies --help
```

Com um wheel correspondente ao seu sistema, execute o mesmo binário
com `uvx`. Substitua `CAMINHO_DO_WHEEL` pelo caminho do arquivo `.whl`.

```sh
uvx --from CAMINHO_DO_WHEEL ies --help
```

O workflow de wheels gera os arquivos por plataforma. O guia de
instalação explica como baixá-los e como usar `uvx` a partir do Git.
[Guia de instalação](docs/instalacao-uvx.md) ·
[Build de wheels](.github/workflows/wheel-uvx.yml)

## Entrar no SEI e consultar

1. Execute `ies wizard` para criar um perfil local. Escolha a instalação
   e informe as credenciais quando solicitadas. O assistente usa o cofre
   do sistema para a senha.
2. Copie para seu terminal as duas variáveis de ambiente que o assistente
   imprime. Ele mostra a sintaxe para PowerShell e para shells como Bash.
3. Execute os comandos no mesmo terminal para autenticar e consultar a
   unidade ativa.

   ```sh
   ies login
   ies --json unidade atual
   ies --json unidade listar-processos
   ```

Se você já mantém os arquivos privados de origem, cookie e URL do
Controle, registre seus caminhos absolutos com `ies setup`.
[Assistente de perfil](contracts/cli/wizard.md) ·
[Configuração manual](contracts/cli.md) ·
[Login e sessão](contracts/cli/sessao-login.md)

## Encontrar um processo ou documento

Para partir da caixa da unidade, execute `ies unidade painel` e abra a
lista de recebidos ou gerados indicada no painel. Use o comando junto ao
NUP para abrir o processo. No processo, consulte a situação, o último
andamento lido e os comandos de leitura dos documentos.

Use a descrição para pesquisar processos e o nome na árvore para
pesquisar documentos externos. Troque os textos pelos critérios da
consulta.

```sh
ies --json processo buscar --descricao "solicitação"
ies --json documento buscar --tipo-documental externos --nome-na-arvore "relatório"
```

Use `--pagina 2` quando o resultado tiver uma segunda página. Consulte
`--help` para ver as opções de cada comando. A matriz registra os
filtros e combinações conferidos por instalação.
[Pesquisa de processos](contracts/cli/processo-buscar.md) ·
[Pesquisa de documentos](contracts/cli/documento-buscar.md) ·
[Matriz de capacidades](docs/matriz-derivacao-cli.md)

## Consultar e acompanhar blocos

Com a sessão ativa, liste os blocos de assinatura da unidade e consulte
um número retornado pela lista.

```sh
ies --json bloco listar --tipo assinatura
ies --json bloco NUMERO
```

Substitua `NUMERO` pelo número do bloco na lista. A lista mostra estado e
descrição de cada bloco. O detalhe mostra a quantidade de documentos.
Use `--unidade` antes de `bloco` para exigir que a sessão esteja na unidade
especificada. Uma página parcial permite verificar apenas os blocos que ela
exibe.
[Lista](contracts/cli/bloco-listar.md) · [Detalhe](contracts/cli/bloco-obter.md)

O índice de comandos reúne criação, inclusão, configuração de destino,
disponibilização, cancelamento, devolução, conclusão, reabertura e exclusão.
As confirmações de disponibilização, devolução e exclusão de bloco vazio
estão disponíveis na bancada. Consulte o contrato da operação antes de
confirmar. [Índice de comandos](contracts/cli.md)

## Testar e ampliar capacidades

O anti-IES reproduz localmente interações observadas no SEI. Os testes
ponta a ponta executam a CLI real contra o anti-IES e usam SQLite para
conferir efeitos entre operações. A matriz registra separadamente os
testes de bancada, o replay de respostas originais e os ensaios em
instalações de treinamento.
[Ciclo de cassettes](docs/anti-ies/ciclo-cassettes.md) ·
[Catálogo de cassettes](docs/cassettes.md) ·
[Índice de evidências](docs/evidencias.md)

Para comparar o tráfego HTTP por comando ou por sequência de comandos,
consulte a [matriz de requisições](docs/performance/matriz-requisicoes.md)
e as [medições de jornadas](docs/performance/matriz-requisicoes-jornadas.md).
O [mapa de estados do IES](docs/arquitetura/estados-do-ies.md) indica onde
cada fluxo valida uma transição, recomeça ou interrompe a operação.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace --all-targets
```

Para desenvolver um fluxo Web, comece pela gravação de uma instalação
de treinamento. Se uma cassette já demonstra o cenário, use-a para
testar a CLI e a reprodução no anti-IES.
[Instruções de contribuição](AGENTS.md) ·
[Política de CI](docs/ci.md) ·
[Documentação empírica do SEI](docs/como-o-sei-funciona/README.md)
