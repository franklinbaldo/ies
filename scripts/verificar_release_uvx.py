"""Valida uma tag de publicacao Rust/uvx antes de distribuir wheels (#346)."""

import re
import sys
import tomllib
from pathlib import Path


def conferir_tag(tag: str, raiz: Path) -> str:
    if re.fullmatch(r"v0\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)", tag) is None:
        raise ValueError("tag de release deve permanecer em v0.MINOR.PATCH")

    with (raiz / "Cargo.toml").open("rb") as arquivo:
        cargo = tomllib.load(arquivo)
    with (raiz / "crates" / "iesei" / "Cargo.toml").open("rb") as arquivo:
        iesei = tomllib.load(arquivo)
    with (raiz / "pyproject.toml").open("rb") as arquivo:
        projeto = tomllib.load(arquivo)
    with (raiz / "Cargo.lock").open("rb") as arquivo:
        lock = tomllib.load(arquivo)

    if cargo["package"]["name"] != "ies-sei":
        raise ValueError("nome do pacote raiz Cargo diferente de ies-sei")
    if iesei["package"]["name"] != "iesei":
        raise ValueError("nome do pacote crates/iesei diferente de iesei")
    if projeto["project"]["name"] != "ies-sei":
        raise ValueError("nome de distribuicao Python diferente de ies-sei")

    versao_rust = cargo["package"]["version"]
    versao_iesei = iesei["package"]["version"]
    dep_iesei = cargo.get("dependencies", {}).get("iesei")
    if not isinstance(dep_iesei, dict) or "version" not in dep_iesei:
        raise ValueError("dependencia iesei em Cargo.toml sem versao declarada")
    versao_dep_iesei = dep_iesei["version"]
    versao_python = projeto["project"]["version"]

    raiz_ies = [p["version"] for p in lock["package"] if p["name"] == "ies-sei"]
    if len(raiz_ies) != 1:
        raise ValueError("Cargo.lock deve conter um pacote ies-sei")
    lock_iesei = [p["version"] for p in lock["package"] if p["name"] == "iesei"]
    if len(lock_iesei) != 1:
        raise ValueError("Cargo.lock deve conter um pacote iesei")

    if raiz_ies[0] != versao_rust or lock_iesei[0] != versao_rust:
        raise ValueError("Cargo.lock diverge da versao do IES")
    if versao_iesei != versao_rust or versao_dep_iesei != versao_rust:
        raise ValueError("versao de iesei diverge da versao do pacote raiz ies-sei")
    if versao_rust != versao_python or tag != f"v{versao_rust}":
        raise ValueError(
            f"tag {tag!r} difere das versoes Cargo ({versao_rust}) "
            f"e pyproject ({versao_python})"
        )
    return versao_rust


def main() -> int:
    if len(sys.argv) not in (2, 3):
        print("uso: verificar_release_uvx.py TAG [RAIZ]", file=sys.stderr)
        return 2
    raiz = Path(sys.argv[2]) if len(sys.argv) == 3 else Path(__file__).resolve().parents[1]
    try:
        versao = conferir_tag(sys.argv[1], raiz)
    except (ValueError, OSError, KeyError, tomllib.TOMLDecodeError) as erro:
        print(f"release recusada: {erro}", file=sys.stderr)
        return 1
    print(f"Versao conferida: {versao}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
