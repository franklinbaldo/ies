CREATE TABLE IF NOT EXISTS sim_pdf_integral_observado (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    id_procedimento TEXT NOT NULL,
    nos TEXT NOT NULL,
    pdf BLOB NOT NULL CHECK (length(pdf) > 0),
    PRIMARY KEY (origem, cenario, id_procedimento)
) STRICT;
PRAGMA user_version = 52;
