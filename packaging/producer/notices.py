# SPDX-License-Identifier: Apache-2.0
"""The notices of what the program links, and the crates that they must name.

cargo-about writes the notices of the crates, one file for every platform.
cargo lists the crates that the program of each platform is built from, with
the features that its build resolves. The two read the same lock by different
code, and the notices are refused unless they name exactly what cargo lists.

A Linux program links two things more, which no crate names: musl and LLVM's
libunwind, from the standard library of its target. The notice of each is its
project's own file, kept beside the template unchanged, and written whole into
the notices where the template names it. The template names every kept file
once and no other, and no line that names one is left in the notices.

Every program carries the built pages of the app, which hold packages and
fonts of others. The build of the pages lists its packages with their licences,
in the bundle's `licenses.md`, and each font's licence stands beside the font;
each file is written whole into the notices, where the template names it.

Every program links the standard library, which is built from other crates.
Its own account of their licences comes with the pinned toolchain; a wheel
carries it whole beside the notices, held to the sum that `linked.toml`
records, and is checked against that sum alone, with no toolchain.

The folder that holds the notices says the sums of what they were written
from, and is held to this checkout by them. Where a wheel is packed, cargo is
asked for its target's crates again: a manifest can change what is linked and
move none of those sums.
"""

import hashlib
import re
import subprocess
import tempfile
import tomllib
from collections.abc import Callable
from dataclasses import dataclass, replace
from pathlib import Path

from producer.files import write_bytes
from producer.pins import INSTALLED, Row, pinned_program, pinned_tools
from producer.release import NOTICES, PROGRAM_CRATE, ROOT, Release, refuse

FOLDER = ROOT / "packaging" / "notices"
ABOUT = FOLDER / "about.toml"
TEMPLATE = FOLDER / "notices.hbs"
LINKED = FOLDER / "linked.toml"
POLICY = ROOT / "deny.toml"
LOCK = ROOT / "Cargo.lock"
TOOLCHAIN = ROOT / "rust-toolchain.toml"
# The app's built pages, which every program embeds, and in them the list of the
# packages that they hold.
BUNDLE = ROOT / "ui" / "bundle" / "files"
PACKAGES = "licenses.md"
# The lock that the pages' packages are taken by, and the folder of their fonts.
PAGES_LOCK = ROOT / "ui" / "pnpm-lock.yaml"
FONTS = ROOT / "ui" / "design-system" / "fonts"
# The file of a folder of notices that says what they were written from.
WRITTEN_FROM = "written-from.sha256"

# A line of `cargo tree --prefix none --format {p}`: a crate, its version, and
# in brackets its path, that it is a procedural macro, or that it was listed above.
LISTED = re.compile(r"(?P<name>\S+) v(?P<version>\S+)(?: \(.*\))?")
# The line by which the template names a kept file, where the file is to stand.
PLACE = re.compile(rb"<<< (?P<name>.+) >>>")

Run = Callable[[list[str]], subprocess.CompletedProcess[str]]
"""What runs a command, given as its words, and returns how it ended."""

Kept = dict[str, str]
"""A record of `linked.toml`: a file kept beside it, the compiler whose
standard library it was read for, where it is from, and its sum."""


@dataclass(frozen=True)
class Notices:
    """The notices that a wheel holds, and the crates, each as `<name>
    <version>`, that the program of each target links; and the standard
    library's account that a wheel carries beside them: its sum, as
    `linked.toml` records it, and, where a wheel is packed, its bytes."""

    text: bytes
    linked: dict[str, frozenset[str]]
    library_sha256: str = ""
    library: bytes = b""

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
            refuse(f"cargo lists a crate in a form that is not read here: `{line}`")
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


def kept_records() -> list[Kept]:
    """The records of `linked.toml`: one for each file kept beside it."""
    records = tomllib.loads(LINKED.read_text(encoding="utf-8"))["kept"]
    return [{key: str(value) for key, value in record.items()} for record in records]


def library_record() -> Kept:
    """The record of `linked.toml` of the standard library's account: the
    file, the compiler it was read for, where the toolchain holds it, and its
    sum."""
    record = tomllib.loads(LINKED.read_text(encoding="utf-8"))["library"]
    return {key: str(value) for key, value in record.items()}


def toolchain() -> str:
    """The compiler that `rust-toolchain.toml` pins."""
    return str(tomllib.loads(TOOLCHAIN.read_text(encoding="utf-8"))["toolchain"]["channel"])


