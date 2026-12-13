---
type: Contract
title: Listar acompanhamentos da unidade
description: Consulta integral da lista de Acompanhamento Especial
---

# Listar acompanhamentos da unidade

Execute `ies unidade listar-acompanhamentos [--pagina N | --todas] [--grupo GRUPO]`
na unidade ativa. A CLI abre o Controle e segue o link assinado para
Acompanhamento Especial.

Use `--json` para obter a unidade, o total declarado e os itens (além de
`pagina_atual` quando `--pagina` é informada e `grupo` quando `--grupo` é
informado). Cada item inclui ID, identificação publicada do processo,
usuário, data, grupo e observação. Se o SEI publicar uma lista vazia,
`itens` sai vazio.

Sem `--pagina`, a CLI mantém a leitura integral (`--todas` explícito tem
o mesmo efeito): quando há mais páginas, usa o formulário de navegação da
tela por POST, mantém os critérios servidos e confere o total, a faixa e
os IDs de cada página, restaurando a página inicial ao final (`faixa_observada`
cobre de 1 até o total). Com `--pagina N`, consulta apenas a página 1-based
solicitada. Com `--grupo GRUPO`, seleciona o grupo exato oferecido em
`selGrupoAcompanhamento` antes de paginar; sem `--grupo`, preserva os filtros
já publicados na lista da sessão.

A bancada projeta o catálogo da unidade a partir dos acompanhamentos
observados no SQLite. O SQLite sintético fornece processo, grupo e
observação. As células de usuário e data saem vazias nessa bancada.

[Evidências por instalação](../evidencias/unidade-listar_acompanhamentos.md)
