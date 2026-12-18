# SPDX-License-Identifier: Apache-2.0
"""What stands in the cases for the programs that the producer runs: cargo
and cargo-about, as a function that runs a command, and cargo as a program
that a command of `package.py` finds."""

import subprocess
from pathlib import Path

from producer.files import write_bytes
from producer.notices import Notices, Run


def listing(crates: frozenset[str]) -> list[str]:
    """The lines by which `cargo tree` lists `crates`, each given as
    `<name> <version>`."""
    return [" v".join(crate.split()) for crate in sorted(crates)]


def stand_in_run(notices: Notices, fails: str = "", ran: list[str] | None = None) -> Run:
    """What runs cargo and cargo-about in the cases, on a machine with no
    network, whose lock may not change: `cargo fetch --locked` does nothing,
    `cargo tree` lists the crates that `notices` give its target, and
    `generate` writes the notices' text. Any other command fails, and so do
    one that could reach the network and the one whose second word is
    `fails`. Each command's second word is added to `ran`."""

    def run(line: list[str]) -> subprocess.CompletedProcess[str]:
        if ran is not None:
            ran.append(line[1])
        offline = "--frozen" in line or line[1:] == ["fetch", "--locked"]
        ended = 0 if offline and line[1] != fails else 1
        printed = ""
        if ended == 0 and line[1] == "tree":
            crates = notices.linked[line[line.index("--target") + 1]]
            printed = "".join(f"{crate}\n" for crate in listing(crates))
        elif ended == 0 and line[1] == "generate":
            Path(line[line.index("--output-file") + 1]).write_bytes(notices.text)
        elif line[1] != "fetch":
            ended = 1
        return subprocess.CompletedProcess(line, ended, printed, "it failed" if ended else "")

    return run


def stand_in_cargo(tools: Path, crates: frozenset[str]) -> Path:
    """A stand-in for the program cargo in the folder `tools`, which it
    returns: asked for a program's crates with nothing fetched, it lists
    `crates`; asked for anything else, it fails."""
    lines = " ".join(f"'{line}'" for line in listing(crates))
    script = f"""#!/bin/sh
case " $* " in
*" tree --frozen "*) printf '%s\\n' {lines} ;;
*) exit 1 ;;
esac
"""
    write_bytes(tools / "cargo", script.encode(), 0o755)
    return tools
