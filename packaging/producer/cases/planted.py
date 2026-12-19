# SPDX-License-Identifier: Apache-2.0
"""What the producer's cases plant: a wheel laid out by hand, and each fault in it."""

import hashlib
from collections.abc import Callable

from producer.files import Entry
from producer.notices import Notices
from producer.release import LIBRARY, NOTICES, PROGRAM, Platform, Release, licence_files
from producer.wheels import record_line

Change = Callable[[list[Entry]], list[Entry]]
"""A fault, planted in a wheel's entries."""


def places(release: Release) -> tuple[str, str]:
    """Where a wheel holds the program, and its `.dist-info`."""
    stem = f"{release.project.replace('-', '_')}-{release.python_version}"
    return f"{stem}.data/scripts/{PROGRAM}", f"{stem}.dist-info"


def stand_in_notices(release: Release, *more: str) -> Notices:
    """Notices as the template writes them, of a program that links itself and
    one crate, on every platform; and, with `more`, crates that each program
    links and the notices do not name."""
    crates = [f"{PROGRAM} {release.version}", "serde 1.0.0"]
    listing = "".join(f"- {crate}\n" for crate in crates)
    text = f"THIRD-PARTY NOTICES\n\nA licence (MIT)\n\nUsed by:\n{listing}\nIts text.\n"
    linked = {platform["target"]: frozenset([*crates, *more]) for platform in release.platforms}
    library = b"<p>The standard library's own account.</p>\n"
    return Notices(text.encode(), linked, hashlib.sha256(library).hexdigest(), library)


def laid_out(release: Release, platform: Platform, program: bytes, notices: Notices) -> list[Entry]:
    """A wheel's entries as hatchling lays them out, for the cases, which run
    with no hatchling installed: the program as a regular file, and each file
    of `.dist-info/` with its mode and no kind. `recorded` adds `RECORD`."""
    script, info = places(release)
    said = "".join(f"{name}: {value}\n" for name, value in release.fields())
    tags = "".join(f"Tag: py3-none-{tag}\n" for tag in platform["wheel"])
    return [
        (script, program, 0o100755),
        (f"{info}/METADATA", f"{said}\n{release.readme}".encode(), 0o644),
        (f"{info}/WHEEL", f"Wheel-Version: 1.0\nRoot-Is-Purelib: false\n{tags}".encode(), 0o644),
        *(
            (f"{info}/licenses/{name}", data, 0o644)
            for name, data in licence_files(notices.text, notices.library)
        ),
    ]


def recorded(release: Release, files: list[Entry]) -> list[Entry]:
    """`files`, and the `RECORD` that gives each of them."""
    record = f"{places(release)[1]}/RECORD"
    lines = [record_line(name, data) for name, data, _ in files] + [f"{record},,"]
    return [*files, (record, "".join(f"{line}\n" for line in lines).encode(), 0o644)]


def one_more(name: str) -> Change:
    """The fault of an empty file under `name`."""
    return lambda files: [*files, (name, b"", 0o644)]


def without(suffix: str) -> Change:
    """The fault of a wheel that lacks the entry whose name ends in `suffix`."""
    return lambda files: [entry for entry in files if not entry[0].endswith(suffix)]


def other(
    suffix: str, data: Callable[[bytes], bytes] = lambda held: held, mode: int | None = None
) -> Change:
    """The fault of other bytes, or of another mode, in the entry whose name
    ends in `suffix`."""

    def change(files: list[Entry]) -> list[Entry]:
        return [
            (n, data(d), m if mode is None else mode) if n.endswith(suffix) else (n, d, m)
            for n, d, m in files
        ]

    return change


def swap(old: str, new: str) -> Callable[[bytes], bytes]:
    """`new` in the place of `old`, in an entry's bytes."""
    return lambda held: held.replace(old.encode(), new.encode())


def more(text: str) -> Callable[[bytes], bytes]:
    """`text` after an entry's bytes."""
    return lambda held: held + text.encode()


def of_system(release: Release, system: str) -> Platform:
    """The first platform of `release.toml` whose target is of `system`."""
    return next(p for p in release.platforms if system in p["target"])


def other_processor(target: str) -> str:
    """The target of the same system for the other processor."""
    cpu, rest = target.split("-", maxsplit=1)
    return f"{'x86_64' if cpu == 'aarch64' else 'aarch64'}-{rest}"


