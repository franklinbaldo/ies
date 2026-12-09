"""Testes offline do incremento SemVer da distribuicao IES (#346)."""

from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib
import unittest

SCRIPT = Path(__file__).resolve().parent / "versao_semver.py"


class IncrementoSemVerTest(unittest.TestCase):
    def setUp(self):
        self.temporario = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporario.cleanup)
        self.raiz = Path(self.temporario.name)
        (self.raiz / "crates" / "iesei").mkdir(parents=True)
        (self.raiz / "Cargo.toml").write_text(
            '[package]\nname = "ies-sei"\nversion = "0.1.0"\n'
            '[dependencies]\nclap = { version = "4.5" }\n'
            'iesei = { version = "0.1.0", path = "crates/iesei" }\n',
            encoding="utf-8",
        )
        (self.raiz / "crates" / "iesei" / "Cargo.toml").write_text(
            '[package]\nname = "iesei"\nversion = "0.1.0"\n',
            encoding="utf-8",
        )
        (self.raiz / "pyproject.toml").write_text(
            '[project]\nname = "ies-sei"\nversion = "0.1.0"\n'
            '[tool.maturin]\nbindings = "bin"\n',
            encoding="utf-8",
        )
        (self.raiz / "Cargo.lock").write_text(
            'version = 4\n\n[[package]]\nname = "ies-sei"\nversion = "0.1.0"\n'
            '\n[[package]]\nname = "iesei"\nversion = "0.1.0"\n',
            encoding="utf-8",
        )

    def executar(self, tipo, *opcoes):
        return subprocess.run(
            [sys.executable, "-I", str(SCRIPT), tipo, str(self.raiz), *opcoes],
            capture_output=True, text=True, check=False,
        )

    def versoes(self):
        with (self.raiz / "Cargo.toml").open("rb") as entrada:
            cargo = tomllib.load(entrada)
        with (self.raiz / "crates" / "iesei" / "Cargo.toml").open("rb") as entrada:
            iesei = tomllib.load(entrada)
        with (self.raiz / "pyproject.toml").open("rb") as entrada:
            projeto = tomllib.load(entrada)
        with (self.raiz / "Cargo.lock").open("rb") as entrada:
            lock = tomllib.load(entrada)
        return [
            cargo["package"]["version"],
            cargo["dependencies"]["iesei"]["version"],
            iesei["package"]["version"],
            projeto["project"]["version"],
            next(p["version"] for p in lock["package"] if p["name"] == "ies-sei"),
            next(p["version"] for p in lock["package"] if p["name"] == "iesei"),
        ]

    def test_dry_run_nao_altera_arquivos(self):
        resultado = self.executar("patch")
        self.assertEqual(resultado.returncode, 0, resultado.stderr)
        self.assertIn("0.1.1", resultado.stdout)
        self.assertEqual(self.versoes(), ["0.1.0"] * 6)

    def test_patch_aplica_aos_quatro_manifestos(self):
        resultado = self.executar("patch", "--aplicar")
        self.assertEqual(resultado.returncode, 0, resultado.stderr)
        self.assertEqual(self.versoes(), ["0.1.1"] * 6)
        self.assertIn('version = "4.5"', (self.raiz / "Cargo.toml").read_text())

    def test_minor_reinicia_patch(self):
        resultado = self.executar("minor", "--aplicar")
        self.assertEqual(resultado.returncode, 0, resultado.stderr)
        self.assertEqual(self.versoes(), ["0.2.0"] * 6)

    def test_major_rejeitado_e_manifestos_intocados(self):
        resultado = self.executar("major", "--aplicar")
        self.assertNotEqual(resultado.returncode, 0)
        self.assertEqual(self.versoes(), ["0.1.0"] * 6)

    def test_recusa_versao_desincronizada_sem_tocar_em_nada(self):
        arquivo = self.raiz / "pyproject.toml"
        arquivo.write_text(arquivo.read_text().replace("0.1.0", "0.2.0"))
        antes = {
            p.relative_to(self.raiz): p.read_bytes()
            for p in self.raiz.rglob("*") if p.is_file()
        }
        resultado = self.executar("patch", "--aplicar")
        self.assertNotEqual(resultado.returncode, 0)
        depois = {
            p.relative_to(self.raiz): p.read_bytes()
            for p in self.raiz.rglob("*") if p.is_file()
        }
        self.assertEqual(antes, depois)

    def test_recusa_iesei_desincronizado_sem_tocar_em_nada(self):
        arquivo = self.raiz / "crates" / "iesei" / "Cargo.toml"
        arquivo.write_text(arquivo.read_text().replace("0.1.0", "0.2.0"))
        antes = {
            p.relative_to(self.raiz): p.read_bytes()
            for p in self.raiz.rglob("*") if p.is_file()
        }
        resultado = self.executar("patch", "--aplicar")
        self.assertNotEqual(resultado.returncode, 0)
        depois = {
            p.relative_to(self.raiz): p.read_bytes()
            for p in self.raiz.rglob("*") if p.is_file()
        }
        self.assertEqual(antes, depois)

    def test_recusa_lock_desincronizado(self):
        arquivo = self.raiz / "Cargo.lock"
        arquivo.write_text(
            arquivo.read_text().replace(
                'name = "ies-sei"\nversion = "0.1.0"',
                'name = "ies-sei"\nversion = "0.0.9"',
            )
        )
        resultado = self.executar("minor", "--aplicar")
        self.assertNotEqual(resultado.returncode, 0)
        self.assertEqual(
            self.versoes(),
            ["0.1.0", "0.1.0", "0.1.0", "0.1.0", "0.0.9", "0.1.0"],
        )

    def test_recusa_prerelease_ate_suporte_explicito(self):
        arquivo = self.raiz / "Cargo.toml"
        arquivo.write_text(arquivo.read_text().replace('version = "0.1.0"',
                                                             'version = "0.1.0-rc.1"'))
        resultado = self.executar("patch", "--aplicar")
        self.assertNotEqual(resultado.returncode, 0)


if __name__ == "__main__":
    unittest.main()
