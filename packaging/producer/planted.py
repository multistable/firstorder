# SPDX-License-Identifier: Apache-2.0
"""What the producer's cases plant: a wheel laid out by hand, and each fault in it."""

from collections.abc import Callable

from producer.binaries import stand_in_binary
from producer.files import Entry
from producer.release import PROGRAM, Platform, Release, licence_files
from producer.wheels import record_line

Change = Callable[[list[Entry]], list[Entry]]
"""A fault, planted in a wheel's entries."""


def places(release: Release) -> tuple[str, str]:
    """Where a wheel holds the program, and its `.dist-info/`."""
    stem = f"{release.project.replace('-', '_')}-{release.python_version}"
    return f"{stem}.data/scripts/{PROGRAM}", f"{stem}.dist-info"


def laid_out(release: Release, platform: Platform, program: bytes) -> list[Entry]:
    """A wheel's entries as hatchling lays them out, for the cases, which run
    with no hatchling installed: the program as a regular file, and each file
    of `.dist-info/` with its mode and no kind. `recorded` adds `RECORD`."""
    script, info = places(release)
    tags = "".join(f"Tag: py3-none-{tag}\n" for tag in platform["wheel"])
    return [
        (script, program, 0o100755),
        (f"{info}/METADATA", f"Metadata-Version: 2.4\n{release.metadata()}".encode(), 0o644),
        (f"{info}/WHEEL", f"Wheel-Version: 1.0\nRoot-Is-Purelib: false\n{tags}".encode(), 0o644),
        *((f"{info}/licenses/{name}", data, 0o644) for name, data in licence_files()),
    ]


def recorded(release: Release, files: list[Entry]) -> list[Entry]:
    """`files`, and the `RECORD` that gives each of them."""
    record = f"{places(release)[1]}/RECORD"
    lines = [record_line(name, data) for name, data, _ in files] + [f"{record},,"]
    return [*files, (record, "".join(f"{line}\n" for line in lines).encode(), 0o644)]


def one_more(name: str) -> Change:
    """The fault of an empty file under `name`."""
    return lambda files: [*files, (name, b"", 0o644)]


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


def of_system(release: Release, system: str) -> Platform:
    """The first platform of `release.toml` whose target is of `system`."""
    return next(p for p in release.platforms if system in p["target"])


def other_processor(target: str) -> str:
    """The target of the same system for the other processor."""
    cpu, rest = target.split("-", maxsplit=1)
    return f"{'x86_64' if cpu == 'aarch64' else 'aarch64'}-{rest}"


def early_faults(release: Release) -> list[tuple[str, Change, str]]:
    """Each fault that is planted before `RECORD` is written, so that `RECORD`
    gives the wheel as it is: what the wheel then does, the fault, and what
    the wheel is refused for."""
    script, _ = places(release)
    name, version = (f"{line}\n" for line in release.metadata().splitlines())
    pure = "Root-Is-Purelib: false\n"
    return [
        ("holds one more file", one_more(f"{PROGRAM}/__init__.py"), "which no wheel may hold"),
        ("holds a file of pathspec", one_more("pathspec/__init__.py"), "`pathspec/__init__.py`,"),
        ("holds a file of hatchling", one_more("hatchling/build.py"), "`hatchling/build.py`,"),
        ("lacks the program", lambda entries: entries[1:], f"it lacks `{script}`"),
        ("holds the program unexecutable", other(script, mode=0o100644), "has mode 0o644"),
        ("holds the program with the setuid bit", other(script, mode=0o104755), "has mode 0o4755"),
        ("holds the program as a link", other(script, mode=0o120755), "is not a regular file"),
        ("holds its metadata as a link", other("/METADATA", mode=0o120644), "not a regular file"),
        (
            "names a dependency",
            other("/METADATA", lambda held: held + b"Requires-Dist: pathspec\n"),
            "names a dependency",
        ),
        (
            "names a dependency in lower case",
            other("/METADATA", lambda held: held + b"requires-dist: pathspec\n"),
            "names a dependency",
        ),
        ("names another project", other("/METADATA", swap(name, "Name: another\n")), "not name"),
        ("is of another version", other("/METADATA", swap(version, "Version: 9\n")), "not name"),
        (
            "names its project below its fields, where no installer reads it",
            other("/METADATA", lambda held: swap(name, "")(held) + f"\n{name}".encode()),
            "does not name",
        ),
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
    ]


def faulty_programs(target: str) -> list[tuple[str, bytes, str]]:
    """Each program that a Linux wheel of `target` may not hold, by what it is,
    and what the wheel is refused for."""
    return [
        (
            "a Mach-O program",
            stand_in_binary("aarch64-apple-darwin"),
            "is not a 64-bit little-endian ELF file",
        ),
        (
            "a program that loads a C library",
            stand_in_binary(target, interpreter=True),
            "loads a C library",
        ),
        (
            "a program for the other processor",
            stand_in_binary(other_processor(target)),
            f"`{target}` is for `{target.split('-', maxsplit=1)[0]}`",
        ),
        ("an empty file as its program", b"", "is not a 64-bit little-endian ELF file"),
    ]