def unread(records: list[Kept], rust: str) -> list[str]:
    """The kept files that were read for another compiler than `rust`. What a
    Linux program links of musl and of libunwind comes with the compiler's
    standard library, so each is read again when the compiler moves."""
    return [
        f"`{record['file']}` was read for Rust {record['rust']}, and not for {rust}"
        for record in records
        if record["rust"] != rust
    ]


def kept_files(records: list[Kept], folder: Path = FOLDER) -> dict[str, bytes]:
    """The bytes of each kept file in `folder`, by its name. Refused unless
    they are those that its record sums: the file is another project's own
    notice, and it is carried whole and unchanged."""
    files = {}
    for record in records:
        path = folder / record["file"]
        held = path.read_bytes() if path.is_file() else b""
        if hashlib.sha256(held).hexdigest() != record["sha256"]:
            refuse(
                f"`{path}` is not the file that `{LINKED.relative_to(ROOT)}` "
                f"records, from {record['source']}. It is that project's own notice, "
                "and is carried whole and unchanged"
            )
        files[record["file"]] = held
    return files


def font_licences() -> dict[str, bytes]:
    """The licence of each font that the app's pages hold, by its file's name."""
    return {path.name: path.read_bytes() for path in sorted(FONTS.glob("OFL-*.txt"))}


def page_notices(bundle: Path = BUNDLE) -> dict[str, bytes]:
    """The notices of what the app's pages hold: the list of their packages, from
    `bundle`, and each font's licence. Refused where the pages are not built, so
    that no notices leave out what a program carries."""
    path = bundle / PACKAGES
    if not path.is_file():
        refuse(
            f"`{path}` is not there, and the notices carry it: it lists the packages of the "
            "app's pages, which every program embeds. Build the pages at the repository's "
            "root: `pnpm --dir ui install --frozen-lockfile`, then "
            "`pnpm --dir ui --recursive run build`"
        )
    return {PACKAGES: path.read_bytes()} | font_licences()


def unplaced(text: bytes) -> list[str]:
    """The name in each line of `text` that is in the form by which the
    template names a kept file: a line that no file stands in the place of."""
    found = (PLACE.fullmatch(line) for line in text.split(b"\n"))
    return [line["name"].decode("utf-8", "replace") for line in found if line]


def placed(text: bytes, kept: dict[str, bytes]) -> bytes:
    """The notices `text` with each file of `kept` in the place of the one
    line that names it, `<<< <its name> >>>`. Refused unless that line stands
    there once, so that no kept file is left out of the notices; and refused
    where such a line names a file that is not kept, so that the line itself
    is not left in them."""
    lines = text.split(b"\n")
    unkept = sorted(set(unplaced(text)) - set(kept))
    if unkept:
        refuse(
            f"what cargo-about writes holds the line `<<< {unkept[0]} >>>`, and "
            f"`{LINKED.relative_to(ROOT)}` records no kept file of that name to stand there"
        )
    for name, held in kept.items():
        line = f"<<< {name} >>>".encode()
        if lines.count(line) != 1:
            refuse(
                f"what cargo-about writes holds the line `<<< {name} >>>` "
                f"{lines.count(line)} times, and the template `{TEMPLATE.relative_to(ROOT)}` "
                "names each kept file once, where it stands in the notices"
            )
        lines[lines.index(line)] = held.removesuffix(b"\n")
    return b"\n".join(lines)


def crates_file(target: str) -> str:
    """The name of the file that lists the crates of `target`'s program."""
    return f"crates-{target}.txt"


def written_from(kept: Path = FOLDER) -> str:
    """The sum of each file of this checkout that the notices are written
    from: the lock, cargo-about's configuration, the template, the kept files
    with their records, the lock of the pages' packages and the licences of
    their fonts. One a line, as `sha256sum` writes them at the repository's
    root. The list of the pages' packages is built, and is in no checkout, so
    the lock stands for it. A kept file is taken as its record sums it
    (`kept_files`), from `kept`: the checkout's own folder, but in the
    producer's own cases."""
    held = {path: path.read_bytes() for path in (LOCK, ABOUT, TEMPLATE, LINKED)}
    held |= {FOLDER / name: data for name, data in kept_files(kept_records(), kept).items()}
    held |= {PAGES_LOCK: PAGES_LOCK.read_bytes()}
    held |= {FONTS / name: data for name, data in font_licences().items()}
    return "".join(
        f"{hashlib.sha256(data).hexdigest()}  {path.relative_to(ROOT).as_posix()}\n"
        for path, data in held.items()
    )


