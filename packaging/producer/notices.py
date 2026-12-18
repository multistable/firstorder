# SPDX-License-Identifier: Apache-2.0
"""The notices of what the program links, and the crates that they must name.

cargo-about writes the notices, one file for every platform. cargo lists the
crates that the program of each platform is built from, with the features that
its build resolves. The two read the same lock by different code, and the
notices are refused unless they name exactly what cargo lists.
"""

import re
import subprocess
import sys
import tempfile
import tomllib
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path

from producer.files import write_bytes
from producer.pins import INSTALLED, pinned_program, pinned_tools
from producer.release import NOTICES, PROGRAM, PROGRAM_CRATE, ROOT, Release

ABOUT = ROOT / "packaging" / "notices" / "about.toml"
TEMPLATE = ROOT / "packaging" / "notices" / "notices.hbs"
POLICY = ROOT / "deny.toml"

# A line of `cargo tree --prefix none --format {p}`: a crate, its version, and
# in brackets its path, that it is a procedural macro, or that it was listed above.
LISTED = re.compile(r"(?P<name>\S+) v(?P<version>\S+)(?: \(.*\))?")

Run = Callable[[list[str]], subprocess.CompletedProcess[str]]
"""What runs a command, given as its words, and returns how it ended."""


@dataclass(frozen=True)
class Notices:
    """The notices that a wheel holds, and the crates, each as `<name>
    <version>`, that the program of each target links."""

    text: bytes
    linked: dict[str, frozenset[str]]

    def unnamed(self, target: str, text: bytes | None = None) -> list[str]:
        """The crates that the program of `target` links and that the notices
        `text`, or these, do not name."""
        return sorted(self.linked[target] - named(self.text if text is None else text))


def named(notices: bytes) -> frozenset[str]:
    """The crates that notices name: each line `- <name> <version>` below a
    line `Used by:`, as the template writes them."""
    found: set[str] = set()
    listing = False
    for line in notices.decode("utf-8", errors="replace").splitlines():
        if listing and line.startswith("- "):
            found.add(line.removeprefix("- "))
        else:
            listing = line == "Used by:"
    return frozenset(found)


def listed(tree: str) -> frozenset[str]:
    """The crates of a listing by `cargo tree`, each as `<name> <version>`.
    A line in another form is refused, so that no crate is passed over."""
    found: set[str] = set()
    for line in filter(None, (line.strip() for line in tree.splitlines())):
        crate = LISTED.fullmatch(line)
        if crate is None:
            sys.exit(f"package.py: cargo lists a crate in a form that is not read here: `{line}`.")
        found.add(f"{crate['name']} {crate['version']}")
    return frozenset(found)


def unfit(text: bytes, linked: dict[str, frozenset[str]]) -> list[str]:
    """What is wrong with notices against the crates that each target's
    program links: a crate that they do not name, or one that they name and no
    program links."""
    names = named(text)
    problems = [
        f"they do not name `{crate}`, which the program of `{target}` links"
        for target in sorted(linked)
        for crate in sorted(linked[target] - names)
    ]
    every = frozenset().union(*linked.values())
    problems += [
        f"they name `{crate}`, which the program of no platform links"
        for crate in sorted(names - every)
    ]
    return problems


def crates_file(target: str) -> str:
    """The name of the file that lists the crates of `target`'s program."""
    return f"crates-{target}.txt"


def read_notices(folder: Path, release: Release) -> Notices:
    """The notices and each platform's crates, from the folder that `notices`
    wrote them to. Refused where a file is missing, or where a list is not one
    of this checkout's program at its version."""
    try:
        text = (folder / NOTICES).read_bytes()
        linked = {
            platform["target"]: frozenset(
                (folder / crates_file(platform["target"])).read_text(encoding="utf-8").splitlines()
            )
            for platform in release.platforms
        }
    except OSError as missing:
        sys.exit(
            f"package.py: `{folder}` does not hold the notices and each platform's crates "
            f"(`{missing.filename}`). `package.py notices --out {folder}` writes them."
        )
    program = f"{PROGRAM} {release.version}"
    stale = sorted(target for target, crates in linked.items() if program not in crates)
    if stale:
        sys.exit(
            f"package.py: `{folder / crates_file(stale[0])}` does not list `{program}`, "
            f"this checkout's program. `package.py notices --out {folder}` writes it again."
        )
    return Notices(text, linked)


