-- Identidades publicadas e removidas no banco descartável, por cenário.
-- A reserva nasce na mesma transação da exclusão e desaparece no rollback.
CREATE TABLE documento_excluido (
    origem TEXT NOT NULL, cenario TEXT NOT NULL,
    id_documento TEXT NOT NULL, numero TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, id_documento)
) STRICT;

CREATE TRIGGER documento_excluido_interno AFTER DELETE ON documento_simulado
BEGIN
    INSERT INTO documento_excluido VALUES (OLD.origem, OLD.cenario, OLD.id_documento, OLD.numero);
END;
CREATE TRIGGER documento_excluido_externo AFTER DELETE ON externo_documento
BEGIN
    INSERT INTO documento_excluido VALUES (OLD.origem, OLD.cenario, printf('8%012d', OLD.id), OLD.numero_sei);
END;

-- Também recusa uma reimportação conflitante. Uma atualização de conteúdo
-- ou da localização do mesmo documento não muda sua identidade.
CREATE TRIGGER documento_excluido_recusa_interno AFTER INSERT ON documento_simulado
WHEN EXISTS (SELECT 1 FROM documento_excluido WHERE origem=NEW.origem AND cenario=NEW.cenario
    AND (id_documento=NEW.id_documento OR ltrim(numero,'0')=ltrim(NEW.numero,'0')))
BEGIN SELECT RAISE(ABORT,'identidade documental excluida'); END;
CREATE TRIGGER documento_excluido_recusa_atualizacao AFTER UPDATE OF origem, cenario, id_documento, numero ON documento_simulado
WHEN (NEW.origem<>OLD.origem OR NEW.cenario<>OLD.cenario OR NEW.id_documento<>OLD.id_documento OR NEW.numero<>OLD.numero)
AND EXISTS (SELECT 1 FROM documento_excluido WHERE origem=NEW.origem AND cenario=NEW.cenario
    AND (id_documento=NEW.id_documento OR ltrim(numero,'0')=ltrim(NEW.numero,'0')))
BEGIN SELECT RAISE(ABORT,'identidade documental excluida'); END;
CREATE TRIGGER documento_excluido_recusa_externo AFTER INSERT ON externo_documento
WHEN EXISTS (SELECT 1 FROM documento_excluido WHERE origem=NEW.origem AND cenario=NEW.cenario
    AND (id_documento=printf('8%012d',NEW.id) OR ltrim(numero,'0')=ltrim(NEW.numero_sei,'0')))
BEGIN SELECT RAISE(ABORT,'identidade documental excluida'); END;
CREATE TRIGGER documento_excluido_recusa_atualizacao_externa AFTER UPDATE OF origem, cenario, id, numero_sei ON externo_documento
WHEN (NEW.origem<>OLD.origem OR NEW.cenario<>OLD.cenario OR NEW.id<>OLD.id OR NEW.numero_sei<>OLD.numero_sei)
AND EXISTS (SELECT 1 FROM documento_excluido WHERE origem=NEW.origem AND cenario=NEW.cenario
    AND (id_documento=printf('8%012d',NEW.id) OR ltrim(numero,'0')=ltrim(NEW.numero_sei,'0')))
BEGIN SELECT RAISE(ABORT,'identidade documental excluida'); END;

PRAGMA user_version = 90;
