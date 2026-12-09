import re
import unittest
from collections import Counter
from pathlib import Path


RAIZ = Path(__file__).resolve().parents[1]
PASTA_DA_MATRIZ = RAIZ / "docs/performance"
PARTES_DA_MATRIZ = (
    "matriz-requisicoes.md",
    "matriz-requisicoes-processos-documentos.md",
    "matriz-requisicoes-documentos.md",
    "matriz-requisicoes-unidades.md",
    "matriz-requisicoes-sessao.md",
)
OPERACAO = r"[a-z0-9_]+\.[a-z0-9_-]+"


class TestMatrizRequisicoes(unittest.TestCase):
    def test_cobre_indice_de_evidencias_e_contratos_sem_duplicatas(self) -> None:
        indice = (RAIZ / "contracts/evidencias/README.md").read_text(encoding="utf-8")
        esperadas = set(re.findall(rf"^- \[({OPERACAO})\]\(", indice, re.MULTILINE))
        for caminho in (RAIZ / "contracts/cli").rglob("*.md"):
            texto = caminho.read_text(encoding="utf-8")
            if texto.startswith("---\n"):
                cabecalho = texto.split("\n---", 1)[0]
                esperadas.update(re.findall(rf"^operation: ({OPERACAO})$", cabecalho, re.MULTILINE))

        registradas = Counter()
        for nome in PARTES_DA_MATRIZ:
            texto = (PASTA_DA_MATRIZ / nome).read_text(encoding="utf-8")
            registradas.update(re.findall(rf"^\| `({OPERACAO})` \|", texto, re.MULTILINE))
        self.assertTrue(esperadas, "Nenhuma operação encontrada no catálogo")
        self.assertEqual(set(registradas), esperadas)
        self.assertFalse([nome for nome, total in registradas.items() if total != 1])


if __name__ == "__main__":
    unittest.main()
