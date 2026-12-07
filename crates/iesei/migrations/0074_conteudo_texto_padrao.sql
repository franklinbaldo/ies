-- Metadados relidos após cadastro no cenário sintético.
ALTER TABLE sim_texto_padrao ADD COLUMN descricao TEXT;
ALTER TABLE sim_texto_padrao ADD COLUMN conteudo_html TEXT;
PRAGMA user_version = 74;