def read_notices(folder: Path, release: Release, kept: Path = FOLDER) -> Notices:
    """The notices and each platform's crates, from the folder that `notices`
    wrote them to. Refused where a file is missing, where a line of the
    notices still names a kept file that was to stand there, or where they
    were written from another lock, template or kept file than this
    checkout's, whose kept files are those of `kept` (`written_from`)."""
    ours = set(written_from(kept).splitlines())
    try:
        text = (folder / NOTICES).read_bytes()
        linked = {
            platform["target"]: frozenset(
                (folder / crates_file(platform["target"])).read_text(encoding="utf-8").splitlines()
            )
            for platform in release.platforms
        }
        theirs = set((folder / WRITTEN_FROM).read_text(encoding="utf-8").splitlines())
    except OSError as missing:
        refuse(
            f"`{folder}` does not hold the notices, each platform's crates and "
            f"what they were written from (`{missing.filename}`). "
            f"`package.py notices --out {folder}` writes them"
        )
    left = unplaced(text)
    if left:
        refuse(
            f"the notices of `{folder}` hold the line `<<< {left[0]} >>>`, where a "
            f"kept file was to stand. `package.py notices --out {folder}` writes them again"
        )
    moved = sorted({line.partition("  ")[2] for line in theirs ^ ours})
    if moved:
        refuse(
            f"the notices of `{folder}` were written from another "
            f"{' and '.join(f'`{name}`' for name in moved)} than this checkout's. "
            f"`package.py notices --out {folder}` writes them again"
        )
    return Notices(text, linked, library_record()["sha256"])


def keep(notices: Notices, out: Path) -> None:
    """Writes `notices` into the folder `out`, as `read_notices` reads them,
    with the sums of what this checkout writes notices from."""
    write_bytes(out / NOTICES, notices.text)
    for target, crates in notices.linked.items():
        listing = "".join(f"{crate}\n" for crate in sorted(crates))
        write_bytes(out / crates_file(target), listing.encode())
    write_bytes(out / WRITTEN_FROM, written_from().encode())


def at_root(line: list[str]) -> subprocess.CompletedProcess[str]:
    """A run of the command `line` at the repository's root, where cargo
    takes the toolchain that `rust-toolchain.toml` names. Refused where the
    machine finds no program of its first word."""
    try:
        return subprocess.run(line, cwd=ROOT, check=False, capture_output=True, text=True)
    except FileNotFoundError:
        refuse(
            f"this machine finds no `{Path(line[0]).name}` to run, and "
            f"`{' '.join(Path(word).name for word in line[:2])}` is asked here"
        )


def printed(run: Run, line: list[str]) -> str:
    """What the command `line` prints, run by `run`. Refused in the command's
    own words where it fails."""
    done = run(line)
    if done.returncode != 0:
        name = " ".join(Path(word).name for word in line[:2])
        refuse(f"`{name}` failed: {done.stderr.strip()}")
    return done.stdout


def with_library(notices: Notices, record: Kept | None = None, run: Run = at_root) -> Notices:
    """`notices` with the standard library's account of the pinned toolchain
    (`toolchain_library`) and the sum that `record`, or `linked.toml`'s,
    holds it to."""
    record = library_record() if record is None else record
    return replace(notices, library_sha256=record["sha256"], library=toolchain_library(record, run))


def toolchain_library(record: Kept, run: Run = at_root) -> bytes:
    """The bytes of the standard library's account, read from the toolchain
    that `rust-toolchain.toml` pins, at the record's `path` under its root.
    Refused where it is not there, and where it is not the bytes that the
    record sums: it is the Rust project's own, carried whole and unchanged.
    `run` runs rustc: `at_root`, but in the producer's own cases."""
    path = Path(printed(run, ["rustc", "--print", "sysroot"]).strip()) / record["path"]
    if not path.is_file():
        refuse(
            f"`{path}` is not there, and a wheel carries the standard library's "
            f"account from it. The `{record['component']}` component of the toolchain that "
            f"`{TOOLCHAIN.relative_to(ROOT)}` pins, Rust {toolchain()}, holds it: "
            "`rustup toolchain install` at the repository's root installs it"
        )
    held = path.read_bytes()
    if hashlib.sha256(held).hexdigest() != record["sha256"]:
        refuse(
            f"`{path}` is not the file that `{LINKED.relative_to(ROOT)}` records "
            f"for Rust {record['rust']}. It is the Rust project's own account, and is carried "
            "whole and unchanged; read it again, with its sum, when the compiler moves"
        )
    return held


