"""Verificacoes offline do contrato de distribuicao Rust/uvx (#335)."""

from pathlib import Path
import tomllib
import unittest

RAIZ = Path(__file__).resolve().parents[1]


class DistribuicaoUvxTest(unittest.TestCase):
    def test_pacote_expoe_binarios_rust_pelo_maturin(self) -> None:
        with (RAIZ / "pyproject.toml").open("rb") as arquivo:
            projeto = tomllib.load(arquivo)
        self.assertEqual(projeto["build-system"]["build-backend"], "maturin")
        self.assertEqual(projeto["tool"]["maturin"]["bindings"], "bin")
        self.assertCountEqual(
            projeto["tool"]["maturin"]["targets"],
            [
                {"name": "ies", "kind": "bin"},
                {"name": "sei", "kind": "bin"},
                {"name": "ies-sei", "kind": "bin"},
                {"name": "git-remote-ies", "kind": "bin"},
            ],
        )
        self.assertNotIn("scripts", projeto["project"])

    def test_nome_pypi_nao_colide_e_versao_acompanha_cargo(self):
        with (RAIZ / "pyproject.toml").open("rb") as arquivo:
            projeto = tomllib.load(arquivo)
        with (RAIZ / "Cargo.toml").open("rb") as arquivo:
            cargo = tomllib.load(arquivo)
        self.assertEqual(projeto["project"]["name"], "ies-sei")
        self.assertEqual(projeto["project"]["readme"], "README.md")
        self.assertEqual(projeto["project"]["version"], cargo["package"]["version"])
        self.assertTrue(projeto["tool"]["maturin"]["locked"])

    def test_manifestos_cargo_prontos_para_crates_io(self) -> None:
        with (RAIZ / "Cargo.toml").open("rb") as arquivo:
            raiz = tomllib.load(arquivo)
        with (RAIZ / "crates" / "iesei" / "Cargo.toml").open("rb") as arquivo:
            iesei = tomllib.load(arquivo)
        with (RAIZ / "crates" / "anti-ies" / "Cargo.toml").open("rb") as arquivo:
            anti_ies = tomllib.load(arquivo)

        self.assertEqual(raiz["package"]["name"], "ies-sei")
        self.assertEqual(raiz["package"]["readme"], "README.md")
        self.assertEqual(raiz["package"]["repository"], "https://github.com/franklinbaldo/ies")
        self.assertIn("src/**", raiz["package"]["include"])
        self.assertEqual(
            raiz["dependencies"]["iesei"]["version"],
            raiz["package"]["version"],
        )
        self.assertEqual(iesei["package"]["name"], "iesei")
        self.assertEqual(iesei["package"]["version"], raiz["package"]["version"])
        self.assertEqual(iesei["package"]["readme"], "README.md")
        self.assertIn("migrations/**", iesei["package"]["include"])
        self.assertFalse(anti_ies["package"]["publish"])

    def test_workflow_wheels_inclui_macos_arm64(self) -> None:
        workflow = (RAIZ / ".github" / "workflows" / "wheel-uvx.yml").read_text(encoding="utf-8")
        self.assertIn("macos-14,", workflow)
        self.assertIn("macos-15-intel,", workflow)


if __name__ == "__main__":
    unittest.main()
