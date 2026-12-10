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
            linhas = re.findall(rf"^\| `({OPERACAO})` \|([^\n]*)$", texto, re.MULTILINE)
            for operacao, linha in linhas:
                registradas[operacao] += 1
                with self.subTest(arquivo=nome, operacao=operacao):
                    colunas = re.split(r"(?<!\\)\|", linha)
                    self.assertEqual(len(colunas), 4, "Linha de operação incompleta")
                    self.assertTrue(colunas[0].strip(), "Cenário da contagem ausente")
                    self.assertRegex(
                        colunas[1].strip(),
                        r"^(?:—|.*[0-9].*)$",
                        "Informe a contagem HTTP ou marque a operação fora do tráfego SEI",
                    )
                    self.assertTrue(colunas[2].strip(), "Fonte da contagem ausente")
        self.assertTrue(esperadas, "Nenhuma operação encontrada no catálogo")
        self.assertEqual(set(registradas), esperadas)
        self.assertFalse([nome for nome, total in registradas.items() if total != 1])


if __name__ == "__main__":
    unittest.main()
