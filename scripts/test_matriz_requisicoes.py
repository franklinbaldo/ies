import re
import unittest
from collections import Counter
from pathlib import Path
from urllib.parse import unquote, urlsplit


RAIZ = Path(__file__).resolve().parents[1]
PASTA_DA_MATRIZ = RAIZ / "docs/performance"
PARTES_DA_MATRIZ = (
    "matriz-requisicoes.md",
    "matriz-requisicoes-blocos.md",
    "matriz-requisicoes-processos-documentos.md",
    "matriz-requisicoes-processos-situacao.md",
    "matriz-requisicoes-documentos.md",
    "matriz-requisicoes-documentos-edicao.md",
    "matriz-requisicoes-unidades.md",
    "matriz-requisicoes-sessao.md",
)
PARTES_DAS_JORNADAS = (
    "matriz-requisicoes-jornadas.md",
    "matriz-requisicoes-jornadas-busca.md",
    "matriz-requisicoes-jornadas-documentos.md",
    "matriz-requisicoes-jornadas-unidades.md",
    "matriz-requisicoes-jornadas-processos.md",
)
OPERACAO = r"[a-z0-9_]+\.[a-z0-9_-]+"
LINK = r"\]\(<?([^<>\s)]+)>?\)"
LINHAS_DO_ARQUIVO = r"L([0-9]+)(?:-L([0-9]+))?"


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
            cabecalho = "| Operação | Cenário | HTTP ao SEI | Fonte |\n| --- | --- | --- | --- |\n"
            self.assertEqual(texto.count(cabecalho), 1, f"Tabela de operações ausente ou duplicada em {nome}")
            tabela = texto.split(cabecalho, 1)[1].split("\n\n", 1)[0]
            for linha in tabela.splitlines():
                with self.subTest(arquivo=nome, linha=linha):
                    campos = re.split(r"(?<!\\)\|", linha)
                    self.assertEqual(len(campos), 6, "Linha de operação deve ter quatro colunas")
                    self.assertEqual((campos[0], campos[-1]), ("", ""), "Delimitadores da linha")
                    operacao = campos[1].strip()
                    self.assertRegex(operacao, rf"^`{OPERACAO}`$", "Informe uma operação por linha")
                    registradas[operacao[1:-1]] += 1
                    colunas = campos[2:5]
                    self.assertTrue(colunas[0].strip(), "Cenário da contagem ausente")
                    self.assertRegex(
                        colunas[1].strip(),
                        r"^(?:—|.*[0-9].*)$",
                        "Informe a contagem HTTP ou marque a operação fora do tráfego SEI",
                    )
                    self.assertTrue(colunas[2].strip(), "Fonte da contagem ausente")
                    if colunas[1].strip() != "—":
                        self.assertRegex(colunas[2], LINK, "Vincule a fonte da contagem")
        self.assertTrue(esperadas, "Nenhuma operação encontrada no catálogo")
        self.assertEqual(set(registradas), esperadas)
        self.assertFalse([nome for nome, total in registradas.items() if total != 1])


    def test_jornadas_tem_as_cinco_colunas(self) -> None:
        cabecalho = (
            "| Jornada | Primeira etapa | Etapa seguinte | Total | Fonte |\n"
            "| --- | --- | --- | --- | --- |\n"
        )
        for nome in PARTES_DAS_JORNADAS:
            texto = (PASTA_DA_MATRIZ / nome).read_text(encoding="utf-8")
            self.assertEqual(texto.count(cabecalho), 1, f"Tabela de jornadas ausente ou duplicada em {nome}")
            tabela = texto.split(cabecalho, 1)[1].split("\n\n", 1)[0]
            for linha in tabela.splitlines():
                with self.subTest(arquivo=nome, linha=linha):
                    campos = re.split(r"(?<!\\)\|", linha)
                    self.assertEqual(len(campos), 7, "Linha de jornada deve ter cinco colunas")
                    self.assertEqual((campos[0], campos[-1]), ("", ""), "Delimitadores da linha")
                    self.assertTrue(all(campo.strip() for campo in campos[1:-1]), "Coluna vazia")
                    self.assertRegex(campos[-2], LINK, "Vincule a fonte da contagem")

    def test_links_locais_da_matriz_apontam_para_fontes_existentes(self) -> None:
        for nome in (*PARTES_DA_MATRIZ, *PARTES_DAS_JORNADAS):
            arquivo = PASTA_DA_MATRIZ / nome
            for numero, linha in enumerate(arquivo.read_text(encoding="utf-8").splitlines(), 1):
                for destino in re.findall(LINK, linha):
                    referencia = urlsplit(destino)
                    if referencia.scheme or referencia.netloc or not referencia.path:
                        continue

                    with self.subTest(arquivo=nome, linha=numero, destino=destino):
                        caminho = (arquivo.parent / unquote(referencia.path)).resolve()
                        self.assertTrue(caminho.is_relative_to(RAIZ), "Fonte fora do repositório")
                        self.assertTrue(caminho.exists(), "Fonte local ausente")
                        ancora = re.fullmatch(LINHAS_DO_ARQUIVO, referencia.fragment)
                        if ancora:
                            self.assertTrue(caminho.is_file(), "A âncora deve apontar para um arquivo")
                            inicio = int(ancora[1])
                            fim = int(ancora[2] or ancora[1])
                            total = len(caminho.read_bytes().splitlines())
                            self.assertTrue(1 <= inicio <= fim <= total, "Âncora fora do arquivo")


if __name__ == "__main__":
    unittest.main()
