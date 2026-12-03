import tempfile
import unittest
from pathlib import Path

from versao_cassettes import EXPECTED, MIGRATIONS, SCHEMA, verifica


class VersaoCassettes(unittest.TestCase):
    def setUp(self):
        pasta = tempfile.TemporaryDirectory()
        self.addCleanup(pasta.cleanup)
        self.raiz = Path(pasta.name)
        self.nomes = [f"{i:04d}_teste.sql" for i in range(1, 4)]
        for i, nome in enumerate(self.nomes, 1):
            self.grava(MIGRATIONS / nome, f"PRAGMA user_version = {i};\n")
        self.sentinela(3)
        self.esquema(self.nomes)

    def grava(self, caminho, texto):
        arquivo = self.raiz / caminho
        arquivo.parent.mkdir(parents=True, exist_ok=True)
        arquivo.write_text(texto, encoding="utf-8")

    def sentinela(self, n):
        self.grava(EXPECTED, f"const EXPECTED_USER_VERSION: i64 = {n};\n")

    def esquema(self, nomes):
        corpo = ',\n    "\\n",\n'.join(
            f'    include_str!("../migrations/{nome}")' for nome in nomes
        )
        self.grava(SCHEMA, f"pub const ESQUEMA: &str = concat!(\n{corpo}\n);\n")

    def test_baseline_e_avanco_coerente(self):
        self.assertEqual(verifica(self.raiz), 3)
        nome = "0004_teste.sql"
        self.grava(MIGRATIONS / nome, "PRAGMA user_version=4;")
        self.sentinela(4)
        self.esquema(self.nomes + [nome])
        self.assertEqual(verifica(self.raiz), 4)

    def test_omissao_duplicacao_e_inversao(self):
        a, b, c = self.nomes
        for nomes in ([a, c], [a, b], [a, b, b, c], [b, a, c]):
            with self.subTest(nomes=nomes):
                self.esquema(nomes)
                with self.assertRaisesRegex(ValueError, "sequência"):
                    verifica(self.raiz)

    def test_arquivo_duplicado(self):
        self.grava(MIGRATIONS / "0002_outro.sql", "PRAGMA user_version=2;")
        with self.assertRaisesRegex(ValueError, "arquivo inesperado"):
            verifica(self.raiz)

    def test_expectativa_obsoleta(self):
        self.sentinela(2)
        with self.assertRaisesRegex(ValueError, "sentinela"):
            verifica(self.raiz)

    def test_gramatica_fechada(self):
        original = (self.raiz / SCHEMA).read_text()
        include = '    include_str!("../migrations/0002_teste.sql"),'
        for texto in (
            original.replace(include, "//" + include),
            original.replace(include, "/*\n" + include + "\n*/"),
            original.replace('    "\\n",\n', "", 1),
            original.replace('    "\\n",', '    " ",', 1),
            original.replace(include, include + '\n    "SQL extra",'),
        ):
            with self.subTest(texto=texto):
                self.grava(SCHEMA, texto)
                with self.assertRaisesRegex(ValueError, "ESQUEMA"):
                    verifica(self.raiz)

    def test_pragma_real_por_etapa(self):
        arquivo = MIGRATIONS / self.nomes[1]
        for sql in (
            "PRAGMA user_version=1;",
            "-- PRAGMA user_version=2;\nSELECT 1;",
            "PRAGMA user_version=2; PRAGMA user_version=1; PRAGMA user_version=2;",
        ):
            with self.subTest(sql=sql):
                self.grava(arquivo, sql)
                with self.assertRaisesRegex(ValueError, "0002_teste.sql"):
                    verifica(self.raiz)
        self.grava(arquivo, "-- PRAGMA user_version=99;\nPRAGMA USER_VERSION(2);")
        self.assertEqual(verifica(self.raiz), 3)

    def test_pragma_final_obsoleto(self):
        self.grava(MIGRATIONS / self.nomes[-1], "PRAGMA user_version=2;")
        with self.assertRaisesRegex(ValueError, "0003_teste.sql"):
            verifica(self.raiz)

    def test_concat_recusa_fronteira_invalida(self):
        a, b, _ = self.nomes
        for primeiro, segundo in (
            ("PRAGMA user_version=1", "PRAGMA user_version=2;"),
            ("BEGIN; PRAGMA user_version=1;", "BEGIN; PRAGMA user_version=2; COMMIT;"),
        ):
            with self.subTest(primeiro=primeiro, segundo=segundo):
                self.grava(MIGRATIONS / a, primeiro)
                self.grava(MIGRATIONS / b, segundo)
                with self.assertRaisesRegex(ValueError, "concatenação"):
                    verifica(self.raiz)

    def test_concat_recusa_transacao_aberta(self):
        a, _, c = self.nomes
        for primeiro, ultimo in (
            ("PRAGMA user_version=1;", "BEGIN; PRAGMA user_version=3;"),
            ("SAVEPOINT mig; PRAGMA user_version=1;", "PRAGMA user_version=3;"),
        ):
            with self.subTest(primeiro=primeiro, ultimo=ultimo):
                self.grava(MIGRATIONS / a, primeiro)
                self.grava(MIGRATIONS / c, ultimo)
                with self.assertRaisesRegex(ValueError, "concatenação: transação aberta"):
                    verifica(self.raiz)

    def test_concat_aceita_transacoes_fechadas(self):
        a, b, _ = self.nomes
        self.grava(MIGRATIONS / a, "BEGIN; PRAGMA user_version=1; COMMIT;")
        self.grava(MIGRATIONS / b, "SAVEPOINT mig; PRAGMA user_version=2; RELEASE mig;")
        self.assertEqual(verifica(self.raiz), 3)


    def test_concat_recusa_comentario_de_bloco_entre_arquivos(self):
        a, b, c = self.nomes
        aberto = "PRAGMA user_version=1; /* aberto"
        for primeiro, segundo, terceiro in (
            (
                aberto,
                "CREATE TABLE testemunha(x); PRAGMA user_version=2;",
                "/* legítimo */ PRAGMA user_version=3;",
            ),
            (
                aberto,
                "CREATE TABLE testemunha(x); /* legítimo */ PRAGMA user_version=2;",
                "PRAGMA user_version=3;",
            ),
            (
                "CREATE TABLE testemunha(x); " + aberto,
                "INSERT INTO testemunha VALUES (42); /* legítimo */ PRAGMA user_version=2;",
                "PRAGMA user_version=3;",
            ),
        ):
            with self.subTest(segundo=segundo):
                self.grava(MIGRATIONS / a, primeiro)
                self.grava(MIGRATIONS / b, segundo)
                self.grava(MIGRATIONS / c, terceiro)
                with self.assertRaisesRegex(ValueError, "0001_teste.sql: fronteira SQL incompleta"):
                    verifica(self.raiz)

    def test_concat_aceita_fronteiras_completas(self):
        a, b, c = self.nomes
        self.grava(
            MIGRATIONS / b,
            "CREATE TABLE testemunha(x); "
            "CREATE TRIGGER tr AFTER INSERT ON testemunha BEGIN "
            "UPDATE testemunha SET x=42; END; PRAGMA user_version=2;",
        )
        for sufixo in ("", " -- comentário terminal", " /* fechado */", "\n"):
            with self.subTest(sufixo=sufixo):
                self.grava(MIGRATIONS / a, "PRAGMA user_version=1;" + sufixo)
                self.grava(MIGRATIONS / c, "INSERT INTO testemunha VALUES (1); PRAGMA user_version=3;")
                self.assertEqual(verifica(self.raiz), 3)


if __name__ == "__main__":
    unittest.main()
