# SPDX-License-Identifier: Apache-2.0
"""The cases of a merge's version, each in a repository made for it."""

import re
import subprocess
import tempfile
from pathlib import Path

from producer.cases.outcomes import Cases, refusal
from producer.merges import alone, merge_version


def commit(root: Path, files: dict[str, str], message: str) -> None:
    """Writes `files` into the repository at `root`, and commits them."""
    for name, text in files.items():
        (root / name).write_text(text, encoding="utf-8")
    words = [
        "-c",
        "user.name=case",
        "-c",
        "user.email=case@example.invalid",
        "-c",
        "commit.gpgsign=false",
    ]
    for line in (["add", "--all"], [*words, "commit", "--quiet", "--no-verify", "-m", message]):
        subprocess.run(
            ["git", "-C", str(root), *line], check=True, capture_output=True, env=alone()
        )


def manifest(version: str, more: str = "") -> str:
    """A root `Cargo.toml` that states `version`, and `more` after it."""
    return f'[workspace.package]\nversion = "{version}"\n{more}'


def precedes(lower: str, higher: str) -> bool:
    """Whether `lower` comes before `higher` in SemVer's order, for versions
    of the form `X.Y.Z-<identifiers>` with one core."""

    def key(version: str) -> list[tuple[int, int | str]]:
        identifiers = version.partition("-")[2].split(".")
        return [(0, int(part)) if part.isdigit() else (1, part) for part in identifiers]

    return key(lower) < key(higher)


def merge_cases() -> Cases:
    """A merge's version counts the commits since the version moved, whatever
    else changes the manifest, orders between the versions that the line moves
    through, and is never given twice, a revert of a move among them; it is
    refused on a stable version and on a shallow history."""
    results: Cases = []
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder) / "repository"
        root.mkdir()
        subprocess.run(["git", "init", "--quiet", "-b", "main", str(root)], check=True, env=alone())
        commit(root, {"Cargo.toml": manifest("0.1.0-alpha.0")}, "start")
        commit(root, {"README.md": "a\n"}, "a page")
        commit(
            root, {"Cargo.toml": manifest("0.1.0-alpha.1")}, "move the version to the next alpha"
        )
        at_cut = merge_version(root)
        commit(
            root,
            {
                "Cargo.toml": manifest(
                    "0.1.0-alpha.1", '[workspace.dependencies]\nserde = { version = "1" }\n'
                )
            },
            "a dependency",
        )
        commit(root, {"README.md": "b\n"}, "another page")
        later = merge_version(root)
        results.append(
            (
                "a merge's version counts 0 at the commit that moves the version",
                at_cut == "0.1.0-alpha.1.0",
            )
        )
        results.append(
            (
                (
                    "a merge's version counts every commit since the version moved, one that "
                    "changes the manifest's other lines among them"
                ),
                later == "0.1.0-alpha.1.2",
            )
        )
        results.append(
            (
                (
                    "a merge's version stands after the version that it counts from, after the "
                    "merges' versions before it, and before the version that the line moves to next"
                ),
                precedes("0.1.0-alpha.1", at_cut)
                and precedes(at_cut, later)
                and precedes(later, "0.1.0-alpha.2")
                and re.fullmatch(r"[0-9A-Za-z_][0-9A-Za-z_.-]{0,127}", later) is not None,
            )
        )
        shallow = Path(folder) / "shallow"
        subprocess.run(
            ["git", "clone", "--quiet", "--depth", "1", f"file://{root}", str(shallow)],
            check=True,
            capture_output=True,
            env=alone(),
        )
        said = refusal(lambda: merge_version(shallow))
        results.append(
            (
                "a merge's version is refused on a shallow history",
                "the checkout's history is shallow" in said,
            )
        )
        given = [at_cut, "0.1.0-alpha.1.1", later]
        commit(root, {"Cargo.toml": manifest("0.1.0-alpha.2")}, "move the version")
        given.append(merge_version(root))
        commit(
            root,
            {
                "Cargo.toml": manifest(
                    "0.1.0-alpha.1", '[workspace.dependencies]\nserde = { version = "1" }\n'
                )
            },
            "revert the move",
        )
        given.append(merge_version(root))
        commit(root, {"README.md": "c\n"}, "a page after the revert")
        given.append(merge_version(root))
        results.append(
            (
                (
                    "a merge's version after a reverted move of the version goes on counting from "
                    "the first commit that set it, and repeats none given before"
                ),
                given[3:] == ["0.1.0-alpha.2.0", "0.1.0-alpha.1.4", "0.1.0-alpha.1.5"]
                and len(set(given)) == len(given),
            )
        )
        commit(root, {"Cargo.toml": manifest("0.1.0")}, "a stable release")
        said = refusal(lambda: merge_version(root))
        results.append(
            (
                (
                    "a merge's version is refused where the version is no alpha, beta or release "
                    "candidate"
                ),
                "`0.1.0` is no alpha, beta or release candidate" in said,
            )
        )
    return results
