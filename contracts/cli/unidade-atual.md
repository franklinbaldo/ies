---
type: CommandContract
title: Unidade exibida no Controle de Processos
operation: unidade.atual
command: ies unidade atual
effect: read
implementation: partial
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
---

# Unidade exibida no Controle de Processos

`ies unidade atual` apresenta o rótulo da unidade ativa publicado em
`lnkInfraUnidade` no HTML da tela Controle de Processos do SEI Web.
Com a sessão ativa, o comando realiza **um GET autorizado** da mesma
página que `ies unidade listar-processos` usa.

Não consulta outras unidades, não identifica a unidade por ID administrativo
e **não altera** a unidade ativa da sessão. Não percorre paginação para
identificar o rótulo. Com `--unidade`, exige que o texto exibido
coincida literalmente com o esperado; não normaliza a sigla.

A saída JSON contém `unidade_exibida` e
`origem: "controle_de_processos"`. Ausência do marcador no HTML
falha com `identificacao_da_unidade_ausente_no_controle`;
configuração de sessão ausente também falha explicitamente.

A evidência é derivada da primeira resposta da
[caixa da unidade](../evidencias/unidade-atual.md); não comprova
a lista integral de unidades oferecidas ao usuário nem a troca.

## Controle Web verificável (Refs #57, #56)

O marcador `lnkInfraUnidade` isolado não comprova que a resposta é o
Controle de Processos: uma página de login ou HTML não relacionado
pode incluí-lo. Antes de apresentar a unidade, interpretar a mesma
tela com as tabelas `tblProcessosRecebidos` e `tblProcessosGerados`
reconhecidas pelo parser da caixa, conferindo duplicatas, legendas e
identidade. Se uma tabela estiver ausente, falhar com o subcódigo
Rust tipado `tabela_ausente`; não publicar uma unidade extraída de
página não verificada. `--unidade` ainda compara o rótulo exato.

Se a consulta detectar uma sessão encerrada, o IES tenta renová-la com
as credenciais configuradas. Quando este comando renova a sessão,
apresenta a unidade que o Controle do login acabou de confirmar. Se
outro comando já renovou a sessão, consulta o Controle com a sessão
nova. O JSON inclui `requisicoes` com o total do comando nesses caminhos. Consulte as
[jornadas de renovação](../../docs/performance/matriz-requisicoes-jornadas.md).
Antes de consultar o Controle, o IES tenta compartilhar a trava local
da sessão, quando o arquivo já existe. Se outro comando estiver fazendo
login ou trocando a unidade sob a trava, a leitura termina com saída 1 e
`AtualizacaoDaSessaoEmAndamento`, sem fazer pedidos. Aguarde o outro
comando e tente novamente. Em uma sessão sem arquivo de trava, a leitura
continua usando o retrato local. Quando um GET detecta sessão vencida,
a trava da leitura é liberada antes da tentativa de renovar.

A verificação se limita à estrutura da resposta exibida.
Validação de efeitos live por instalação continua pendente.