def keep(notices: Notices, out: Path) -> None:
    """Writes `notices` into the folder `out`, as `read_notices` reads them."""
    write_bytes(out / NOTICES, notices.text)
    for target, crates in notices.linked.items():
        listing = "".join(f"{crate}\n" for crate in sorted(crates))
        write_bytes(out / crates_file(target), listing.encode())


def at_root(line: list[str]) -> subprocess.CompletedProcess[str]:
    """A run of the command `line` at the repository's root, where cargo
    takes the toolchain that `rust-toolchain.toml` names."""
    return subprocess.run(line, cwd=ROOT, check=False, capture_output=True, text=True)


def printed(run: Run, line: list[str]) -> str:
    """What the command `line` prints, run by `run`. Refused in the command's
    own words where it fails."""
    done = run(line)
    if done.returncode != 0:
        name = " ".join(Path(word).name for word in line[:2])
        sys.exit(f"package.py: `{name}` failed: {done.stderr.strip()}")
    return done.stdout


def made_notices(release: Release, about: Path, run: Run = at_root) -> Notices:
    """The notices, written by the cargo-about at `about`, and for each
    platform the crates that cargo lists for its program. cargo fetches the
    lock's crates first, and no command after that may reach the network: a
    licence's text is the one that the crate's own package holds. The notices
    are refused unless they name exactly the crates that cargo lists
    (`unfit`). `run` runs each command: `at_root`, but in the producer's own
    cases, which hand it a stand-in."""
    manifest = str(PROGRAM_CRATE / "Cargo.toml")
    printed(run, ["cargo", "fetch", "--locked"])
    linked = {}
    for platform in release.platforms:
        line = ["cargo", "tree", "--frozen", "--manifest-path", manifest]
        line += ["--target", platform["target"], "--edges", "normal"]
        line += ["--prefix", "none", "--format", "{p}"]
        linked[platform["target"]] = listed(printed(run, line))
    with tempfile.TemporaryDirectory() as folder:
        written = Path(folder) / NOTICES
        line = [str(about), "generate", "--frozen", "--fail", "--config", str(ABOUT)]
        line += ["--manifest-path", manifest, "--output-file", str(written), str(TEMPLATE)]
        printed(run, line)
        text = written.read_bytes()
    problems = unfit(text, linked)
    if problems:
        sys.exit("package.py: the notices are wrong: " + "; ".join(problems) + ".")
    return Notices(text, linked)


def write_notices(release: Release, out: Path) -> None:
    """Writes into `out` the notices, and for each platform the crates that
    its program links (`made_notices`), with the cargo-about that the door
    pins and installs, and no other."""
    notices = made_notices(release, pinned_program(pinned_tools(), "cargo-about", INSTALLED))
    keep(notices, out)
    print(f"{out / NOTICES}: names the {len(named(notices.text))} crates that the programs link")


def policy(release: Release) -> tuple[dict[str, list[str]], list[str], list[str]]:
    """cargo-about's configuration, the licences that `deny.toml` allows, and
    the targets of `release.toml`, as the files here state them."""
    about = tomllib.loads(ABOUT.read_text(encoding="utf-8"))
    allowed = tomllib.loads(POLICY.read_text(encoding="utf-8"))["licenses"]["allow"]
    return about, allowed, [platform["target"] for platform in release.platforms]


def policy_gaps(about: dict[str, list[str]], allowed: list[str], targets: list[str]) -> list[str]:
    """Where cargo-about's configuration `about` states again what has
    another home: the licences `allowed`, and the release's `targets`. Each
    pair is the same list, or it is named here."""
    gaps = []
    if sorted(about["accepted"]) != sorted(allowed):
        gaps.append("`accepted` is not `allow` of `deny.toml`")
    if sorted(about["targets"]) != sorted(targets):
        gaps.append("`targets` are not the targets of `packaging/release.toml`")
    return gaps
