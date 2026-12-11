# Requisições de sessão, índice e repositório

As contagens seguem os critérios da [matriz de requisições](matriz-requisicoes.md).

Em um banco WAL já migrado, a CLI pode ler uma oferta assinada confirmada
enquanto outra conexão mantém uma escrita pendente. [Teste de contenção do índice](../../src/indice_local/tests/contencao.rs)

| Operação | Cenário | HTTP ao SEI | Fonte |
| --- | --- | --- | --- |
| `indice.caminho` | Descoberta do caminho do banco | 0 | [Contrato](../../contracts/cli/indice-caminho.md) |
| `indice.consultar` | Referência do Todos | — | [Evidência](../../contracts/evidencias/indice-consultar.md) · sem comando equivalente |
| `indice.resumo` | Referência do Todos | — | [Evidência](../../contracts/evidencias/indice-resumo.md) · sem comando equivalente |
| `perfil.criar` | Assistente de perfil local | 0 | [Contrato](../../contracts/cli/wizard.md) |
| `repo.clonar` | Operação de repositório | — | Fora do tráfego SEI |
| `repo.criar` | Operação de repositório | — | Fora do tráfego SEI |
| `repo.excluir` | Operação de repositório | — | Fora do tráfego SEI |
| `repo.listar` | Operação de repositório | — | Fora do tráfego SEI |
| `repo.publicar` | Operação de repositório | — | Fora do tráfego SEI |
| `repo.receber` | Operação de repositório | — | Fora do tráfego SEI |
| `repo.sincronizar` | Operação de repositório | — | Fora do tráfego SEI |
| `repo.ver` | Operação de repositório | — | Fora do tráfego SEI |
| `sessao.login` | Sessão válida, login novo ou sessão vencida | 1 GET para sessão válida. Login novo: 4 ou 5 nas bancadas SIP conforme os redirecionamentos. Sessão vencida: o GET que detecta o vencimento soma 1 ao login | [Bancada](../../src/sessao_login/tests_fluxo.rs) · [Contrato](../../contracts/cli/sessao-login.md#fluxo-e-orçamento) |
| `sessao.setup` | Grava configuração local a partir de caminhos absolutos | 0 | [Contrato](../../contracts/cli/setup.md) · [Bancada CLI](../../tests/setup_local.rs) |
| `sessao.status` | Diagnóstico local padrão, verificação local de arquivos ou consulta Web explícita | 0 nos caminhos locais ou com a trava da sessão ocupada. 1 GET com `--verificar-controle-web` e sessão disponível | [Contrato](../../contracts/cli/diagnostico-controle.md) · [Bancada CLI](../../tests/aies_comentarios_cli/unidade_painel.rs) · [Código](../../src/status_web.rs) · [Trava concorrente](../../tests/aies_unidade_cli/troca_e_abertura_concorrente.rs) |
