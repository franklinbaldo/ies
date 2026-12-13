---
type: CommandContract
title: Liberar acesso externo integral ou parcial a um processo
operation: processo.liberar_acesso_externo
command: ies processo liberar-acesso-externo NUP --destinatario NOME --dias DIAS --motivo TEXTO [--documento NUMERO ...]
effect: write
implementation: complete
---

# Liberar acesso externo integral ou parcial

A prévia identifica o processo e consulta o destinatário pelas ações
publicadas na tela de gerenciamento. Selecione um contato pelo nome.
Use `--email` se ele ainda estiver sem usuário externo cadastrado.
Use `--de` para escolher o remetente quando a unidade tiver várias
opções e a tela deixar a seleção em aberto.
Para liberação parcial (`rdoTipo=P`), repita `--documento NUMERO` com os
números SEI dos documentos oferecidos pela lupa
`acesso_externo_protocolo_selecionar`. Documentos ausentes ou duplicados
são recusados antes de qualquer POST mutador. Sem `--documento`, a CLI
mantém o modo integral (`rdoTipo=I`).
A prévia mostra nome, ID do contato, e-mail resolvido, ID do remetente,
prazo, motivo e, no modo parcial, os documentos selecionados. A saída
JSON inclui `tipo` (`"integral"` ou `"parcial"`), `documentos`,
`id_contato`, `email`, `id_remetente` e `motivo`. Nenhuma senha é exibida.

Com `--confirmar`, a CLI usa a senha do arquivo privado da sessão (ou
cofre do sistema). Ela envia o formulário de acesso uma vez e
aceita tanto redirecionamento 302 ao escopo quanto HTML 200 da própria
operação com a lista atualizada antes da releitura independente. Uma
leitura independente precisa conter uma nova entrada ativa para o
destinatário. Se o SEI responder de forma inesperada, confira os acessos
antes de repetir o comando.

A [cassette PEN1](../../cassettes/pen1/processo-acesso-externo-pen1--a5fc9f019e6b.md)
registra a oferta, as duas consultas XML, o aceite e a nova entrada.
Validado ao vivo em 2026-12-12/2026-12-13 em `pen1`, `pen2` (integral
PASS; parcial prévia PASS e POST bloqueado pelo WAF Cloudflare), `pen3`,
`pen4`, `ufrj` e `go` (`unb` `NOT_RUN`); uso em produção liberado.
[Replay do formulário](https://github.com/franklinbaldo/ies/actions/runs/47893817007)
