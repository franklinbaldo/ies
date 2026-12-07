---
type: Guide
title: Índice de evidências por operação
description: Mapa das operações do Todos às cassettes públicas
---

# Evidência por operação

Estas operações vêm da matriz empírica do Todos e NÃO representam contratos
já aprovados ou implementados no IES Rust. Um link aponta para uma
cassette de mesmo cenário, não comprova identidade da revisão.

## Validações próprias do IES (base eaf7d4a)

Os estados herdados da matriz do Todos não equivalem a validação live do IES.
Relatórios específicos que permitem distinguir essas fontes:

- `processo.enviar`: escrita live **PASS** na
  [UFRJ](../../docs/validacao-live/2026-11-04-processo-enviar-escrita.md)
  e na [UnB/PEN1](../../docs/validacao-live/2026-11-05-processo-enviar-escrita-unb-pen1.md).
- `documento.assinar`: escrita live **PASS** em PEN1 e UnB
  ([relatório](../../docs/validacao-live/2026-11-04-documento-assinar-escrita.md)).
- `unidade.trocar`: live **PASS** na UFRJ; UnB, GO e PEN **NOT_RUN** no ensaio
  ([relatório](../../docs/validacao-live/2026-11-05-unidade-trocar.md)).
- `processo.concluir` e `processo.reabrir`: escrita live **PASS**
  na UFRJ e UnB
  ([relatório](../../docs/validacao-live/2026-11-04-processo-concluir.md));
  [replay concluir](../../docs/validacao-replay/2026-11-04-processo-concluir-acervo.md)
  e [replay reabrir](../../docs/validacao-replay/2026-11-04-processo-reabrir-acervo.md)
  são evidências offline distintas.
- `sessao.login` / relogin de leitura: cenários específicos **PASS**
  na PEN4; vencimento natural **NOT_RUN**
  ([relatório](../../docs/validacao-live/2026-11-05-relogin.md)).

O inventário original do Todos registrou 129 operações e 2.154 passos.
Cada passo tem uma cassette indexada. A lista abaixo reúne 138 operações
distintas, incluindo as incorporadas pelo IES. A
[matriz de capacidades](../../docs/matriz-derivacao-cli.md) contabiliza as
125 operações Web de referência.

