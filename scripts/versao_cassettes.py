"""Gate barato e independente do banco descartável (não ies.sqlite3)."""
import re
import sqlite3
from pathlib import Path

CRATE = Path("crates/iesei")
EXPECTED = CRATE / "tests/support/versao_banco_cassettes.rs"
SCHEMA = CRATE / "src/banco_cassettes.rs"
MIGRATIONS = CRATE / "migrations"


def inclui(texto: str) -> list[str]:
    # Gramática deliberadamente estreita: consome todo o concat!, sem
    # interpretar comentários ou aceitar SQL literal extra.
    bloco = re.match(
        r'\A(?:[ \t]*(?://[^\n]*|use [\w:{} ,]+;)?\n)*'
        r'pub const ESQUEMA: &str = concat!\(\n(.*?)^\);[ \t]*$',
        texto, re.M | re.S,
    )
    if bloco is None:
        raise ValueError("ESQUEMA: declaração fora da gramática esperada")
    linhas = bloco[1].splitlines()
    nomes = []
    for i, linha in enumerate(linhas):
        if i % 2 == 0:
            sufixo = r',?' if i == len(linhas) - 1 else ','
            item = re.fullmatch(
                r'\s*include_str!\("\.\./migrations/([0-9]{4}_[a-z0-9_]+\.sql)"\)'
                + sufixo + r'\s*', linha,
            )
            if item is None:
                raise ValueError(f"ESQUEMA: include inválido: {linha}")
            nomes.append(item[1])
        elif linha.strip() != r'"\n",':
            raise ValueError(f"ESQUEMA: separador inválido: {linha}")
    if not linhas or len(linhas) % 2 == 0:
        raise ValueError("ESQUEMA: cadeia vazia ou termina em separador")
    return nomes


def verifica(raiz: Path) -> int:
    esperado = re.fullmatch(
        r'const EXPECTED_USER_VERSION: i64 = ([1-9][0-9]*);\s*',
        (raiz / EXPECTED).read_text(encoding="utf-8"),
    )
    if esperado is None:
        raise ValueError("sentinela: literal nominal inválido")
    arquivos = sorted((raiz / MIGRATIONS).glob("*.sql"))
    nomes = [p.name for p in arquivos]
    for i, nome in enumerate(nomes, 1):
        if not re.fullmatch(fr'{i:04d}_[a-z0-9_]+\.sql', nome):
            raise ValueError(f"migração {i:04d}: arquivo inesperado {nome}")
    if len(nomes) != int(esperado[1]):
        raise ValueError(f"sentinela {esperado[1]} != {len(nomes)} migrações")
    if inclui((raiz / SCHEMA).read_text(encoding="utf-8")) != nomes:
        raise ValueError("ESQUEMA: sequência de includes difere dos arquivos em disco")
    sqls = [arquivo.read_bytes().decode("utf-8") for arquivo in arquivos]
    banco = sqlite3.connect(":memory:")
    escritas = []

    def autoriza(acao, arg1, arg2, _db, _origem):
        if acao == sqlite3.SQLITE_PRAGMA and arg1.lower() == "user_version" and arg2 is not None:
            escritas.append(arg2)
        return sqlite3.SQLITE_OK

    try:
        banco.set_authorizer(autoriza)
        for i, (arquivo, sql) in enumerate(zip(arquivos, sqls), 1):
            escritas.clear()
            banco.executescript(sql)
            versao = banco.execute("PRAGMA user_version").fetchone()[0]
            if len(escritas) != 1 or versao != i:
                raise ValueError(
                    f"{arquivo.name}: versão {versao} (esperada {i}), "
                    f"{len(escritas)} atribuições PRAGMA (esperada 1)"
                )
    finally:
        banco.close()
    # Cada executescript acima pode terminar uma instrução ou fazer commit
    # implícito entre arquivos. Reproduza também o concat! real, em banco novo.
    banco = sqlite3.connect(":memory:")
    try:
        try:
            banco.executescript("\n".join(sqls))
        except sqlite3.Error as erro:
            raise ValueError(f"concatenação: {erro}") from erro
        versao = banco.execute("PRAGMA user_version").fetchone()[0]
        if versao != int(esperado[1]):
            raise ValueError(f"concatenação: versão {versao} (esperada {esperado[1]})")
        if banco.in_transaction:
            raise ValueError("concatenação: transação aberta")
    finally:
        banco.close()
    # Um comentário de bloco aberto pode engolir a próxima migração sem
    # mudar a versão final nem o autocommit. Exija fronteiras lexicais
    # completas com o próprio SQLite, inclusive para CREATE TRIGGER.
    for arquivo, sql in zip(arquivos, sqls):
        if not sqlite3.complete_statement(sql):
            raise ValueError(f"{arquivo.name}: fronteira SQL incompleta")
    return len(nomes)


if __name__ == "__main__":
    try:
        total = verifica(Path(__file__).resolve().parents[1])
    except (OSError, ValueError, sqlite3.Error) as erro:
        raise SystemExit(f"versão cassettes: {erro}") from erro
    print(f"versão cassettes: {total} migrações; SQLite {sqlite3.sqlite_version}")