def tree(target: str) -> list[str]:
    """The command by which cargo lists the crates that the program of
    `target` is built from, with the features that its build resolves, and
    with nothing fetched."""
    line = ["cargo", "tree", "--frozen", "--manifest-path", str(PROGRAM_CRATE / "Cargo.toml")]
    return [*line, "--target", target, "--edges", "normal", "--prefix", "none", "--format", "{p}"]


def packing_notices(folder: Path, release: Release, target: str, run: Run = at_root) -> Notices:
    """The notices of `folder` (`read_notices`), to pack the wheel of
    `target` with. Refused where cargo lists other crates for that target's
    program now than it listed when they were written: a manifest can change
    what is linked and leave the lock, whose sum the folder holds, as it was.
    `run` runs cargo: `at_root`, but in the producer's own cases."""
    notices = read_notices(folder, release)
    now, then = listed(printed(run, tree(target))), notices.linked[target]
    if now != then:
        one = min(now ^ then)
        refuse(
            f"the notices of `{folder}` were written when cargo listed other "
            f"crates for the program of `{target}` than it lists now: {len(then)} then, and "
            f"{len(now)} now, and `{one}` is in one list alone. "
            f"`package.py notices --out {folder}` writes them again"
        )
    return notices


def made_notices(
    release: Release, about: Path, kept: dict[str, bytes], run: Run = at_root
) -> Notices:
    """The notices, written by the cargo-about at `about` with each file of
    `kept` in its place (`placed`), and for each platform the crates that
    cargo lists for its program. cargo fetches the lock's crates first, and no
    command after that may reach the network: a licence's text is the one that
    the crate's own package holds. The notices are refused unless they name
    exactly the crates that cargo lists (`unfit`). `run` runs each command:
    `at_root`, but in the producer's own cases, which hand it a stand-in."""
    manifest = str(PROGRAM_CRATE / "Cargo.toml")
    printed(run, ["cargo", "fetch", "--locked"])
    linked = {
        platform["target"]: listed(printed(run, tree(platform["target"])))
        for platform in release.platforms
    }
    with tempfile.TemporaryDirectory() as folder:
        written = Path(folder) / NOTICES
        line = [str(about), "generate", "--frozen", "--fail", "--config", str(ABOUT)]
        line += ["--manifest-path", manifest, "--output-file", str(written), str(TEMPLATE)]
        printed(run, line)
        text = placed(written.read_bytes(), kept)
    problems = unfit(text, linked)
    if problems:
        refuse("the notices are wrong: " + "; ".join(problems))
    return Notices(text, linked)


def write_notices(  # noqa: PLR0913 -- a keyword for each thing that a case stands in for
    release: Release,
    out: Path,
    *,
    tools: Path = INSTALLED,
    run: Run = at_root,
    pins: list[Row] | None = None,
    kept: Path = FOLDER,
    bundle: Path = BUNDLE,
) -> None:
    """Writes into `out` the notices, and for each platform the crates that
    its program links (`made_notices`), with the cargo-about that the door
    pins and installs in `tools`, and no other, and with the kept files as
    their records sum them and the notices of the app's pages (`page_notices`).
    `tools`, `run`, `pins`, `kept` and `bundle` are the door's folder,
    `at_root`, the rows of `tools/xtask/tools.toml`, the folder of the kept
    files and that of the built pages, but in the producer's own cases."""
    about = pinned_program(pinned_tools() if pins is None else pins, "cargo-about", tools)
    whole = kept_files(kept_records(), kept) | page_notices(bundle)
    notices = made_notices(release, about, whole, run)
    keep(notices, out)
    print(f"{out / NOTICES}: names the {len(named(notices.text))} crates that the programs link")


def policy(release: Release) -> tuple[dict[str, list[str]], list[str], list[str]]:
    """The licences and the targets of cargo-about's configuration, the
    licences that `deny.toml` allows, and the targets of `release.toml`, as the
    files here state them."""
    about = tomllib.loads(ABOUT.read_text(encoding="utf-8"))
    allowed = tomllib.loads(POLICY.read_text(encoding="utf-8"))["licenses"]["allow"]
    return (
        {name: [str(value) for value in about[name]] for name in ("accepted", "targets")},
        [str(licence) for licence in allowed],
        [platform["target"] for platform in release.platforms],
    )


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