- [assunto.buscar](assunto-buscar.md)
- [bloco.alterar](bloco-alterar.md)
- [bloco.anotar](bloco-anotar.md)
- [bloco.concluir](bloco-concluir.md)
- [bloco.criar](bloco-criar.md)
- [bloco.devolver](bloco-devolver.md)
- [bloco.disponibilizar](bloco-disponibilizar.md)
- [bloco.excluir](bloco-excluir.md)
- [bloco.incluir](bloco-incluir.md)
- [bloco.obter](bloco-obter.md)
- [bloco.reabrir](bloco-reabrir.md)
- [bloco.retirar](bloco-retirar.md)
- [cadastro.listar](cadastro-listar.md)
- [contato.buscar](contato-buscar.md)
- [documento.agendar_publicacao](documento-agendar_publicacao.md)
- [documento.alterar](documento-alterar.md)
- [documento.assinar](documento-assinar.md)
- [documento.assinaturas_externas](documento-assinaturas_externas.md)
- [documento.baixar](documento-baixar.md)
- [documento.buscar](documento-buscar.md)
- [documento.cancelar](documento-cancelar.md)
- [documento.cancelar_assinatura_externa](documento-cancelar_assinatura_externa.md)
- [documento.cancelar_publicacao](documento-cancelar_publicacao.md)
- [documento.ciente](documento-ciente.md)
- [documento.comentar](documento-comentar.md)
- [documento.comentarios](documento-comentarios.md)
- [documento.criar](documento-criar.md)
- [documento.criar_relacionada](documento-criar_relacionada.md)
- [documento.enviar_email](documento-enviar_email.md)
- [documento.excluir](documento-excluir.md)
- [documento.incluir](documento-incluir.md)
- [documento.incluir-externo](documento-incluir-externo.md) — desdobramento IES #332; sem passos próprios na matriz
- [documento.liberar_assinatura_externa](documento-liberar_assinatura_externa.md)
- [documento.listar_publicacoes](documento-listar_publicacoes.md)
- [documento.listar_versoes](documento-listar_versoes.md)
- [documento.mover](documento-mover.md)
- [documento.obter](documento-obter.md)
- [documento.salvar](documento-salvar.md)
- [grupo_acompanhamento.alterar](grupo_acompanhamento-alterar.md)
- [grupo_acompanhamento.criar](grupo_acompanhamento-criar.md)
- [grupo_acompanhamento.excluir](grupo_acompanhamento-excluir.md)
- [grupo_bloco.alterar](grupo_bloco-alterar.md)
- [grupo_bloco.criar](grupo_bloco-criar.md)
- [grupo_bloco.excluir](grupo_bloco-excluir.md)
- [grupo_contato.alterar](grupo_contato-alterar.md)
- [grupo_contato.criar](grupo_contato-criar.md)
- [grupo_contato.excluir](grupo_contato-excluir.md)
- [grupo_contato.obter](grupo_contato-obter.md)
- [grupo_email.alterar](grupo_email-alterar.md)
- [grupo_email.criar](grupo_email-criar.md)
- [grupo_email.excluir](grupo_email-excluir.md)
- [grupo_email.obter](grupo_email-obter.md)
- [grupo_envio.alterar](grupo_envio-alterar.md)
- [grupo_envio.criar](grupo_envio-criar.md)
- [grupo_envio.excluir](grupo_envio-excluir.md)
- [grupo_envio.obter](grupo_envio-obter.md)
- [unidade.listar](unidade-listar.md)
- [indice.consultar](indice-consultar.md)
- [indice.resumo](indice-resumo.md)
- [marcador.alterar](marcador-alterar.md)
- [marcador.aplicar](marcador-aplicar.md)
- [marcador.criar](marcador-criar.md)
- [marcador.desativar](marcador-desativar.md)
- [marcador.excluir](marcador-excluir.md)
- [marcador.listar_processos](marcador-listar_processos.md)
- [marcador.reativar](marcador-reativar.md)
- [marcador.remover](marcador-remover.md)
- [processo.acessos_externos](processo-acessos_externos.md)
- [processo.acompanhar](processo-acompanhar.md)
- [processo.alterar](processo-alterar.md)
- [processo.andamento](processo-andamento.md)
- [processo.anexar](processo-anexar.md)
- [processo.anotar](processo-anotar.md)
- [processo.atribuir](processo-atribuir.md)
- [processo.buscar](processo-buscar.md)
- [processo.cancelar_acesso_externo](processo-cancelar_acesso_externo.md)
- [processo.ciente](processo-ciente.md)
- [processo.comentar](processo-comentar.md)
- [processo.comentarios](processo-comentarios.md)
- [processo.concluir](processo-concluir.md)
- [processo.criar](processo-criar.md)
- [processo.duplicar](processo-duplicar.md)
- [processo.enviar](processo-enviar.md)
- [processo.enviar_email](processo-enviar_email.md)
- [processo.excluir](processo-excluir.md)
- [processo.exportar](processo-exportar.md)
- [processo.juntar](processo-juntar.md)
- [processo.liberar_acesso_externo](processo-liberar_acesso_externo.md)
- [processo.marcar](processo-marcar.md) — agregado documental de marcador.aplicar e marcador.remover (14 referências do Todos; escrita IES não validada)
- [processo.obter](processo-obter.md)
- [processo.ponto_de_controle](processo-ponto_de_controle.md)
- [processo.pontos_de_controle](processo-pontos_de_controle.md)
- [processo.prazo](processo-prazo.md)
- [processo.reabrir](processo-reabrir.md)
- [processo.relacionar](processo-relacionar.md)
- [processo.retomar](processo-retomar.md)
- [processo.sobrestar](processo-sobrestar.md)
- [repo.clonar](repo-clonar.md)
- [repo.criar](repo-criar.md)
- [repo.excluir](repo-excluir.md)
- [repo.listar](repo-listar.md)
- [repo.publicar](repo-publicar.md)
- [repo.receber](repo-receber.md)
- [repo.sincronizar](repo-sincronizar.md)
- [repo.ver](repo-ver.md)
- [texto_padrao.alterar](texto_padrao-alterar.md)
- [texto_padrao.criar](texto_padrao-criar.md)
- [texto_padrao.excluir](texto_padrao-excluir.md)
- [texto_padrao.obter](texto_padrao-obter.md)
- [unidade.acervo](unidade-acervo.md)
- [unidade.desempenho](unidade-desempenho.md)
- [unidade.estatisticas](unidade-estatisticas.md)
- [unidade.listar_acompanhamentos](unidade-listar_acompanhamentos.md)
- [unidade.listar_blocos](unidade-listar_blocos.md)
- [unidade.listar_destinos](unidade-listar_destinos.md)
- [unidade.listar_grupos_acompanhamento](unidade-listar_grupos_acompanhamento.md)
- [unidade.listar_grupos_bloco](unidade-listar_grupos_bloco.md)
- [unidade.listar_grupos_contatos](unidade-listar_grupos_contatos.md)
- [unidade.listar_grupos_email](unidade-listar_grupos_email.md)
- [unidade.listar_grupos_envio](unidade-listar_grupos_envio.md)
- [unidade.listar_lixeira](unidade-listar_lixeira.md)
- [unidade.listar_marcadores](unidade-listar_marcadores.md)
- [unidade.listar_prazos](unidade-listar_prazos.md)
- [unidade.listar_processos](unidade-listar_processos.md)
- [unidade.listar_retornos](unidade-listar_retornos.md)
- [unidade.listar_sobrestados](unidade-listar_sobrestados.md)
- [unidade.listar_textos_padrao](unidade-listar_textos_padrao.md)
- [unidade.painel](unidade-painel.md)
- [unidade.pesquisar](unidade-pesquisar.md)
- [usuario.listar_acessos](usuario-listar_acessos.md)
- [usuario.listar_pesquisas_salvas](usuario-listar_pesquisas_salvas.md)
- [usuario.listar_unidades](usuario-listar_unidades.md)

- [unidade.atual](unidade-atual.md) — rótulo da unidade derivado da tela da caixa, não operação original do Todos.
- [unidade.definir_colunas](unidade-definir_colunas.md) — escrita do Nível de detalhe derivada do ensaio do proprietário, não operação original do Todos.
- [unidade.trocar](unidade-trocar.md) — troca da unidade da sessão aprovada pelo proprietário (#205), não operação original do Todos.
- [sessao.login](sessao-login.md) — login Web derivado do comportamento do Todos e de telas públicas de login, não operação original da matriz.

- [bloco.listar](bloco-listar.md) — leitor Web parcial a partir de cenários do Todos @323eb01 (#256), ainda sem validação live.

## Evidência local própria do IES (fora das 129 operações do Todos)

- [indice.caminho](indice-caminho.md) — descoberta da configuração local, sem operação Web.
