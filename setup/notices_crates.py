"""Rust crates for THIRD-PARTY-NOTICES.txt: which crates ship, and their licence files."""

import glob
import json
import os
import re
import subprocess
import tomllib
from typing import Dict, List, Optional, Tuple

ROOT_CRATES = ("formtray", "formtray-cli")
LICENCE_PREFIXES = ("LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT", "UNLICENSE", "AUTHORS")
Crate = Tuple[str, str]


def locked_crates(workspace: str, roots: Tuple[str, ...] = ROOT_CRATES) -> List[Crate]:
    """Every registry crate the shipped programs depend on, from the workspace Cargo.lock, all platforms."""
    with open(os.path.join(workspace, "Cargo.lock"), "rb") as handle:
        packages = tomllib.load(handle)["package"]
    versions: Dict[str, List[str]] = {}
    for package in packages:
        versions.setdefault(package["name"], []).append(package["version"])
    by_key = {(p["name"], p["version"]): p for p in packages}
    queue = [(p["name"], p["version"]) for p in packages if p["name"] in roots and "source" not in p]
    missing = set(roots) - {name for name, _version in queue}
    if missing:
        raise ValueError(f"Cargo.lock has no workspace crate named {', '.join(sorted(missing))}")
    seen = set(queue)
    while queue:
        key = queue.pop()
        for spec in by_key[key].get("dependencies", []):
            dep = _dependency(spec, versions)
            if dep not in seen:
                seen.add(dep)
                queue.append(dep)
    return sorted(crate for crate in seen if "source" in by_key[crate])


def _dependency(spec: str, versions: Dict[str, List[str]]) -> Crate:
    parts = spec.split(" ")
    if len(parts) >= 2:
        return parts[0], parts[1]
    return parts[0], versions[parts[0]][0]


def cargo_metadata(workspace: str, offline: bool) -> Dict[Crate, dict]:
    cargo = os.environ.get("CARGO", "cargo")
    command = [cargo, "metadata", "--format-version", "1", "--locked"] + (["--offline"] if offline else [])
    try:
        done = subprocess.run(command, cwd=workspace, capture_output=True, text=True, check=True, timeout=900)
    except (OSError, subprocess.SubprocessError):
        return {}
    return {(p["name"], p["version"]): p for p in json.loads(done.stdout)["packages"]}


def _registry_manifest(crate: Crate) -> Optional[str]:
    home = os.environ.get("CARGO_HOME", os.path.join(os.path.expanduser("~"), ".cargo"))
    found = glob.glob(os.path.join(home, "registry", "src", "*", f"{crate[0]}-{crate[1]}", "Cargo.toml"))
    return found[0] if found else None


def _from_manifest(path: str) -> dict:
    with open(path, "rb") as handle:
        package = tomllib.load(handle).get("package", {})
    return {"license": package.get("license"), "license_file": package.get("license-file"),
            "repository": package.get("repository"), "manifest_path": path}


def describe(crate: Crate, metadata: Dict[Crate, dict]) -> dict:
    meta = metadata.get(crate)
    if meta is None:
        manifest = _registry_manifest(crate)
        meta = _from_manifest(manifest) if manifest else {}
    folder = os.path.dirname(meta["manifest_path"]) if meta.get("manifest_path") else None
    files = _licence_files(folder, meta.get("license_file")) if folder and os.path.isdir(folder) else []
    return {
        "licence": meta.get("license") or ("see licence file" if meta.get("license_file") else "unknown here"),
        "source": meta.get("repository") or f"https://crates.io/crates/{crate[0]}/{crate[1]}",
        "files": files,
        "state": "files" if files else ("no-files" if folder and os.path.isdir(folder) else "missing"),
    }


def _licence_files(folder: str, named: Optional[str]) -> List[Tuple[str, str]]:
    names = sorted(name for name in os.listdir(folder) if name.upper().startswith(LICENCE_PREFIXES)
                   and os.path.isfile(os.path.join(folder, name)))
    if named and named not in names and os.path.isfile(os.path.join(folder, named)):
        names.append(named)
    files = []
    for name in names:
        with open(os.path.join(folder, name), "r", encoding="utf-8", errors="replace") as handle:
            files.append((name, handle.read()))
    return files


VENDORED_DIR = os.path.join("setup", "licence_texts", "crate")
SOURCE_NAME = "SOURCE.txt"
SOURCE_URL = re.compile(r"^\s+(\S+): (https://\S+)$")


def vendored_texts(repo: str, crate: Crate) -> Optional[Tuple[List[Tuple[str, str]], str]]:
    """Upstream licence texts kept in the repo for a crate whose published package carries none.

    Each folder setup/licence_texts/crate/<name>-<version>/ holds the texts and a SOURCE.txt saying
    where they came from. Returns the texts and a one-line source, or None when the folder is absent.
    """
    folder = os.path.join(repo, VENDORED_DIR, f"{crate[0]}-{crate[1]}")
    source_path = os.path.join(folder, SOURCE_NAME)
    if not os.path.isfile(source_path):
        return None
    with open(source_path, encoding="utf-8") as handle:
        source = handle.read()
    files = []
    for name in sorted(os.listdir(folder)):
        if name != SOURCE_NAME and os.path.isfile(os.path.join(folder, name)):
            with open(os.path.join(folder, name), encoding="utf-8", errors="replace") as handle:
                files.append((name, handle.read()))
    if not files:
        raise ValueError(f"{folder} has a {SOURCE_NAME} but no licence text")
    return files, source_line(source)


def source_line(source: str) -> str:
    """One line naming where vendored texts came from: upstream files at a ref, or the SPDX text used."""
    urls = [match.groups() for match in map(SOURCE_URL.match, source.splitlines()) if match]
    if not urls:
        raise ValueError(f"{SOURCE_NAME} names no source URL")
    listed = "; ".join(f"{name} from {url}" for name, url in urls)
    if source.lower().startswith("reconstructed"):
        return f"no licence file exists upstream, so the text is reconstructed from the SPDX standard text: {listed}."
    return f"the licence texts below are the upstream files: {listed}."