def metadata_faults(release: Release) -> list[tuple[str, Change, str]]:
    """Each fault of a wheel's `METADATA`: what the wheel then does, the
    fault, and what the wheel is refused for."""
    name, version = (f"{field}: {value}\n" for field, value in release.fields()[1:3])
    declared = f"License-File: {NOTICES}\n"
    fields = "/METADATA"
    return [
        (
            "names a dependency",
            other(fields, swap(name, f"{name}Requires-Dist: pathspec\n")),
            "it says `Requires-Dist: pathspec`, which the project does not",
        ),
        (
            "names a dependency in lower case",
            other(fields, swap(name, f"{name}requires-dist: pathspec\n")),
            "it says `requires-dist: pathspec`, which the project does not",
        ),
        (
            "asks for a Python that none is",
            other(fields, swap(name, f"{name}Requires-Python: >=99\n")),
            "it says `Requires-Python: >=99`, which the project does not",
        ),
        (
            "names another project",
            other(fields, swap(name, "Name: another\n")),
            "it says `Name: another`, which the project does not, "
            f"and it does not say `{name[:-1]}`",
        ),
        (
            "is of another version",
            other(fields, swap(version, "Version: 9\n")),
            f"it does not say `{version[:-1]}`",
        ),
        (
            "names its project twice",
            other(fields, swap(name, name + name)),
            f"it says `{name[:-1]}`, which the project does not",
        ),
        (
            "names its project below its fields, where no installer reads it",
            other(fields, lambda held: swap(name, "")(held) + f"\n{name}".encode()),
            f"it does not say `{name[:-1]}`, and its description is not",
        ),
        (
            "does not say that the notices are a licence file of it",
            other(fields, swap(declared, "")),
            f"it does not say `{declared[:-1]}`",
        ),
        (
            "carries another description than the page of the wheel",
            other(fields, more("More.\n")),
            "its `METADATA` is not the project's: its description is not `README.md` of `wheel/`",
        ),
    ]


def early_faults(release: Release) -> list[tuple[str, Change, str]]:
    """Each fault that is planted before `RECORD` is written, so that `RECORD`
    gives the wheel as it is: what the wheel then does, the fault, and what
    the wheel is refused for."""
    script, info = places(release)
    pure = "Root-Is-Purelib: false\n"
    return [
        ("holds one more file", one_more(f"{PROGRAM}/__init__.py"), "which no wheel may hold"),
        ("holds a file of pathspec", one_more("pathspec/__init__.py"), "`pathspec/__init__.py`,"),
        ("holds a file of hatchling", one_more("hatchling/build.py"), "`hatchling/build.py`,"),
        ("lacks the program", without(script), f"it lacks `{script}`"),
        ("lacks the notices", without(NOTICES), f"it lacks `{info}/licenses/{NOTICES}`"),
        (
            "lacks the standard library's account",
            without(LIBRARY),
            f"it lacks `{info}/licenses/{LIBRARY}`",
        ),
        ("holds the program unexecutable", other(script, mode=0o100644), "mode 0o100644, and"),
        ("holds the program with the setuid bit", other(script, mode=0o104755), "mode 0o104755,"),
        ("holds the program as a link", other(script, mode=0o120755), "mode 0o120755, and"),
        ("holds the program as a file of no kind", other(script, mode=0o755), "mode 0o755, and"),
        ("holds its metadata as a link", other("/METADATA", mode=0o120644), "mode 0o120644, and"),
        (
            "holds its metadata as a file whose kind is stated",
            other("/METADATA", mode=0o100644),
            "is of the kind and mode 0o100644, and the list gives it 0o644",
        ),
        *metadata_faults(release),
        (
            "gives other tags in `WHEEL`",
            other("/WHEEL", swap("Tag: py3-none-", "Tag: py3-none-x")),
            "its `WHEEL` gives the tags",
        ),
        (
            "says that it is pure Python",
            other("/WHEEL", swap(pure, "Root-Is-Purelib: true\n")),
            "its `WHEEL` is not version 1.0",
        ),
        (
            "says that it is pure Python ahead of saying that it is not",
            other("/WHEEL", swap(pure, f"Root-Is-Purelib: true\n{pure}")),
            "its `WHEEL` is not version 1.0",
        ),
        (
            "is of another version of the wheel's form",
            other("/WHEEL", swap("Wheel-Version: 1.0", "Wheel-Version: 2.0")),
            "its `WHEEL` is not version 1.0",
        ),
        (
            "holds a `LICENSE` of other words",
            other("/licenses/LICENSE", more("More.\n")),
            "its `LICENSE` is not the repository's, byte for byte",
        ),
        (
            "holds a `NOTICE` of other words",
            other("/licenses/NOTICE", more("More.\n")),
            "its `NOTICE` is not the repository's, byte for byte",
        ),
        (
            "holds other notices than those it is checked against",
            other(f"/licenses/{NOTICES}", more("More.\n")),
            f"its `{NOTICES}` is not the notices that it is checked against, byte for byte",
        ),
        (
            "holds a standard library's account with one byte changed",
            other(f"/licenses/{LIBRARY}", swap("own", "owN")),
            f"its `{LIBRARY}` is not the standard library's account that "
            "`packaging/notices/linked.toml` records, byte for byte",
        ),
    ]


def late_faults(release: Release) -> list[tuple[str, Change, str]]:
    """Each fault that is planted after `RECORD` is written, so that `RECORD`
    gives the wheel as it was."""
    script, _ = places(release)
    return [
        ("holds the program twice", lambda entries: [entries[0], *entries], "twice"),
        (
            "holds another program than `RECORD` gives",
            other(script, lambda held: held + b"\0"),
            "`RECORD`",
        ),
        (
            "holds a `RECORD` that is not UTF-8",
            other("/RECORD", lambda held: held + b"\xff\n"),
            "its `RECORD` does not give every entry",
        ),
    ]
