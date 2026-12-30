# SPDX-License-Identifier: Apache-2.0
"""What stands in the cases for the programs that the producer runs: cargo
and cargo-about, as a function that runs a command, and cargo as a program
that a command of `package.py` finds."""

import hashlib
import shutil
import subprocess
from pathlib import Path

from producer.files import write_bytes
from producer.notices import FONTS, LINKED, PAGES_LOCK, WRITTEN_FROM, Notices, Run, font_licences
from producer.release import PROGRAM_CRATE, ROOT

# What a command of `package.py` that checks a wheel reads of a checkout,
# besides `packaging/`.
CHECKED = ("Cargo.toml", "Cargo.lock", "LICENSE", "NOTICE", "rust-toolchain.toml")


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


def stand_in_checkout(folder: Path, notices: Notices, held: Path) -> Path:
    """A checkout in `folder`, which it returns: this one's `packaging/` and
    the files beside it that a wheel is checked by, but with `linked.toml`
    recording the standard library's account of `notices`. The account is
    read from no toolchain where a wheel is checked, so the cases check a
    wheel that carries a stand-in for it against a checkout that records the
    stand-in's sum. The folder of notices `held` is held to that checkout."""
    skipped = shutil.ignore_patterns("names")
    shutil.copytree(ROOT / "packaging", folder / "packaging", ignore=skipped)
    for name in CHECKED:
        shutil.copyfile(ROOT / name, folder / name)
    for path in (PAGES_LOCK, *(FONTS / name for name in font_licences())):
        write_bytes(folder / path.relative_to(ROOT), path.read_bytes())
    crate = PROGRAM_CRATE.relative_to(ROOT) / "Cargo.toml"
    write_bytes(folder / crate, (ROOT / crate).read_bytes())
    linked = folder / LINKED.relative_to(ROOT)
    record = LINKED.read_text(encoding="utf-8").rpartition('sha256 = "')[2].partition('"')[0]
    text = linked.read_text(encoding="utf-8").replace(record, notices.library_sha256)
    linked.write_text(text, encoding="utf-8")
    ours = LINKED.relative_to(ROOT).as_posix()
    sums = (held / WRITTEN_FROM).read_text(encoding="utf-8").splitlines(keepends=True)
    theirs = f"{hashlib.sha256(text.encode()).hexdigest()}  {ours}\n"
    lines = [theirs if line.endswith(f"  {ours}\n") else line for line in sums]
    (held / WRITTEN_FROM).write_text("".join(lines), encoding="utf-8")
    return folder
