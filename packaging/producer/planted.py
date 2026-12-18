# SPDX-License-Identifier: Apache-2.0
"""What the producer's cases plant: a wheel laid out by hand, and each fault in it."""

import zlib
from collections.abc import Callable

from producer.files import Entry
from producer.notices import Notices
from producer.release import NOTICES, PROGRAM, Platform, Release, licence_files
from producer.wheels import record_line
from producer.zips import END, LOCAL, LOCAL_OPENS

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
    return Notices(text.encode(), linked)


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
        *((f"{info}/licenses/{name}", data, 0o644) for name, data in licence_files(notices.text)),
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
        ("holds the program unexecutable", other(script, mode=0o100644), "has mode 0o644"),
        ("holds the program with the setuid bit", other(script, mode=0o104755), "has mode 0o4755"),
        ("holds the program as a link", other(script, mode=0o120755), "is not a regular file"),
        ("holds its metadata as a link", other("/METADATA", mode=0o120644), "not a regular file"),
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


def restated(raw: bytes, at: int, new: bytes) -> bytes:
    """The zip `raw` with `new` at the place `at` of the header before its
    first entry, and at the same field of the directory's first row, which
    holds two more bytes ahead of it."""
    directory = END.unpack(raw[-END.size :])[6] + at + 2
    said = raw[:at] + new + raw[at + len(new) :]
    return said[:directory] + new + said[directory + len(new) :]


def restated_end(raw: bytes, at: int, number: int) -> bytes:
    """The zip `raw` with `number` at the place `at` of its closing record,
    in a field of two bytes."""
    end = len(raw) - END.size + at
    return raw[:end] + number.to_bytes(2, "little") + raw[end + 2 :]


def hiding(raw: bytes, name: bytes, data: bytes) -> bytes:
    """The zip `raw` with one more entry ahead of its directory, stored, which
    its own header names and the directory does not."""
    opens, disk, first, here, count, size, start, comment = END.unpack(raw[-END.size :])
    header = LOCAL.pack(
        LOCAL_OPENS, 20, 0, 0, 0, 0x21, zlib.crc32(data), len(data), len(data), len(name), 0
    )
    hidden = header + name + data
    end = END.pack(opens, disk, first, here, count, size, start + len(hidden), comment)
    return raw[:start] + hidden + raw[start : -END.size] + end


def ill_laid(good: bytes) -> list[tuple[str, bytes, str]]:
    """Each zip made from the good wheel `good` that one reader takes for
    another wheel than the next reader does: what it is, its bytes, and what
    it is refused for."""
    name_size, extra_size = LOCAL.unpack_from(good)[-2:]
    packed = LOCAL.size + name_size + extra_size
    several = "the zip is one part of several"
    return [
        ("that bytes follow", good + b"\0", "bytes follow the record that closes its zip"),
        (
            "whose closing record says a comment that the zip does not hold",
            good[:-2] + b"\x05\x00",
            "or the zip carries a comment",
        ),
        ("whose closing record says that it is a later part", restated_end(good, 4, 1), several),
        (
            "whose closing record says that its directory is in a later part",
            restated_end(good, 6, 1),
            several,
        ),
        (
            "whose first entry does not unpack",
            good[:packed] + bytes(4) + good[packed + 4 :],
            "it is no zip that is read here: Error -3 while decompressing data",
        ),
        ("that bytes stand before", b"\0\0\0\0" + good, "bytes stand before it"),
        (
            "with an entry that its own header names and the directory does not",
            hiding(good, b"hidden", b"more"),
            "bytes stand before its directory that the directory does not name",
        ),
        (
            "whose first entry is stored by its own header, and deflated by the directory",
            good[:8] + b"\0\0" + good[10:],
            "is said one way by its own header and another by the directory",
        ),
        (
            "whose first entry is flagged as encrypted",
            restated(good, 6, b"\x01\x00"),
            "with the flags 0x1",
        ),
        (
            "whose first entry is of other bytes than its sum",
            restated(good, 14, b"\0\0\0\0"),
            "it is no zip that is read here",
        ),
        ("that is no zip", b"no zip", "it is no zip that is read here"),
    ]
