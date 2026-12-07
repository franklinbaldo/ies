-- #880 R444: fragmento sintético, sem ordinal/user_version.
-- Não migrar dados do catálogo de opções 0034.
CREATE TABLE marcador_cadastro_escopo (
    origem TEXT NOT NULL CHECK (origem = 'https://sei.test/sei'),
    cenario TEXT NOT NULL CHECK (length(cenario) > 0),
    unidade TEXT NOT NULL CHECK (length(unidade) > 0),
    PRIMARY KEY (origem, cenario, unidade)
) STRICT;
CREATE TABLE marcador_cadastro_cor (
    codigo TEXT PRIMARY KEY NOT NULL CHECK (length(codigo)>0 AND codigo NOT GLOB '*[^0-9]*'),
    rotulo TEXT NOT NULL UNIQUE CHECK (length(rotulo)>0)
) STRICT;
CREATE TABLE marcador_cadastro_item (
    id INTEGER PRIMARY KEY AUTOINCREMENT CHECK (id > 0),
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    nome TEXT NOT NULL CHECK (length(nome)>0),
    chave_nome TEXT NOT NULL CHECK (length(chave_nome)>0),
    codigo TEXT NOT NULL REFERENCES marcador_cadastro_cor(codigo),
    descricao TEXT NOT NULL,
    ativo INTEGER NOT NULL CHECK (ativo IN (0,1)),
    FOREIGN KEY (origem, cenario, unidade)
        REFERENCES marcador_cadastro_escopo(origem, cenario, unidade)
) STRICT;
CREATE UNIQUE INDEX marcador_cadastro_nome_ativo
ON marcador_cadastro_item(origem, cenario, unidade, chave_nome) WHERE ativo = 1;

-- Vista persistente opcional da sessão sintética. Sem linha, catálogo misto.
CREATE TABLE marcador_catalogo_vista (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    filtro TEXT NOT NULL CHECK (filtro IN ('S','N')),
    PRIMARY KEY (origem, cenario, unidade),
    FOREIGN KEY (origem, cenario, unidade)
        REFERENCES marcador_cadastro_escopo(origem, cenario, unidade)
) STRICT;
