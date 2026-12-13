---
type: CommandContract
title: Assinar documentos de um bloco de assinatura
description: Prévia e assinatura em lote ou individual de documentos em bloco de assinatura, com leitura das assinaturas existentes e releitura independente após a confirmação
operation: bloco.assinar
command: ies bloco assinar BLOCO [--documento NUMERO ...] [--cargo CARGO] [--confirmar]
effect: write
implementation: implemented
---

# `ies bloco assinar BLOCO [--documento NUMERO ...] [--cargo CARGO] [--confirmar]`

Assina documentos presentes em um bloco de assinatura (`bloco_assinatura_listar` -> `rel_bloco_protocolo_listar`), sem abrir cada processo individualmente:

- `BLOCO`: identificador numérico literal do bloco de assinatura.
- `--documento NUMERO` (repetível): filtra os documentos alvo do bloco pela numeração SEI; quando omitido, seleciona todos os documentos listados na tabela do bloco.
- `--cargo CARGO`: cargo/função exato dentre os oferecidos pela tela de assinatura do SEI (`selCargoFuncao`). Obrigatório com `--confirmar`; na prévia sem `--confirmar`, se informado, é validado contra a lista publicada.
- `--confirmar`: envia um único POST de assinatura (`frmAssinaturas`, `hdnFormaAutenticacao=S`) usando a senha da sessão configurada (`ies credenciais ...`) e executa releitura independente de `rel_bloco_protocolo_listar` para confirmar o registro de `Assinante / Cargo`.

## Comportamento e fluxo HTTP

1. **Observação do bloco:** abre o Controle, a lista `bloco_assinatura_listar` na unidade da sessão (ou `--unidade`) e `rel_bloco_protocolo_listar` (usando links válidos do índice local quando disponíveis). Exige bloco não vazio e tabela completa (`itens.len() == total_declarado`).
2. **Prévia / leitura de assinaturas:**
   - Para um único documento pendente com link individual (`arrLinkAssinatura`), consulta `documento_assinar` por `GET`.
   - Quando há múltiplos documentos alvo pendentes ou quando a tabela não oferece link individual, submete `frmRelBlocoProtocoloLista` (`hdnInfraItensSelecionados`) por `POST` para abrir o modal `frmAssinaturas` (isso apenas abre a tela de autenticação e não assina documentos).
   - Se todos os alvos já contiverem assinatura do usuário da sessão, retorna imediatamente com `ja_assinado_pela_sessao: true`, `alterado: false` e sem enviar POST de assinatura.
3. **Confirmação (`--confirmar`):** envia um único `POST` para `frmAssinaturas` com `hdnFormaAutenticacao=S`, `selCargoFuncao` e `pwdSenha`. Nunca repete o POST automaticamente em caso de falha ou incerteza.
4. **Releitura independente:** reabre `rel_bloco_protocolo_listar` via abertura independente e verifica, para cada documento anteriormente pendente, o aumento do número de assinaturas registradas e a presença exata de `<assinante> / <cargo>`. Em caso de falha na releitura ou ausência de comprovação, falha sem recibo de sucesso com aviso de efeito incerto.

## Saída JSON (`--json`)

Campos do recibo:

- `unidade`, `bloco`, `assinante`
- `cargo` (`string | null`), `cargo_da_tela` (`string | null`), `cargos` (`string[]`)
- `pendentes` e `ja_assinados`: listas de `{ documento, id_documento, processo, tipo, assinaturas }`
- `assinaturas_depois` (`array | null`): preenchido apenas após `--confirmar` confirmado pela releitura
- `confirmado`, `alterado`, `ja_assinado_pela_sessao`, `requisicoes`

## Códigos de saída

- `0`: prévia concluída, documentos já assinados pelo usuário da sessão, ou assinatura confirmada e verificada na releitura.
- `1`: erro de validação (identidade inválida, bloco vazio, documento ausente do bloco, cargo ausente/inválido, origem não autorizada para confirmação), recusa explícita do SEI ou efeito incerto após o envio.
- `2`: erro de sintaxe ou argumentos da CLI (`clap`).
