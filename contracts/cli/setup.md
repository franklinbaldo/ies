---
type: Contract
title: Configuração local da CLI
description: Caminhos de sessão aceitos por ies setup e erros de configuração
operation: sessao.setup
---

# Configuração local da CLI

## Configurar caminhos locais

`ies setup --config-file ARQUIVO --url-controle-file ARQUIVO
--cookie-file ARQUIVO --origem-file ARQUIVO` exige as quatro opções
no clap. São caminhos, nunca conteúdo de sessão. `--json` e
`--unidade` são globais; setup não verifica unidade nem faz rede.

O destino da configuração e os três caminhos devem ser absolutos.
Os três arquivos devem existir e, no Unix, ter permissões privadas; o setup
confere metadados, não testa a conexão. Grava a configuração local
com criação exclusiva (não sobrescreve) e permissão 0600 no Unix. Sucesso (0) em JSON:
`{"configuracao":"gravada","conexao":"nao_verificada"}`.
Falha ao gravar sai com 1 e o erro tipado (`ErroGravacaoDaConfiguracao`)
em stderr; opção obrigatória ausente é erro do clap (2).

**Configuração local do setup/status (#212).** Com `IES_CONFIG_FILE`
definido, o IES não recorre aos caminhos individuais quando o arquivo
é recusado. `arquivo_configuracao_nao_pode_ser_lido` permanece para
ausência, tipo não regular, tamanho excessivo e erro de leitura; as
recusas novas são `ArquivoConfiguracaoLinkSimbolico`,
`arquivo_configuracao_permissoes_inseguras`,
`ArquivoConfiguracaoJsonInvalido` e
`ArquivoConfiguracaoCampoInvalido`. Os campos do JSON devem
conter caminhos absolutos não vazios; não há leitura remota nem
exposição do caminho recusado. Ver [erros tipados](../../docs/erros-tipados.md).
