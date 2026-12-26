# SPDX-License-Identifier: Apache-2.0
"""The tools that `tools/xtask/tools.toml` pins, as the producer takes them.

A tool's version has one home, that file, and its program is the one that
`cargo xtask doctor --install` puts in `target/tools`: nothing here installs one.
"""

import hashlib
import tomllib
from pathlib import Path

from producer.release import ROOT, refuse

TOOLS = ROOT / "tools" / "xtask" / "tools.toml"
# Where `cargo xtask doctor --install` puts the program of each pinned tool.
INSTALLED = ROOT / "target" / "tools" / "bin"

Row = dict[str, str]
"""A row of `tools.toml`: a tool at a version, for one kind of machine."""


def pinned_tools() -> list[Row]:
    """Every row of `tools.toml`."""
    rows = tomllib.loads(TOOLS.read_text(encoding="utf-8"))["tool"]
    return [{key: str(value) for key, value in row.items()} for row in rows]


def pin(rows: list[Row], name: str) -> str:
    """The one version that `rows` pin the tool `name` at. Refused where they
    name it at none, or at more than one."""
    versions = sorted({row["version"] for row in rows if row["name"] == name})
    if len(versions) != 1:
        held = " and ".join(versions) or "no version"
        refuse(
            f"`{TOOLS.relative_to(ROOT)}` pins `{name}` at {held}, "
            "and a tool is taken at the one version that it pins"
        )
    return versions[0]


def pinned_program(rows: list[Row], name: str, folder: Path) -> Path:
    """The program of the pinned tool `name` in `folder`, where the door
    installs it. Refused unless its bytes are those that a row of `name`
    gives, read here before its use."""
    version = pin(rows, name)
    program = folder / name
    sums = {row["program_sha256"] for row in rows if row["name"] == name}
    held = hashlib.sha256(program.read_bytes()).hexdigest() if program.is_file() else None
    if held not in sums:
        refuse(
            f"`{program}` is not the `{name}` {version} that "
            f"`{TOOLS.relative_to(ROOT)}` pins. `cargo xtask doctor --install` puts it there"
        )
    return program
