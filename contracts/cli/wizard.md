---
type: CommandContract
title: Assistente de perfil local
operation: perfil.criar
command: ies wizard [--perfil NOME] [--sem-rede]
effect: read
implementation: partial
---

# Assistente de perfil local

`ies wizard` cria, por perguntas no terminal, um perfil em
`~/.ies/<perfil>` pronto para `ies login`, com a senha no
[cofre do sistema operacional](credenciais.md). Na opção de outra
instalação, pode consultar a tela de login (GET sem credenciais) apenas
para listar as siglas de `<select name="selOrgao">`; `--sem-rede` desliga
essa consulta e pede a sigla manualmente. Não há login de teste: a conexão
fica `nao_verificada` até o primeiro `ies login`.

## Perguntas

Perguntas em stderr; respostas, uma por linha, na entrada padrão.

1. A instalação: uma das quatro de treinamento com a conta pública que
   ela mesma publica (UnB, PEN1, Goiás e UFRJ, de
   [credenciais públicas](../../docs/interfaces/credenciais-de-treinamento.md)),
   **outra**, ou a **URL HTTPS da instalação colada diretamente** no
   primeiro prompt. Opção fora da lista que não seja URL é recusa.
2. Só em **outra** (ou URL colada): a URL HTTPS (normalizada se vier com
   `/sip/login.php`, `/sei/controlador.php`, `/controlador.php`,
   `/modulos/...`, consulta ou fragmento), o órgão (escolhido por número
   ou sigla da lista descoberta em `selOrgao`, com fallback manual), o
   usuário, o nome do perfil (padrão: o host) e a senha, pelo terminal
   **sem eco**, como em `ies credenciais salvar`.

`--perfil NOME` escolhe o perfil para qualquer instalação; sem ele, a de
treinamento usa a própria chave (`unb`, `pen1`, `go`, `ufrj`). O perfil
é **um único nome de pasta**: sem `/`, `\`, raiz, prefixo de unidade e
sem começar por `.`. Fora disso, recusa (saída 2 pelo clap com
`--perfil`; `PerfilInvalido` na pergunta), antes de qualquer gravação.

## Efeitos locais, nesta ordem

1. `~/.ies/<perfil>` não pode existir (nem como link): perfil existente é
   `PerfilJaExiste`, sem tocar no cofre nem no disco. Nada é sobrescrito.
2. O cofre é consultado pela chave canônica `(ies:<host>, usuário)`,
   **independente do nome do perfil**. Se a entrada já existe com outra
   senha, o assistente pergunta explicitamente se deve substituir a senha
   do cofre (alertando que afeta outros perfis do mesmo host); sem
   confirmação (`s`/`sim`), recusa `CredencialCompartilhada` antes de
   escrever; se existe com a mesma senha, reutiliza-a sem substituição.
3. O wizard adquire a trava local de edição do cofre e confere novamente
   se a senha existe. Em seguida, reserva a pasta do perfil com criação exclusiva (`0700`).
   Se outra execução já a reservou, retorna `PerfilJaExiste`. Com a
   pasta reservada, salva a senha no cofre se a entrada estava ausente ou
   se a substituição foi confirmada.
4. Na pasta reservada,
   cada arquivo é criado exclusivamente com `0600`: `origem`, `cookie`
   e `url-controle` vazios, `credenciais` sem senha e `ies-config.json`.
5. Se uma gravação falhar, o wizard tenta remover a pasta que reservou
   e desfazer o que alterou no cofre (excluir a entrada que criou ou
   restaurar a senha anterior se a substituiu). Uma credencial reutilizada
   sem alteração nunca é excluída nem reescrita. Falha de compensação é
   `RecuperacaoIncompleta`, que conserva o erro original e o motivo do
   cofre/diretório, sem imprimir senhas. Uma pasta que apareça como link
   ou arquivo no momento da compensação não é apagada.

A criação exclusiva impede que duas execuções instalem o mesmo perfil.
Na mesma pasta pessoal, o wizard mantém a trava do cofre até terminar
a criação do perfil ou a compensação. As edições feitas por
`ies credenciais` nessa pasta pessoal usam a mesma trava. Se receber
`RecuperacaoIncompleta`, inspecione o estado local antes de repetir.

## Saída

```json
{"perfil":"unb","cofre":"ies:sei.treinamento.unb.br",
 "config_file":"/home/p/.ies/unb/ies-config.json",
 "credenciais_file":"/home/p/.ies/unb/credenciais",
 "conexao":"nao_verificada"}
```

Sem `--json`, as mesmas informações, a confirmação quando o perfil ficou
registrado como padrão em `~/.ies/perfil-ativo` (dispensando variáveis de
ambiente para rodar `ies login`) e as linhas a copiar caso queira alternar
entre múltiplos perfis: `export IES_CONFIG_FILE=…` e
`export IES_CREDENCIAIS_FILE=…` (sh, bash, zsh), `$env:IES_CONFIG_FILE = …`
e `$env:IES_CREDENCIAIS_FILE = …` (PowerShell) e `set "IES_CONFIG_FILE=…"` e
`set "IES_CREDENCIAIS_FILE=…"` (Prompt de Comando `cmd`), cada caminho entre
aspas com o escape do próprio shell: espaço, `$`, crase e aspas no caminho
continuam dado, nunca comando. Nenhum script é gravado. Nunca a senha.

## Falhas tipadas

Saída 1 com mensagem explicativa em português no stderr para cada variante
de `ErroWizard`: `PastaPessoalDesconhecida`,
`EntradaEncerrada`, `EntradaIlegivel`, `OpcaoInvalida`,
`OrigemNaoReconhecida`, `OrgaoVazio`, `UsuarioVazio`, `PerfilInvalido`,
`PerfilJaExiste`, `PerfilNaoConsultado`, `CredencialCompartilhada`,
`RecuperacaoIncompleta`, `Senha(ErroCredenciais)`,
`EdicaoDoCofre` (falha na trava local),
`Cofre(ErroCofre)` ([cofre](credenciais.md#falhas-tipadas)),
`Gravacao(FalhaDaGravacao)` e
`Configuracao(ErroGravacaoDaConfiguracao)`. Sem cofre utilizável
(servidor, CI), o assistente falha sem instalar um perfil. Monte o perfil à
mão com `senha=` no arquivo `0600` e `ies setup`.
