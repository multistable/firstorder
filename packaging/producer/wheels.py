# SPDX-License-Identifier: Apache-2.0
"""The wheel, held to the one list of what it may hold and to PyPI's tag rule.

hatchling builds it twice, and it is refused unless both builds agree.
"""

import base64
import hashlib
import re
import stat
import subprocess
import sys
import tempfile
import zipfile
from collections import Counter
from collections.abc import Callable
from email.message import Message
from email.parser import Parser
from email.policy import compat32
from pathlib import Path
from typing import NamedTuple

from producer.binaries import unmet
from producer.files import write_bytes
from producer.notices import LINKED, Notices
from producer.release import (
    EPOCH_SECONDS,
    LIBRARY,
    LICENCE_FILES,
    NOTICES,
    PROGRAM,
    RELEASE,
    ROOT,
    WHEEL_HOOK,
    WHEEL_README,
    Platform,
    Release,
    licence_files,
    refuse,
    wheel_project,
)
from producer.zips import read_zip

# What builds a platform's wheel from its program and the notices, into a
# folder, and returns its path.
Build = Callable[[Release, Platform, bytes, Notices, Path], Path]


class Places(NamedTuple):
    """Where a wheel holds the program, its `.dist-info`, and its licence files."""

    program: str
    info: str
    licences: str


def places(release: Release) -> Places:
    """Where the wheel of `release` holds the program, under `.data/scripts/`;
    its `.dist-info`; and the licence files, in `licenses/` of that, as
    hatchling lays a wheel out."""
    stem = f"{release.project.replace('-', '_')}-{release.python_version}"
    info = f"{stem}.dist-info"
    return Places(f"{stem}.data/scripts/{PROGRAM}", info, f"{info}/licenses")


def record_line(name: str, data: bytes) -> str:
    """The line of `RECORD` that gives an entry's hash and size."""
    digest = base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b"=").decode()
    return f"{name},sha256={digest},{len(data)}"


def hatchling_build(
    release: Release, platform: Platform, binary: bytes, notices: Notices, out: Path
) -> Path:
    """One build of the platform's wheel by hatchling, through the hook
    `wheel/hatch_build.py`, from a folder that holds the project, the hook,
    the readme, the licence files with the notices, and the program, and
    nothing else, with `SOURCE_DATE_EPOCH` fixed. hatchling is the one
    installed beside the interpreter that runs this, from `wheel/build.txt`;
    nothing is fetched."""
    with tempfile.TemporaryDirectory() as folder:
        project = Path(folder)
        write_bytes(project / "pyproject.toml", wheel_project(release, platform).encode())
        write_bytes(project / WHEEL_HOOK.name, WHEEL_HOOK.read_bytes())
        write_bytes(project / "README.md", release.readme.encode())
        for name, data in licence_files(notices.text, notices.library):
            write_bytes(project / name, data)
        write_bytes(project / PROGRAM, binary, 0o755)
        out.mkdir(parents=True, exist_ok=True)
        build = (
            "import sys\nfrom hatchling.build import build_wheel\nprint(build_wheel(sys.argv[1]))"
        )
        environment = {"PATH": "/usr/bin:/bin", "SOURCE_DATE_EPOCH": str(EPOCH_SECONDS)}
        done = subprocess.run(
            [sys.executable, "-I", "-c", build, str(out.resolve())],
            cwd=project,
            env=environment,
            check=False,
            capture_output=True,
            text=True,
        )
    if done.returncode != 0:
        refuse(f"hatchling did not write the wheel: {done.stderr.strip()}")
    return out / done.stdout.strip().splitlines()[-1]


def wheel(  # noqa: PLR0913 -- a wheel's four parts and its folder, and what the cases stand in for
    release: Release,
    platform: Platform,
    binary: bytes,
    notices: Notices,
    out: Path,
    *,
    build: Build = hatchling_build,
    library: Callable[[Notices], Notices] = lambda notices: notices,
) -> Path:
    """The platform's wheel, written by hatchling: the program, kept byte for
    byte, under `.data/scripts/`, and hatchling's `METADATA`, `WHEEL`, licence
    files with the notices, and `RECORD`. Refused before the build when a tag
    is one PyPI refuses, when the binary's own header does not say a program
    that its target and its tags promise (`unmet`), or when the notices do
    not name a crate that the target's program links; built twice, and
    refused unless both builds are the same bytes and the wheel holds the one
    list (`wheel_problems`) with this binary. `build` is hatchling's build,
    `hatchling_build`, but in the producer's own cases, which hand it a
    stand-in. `library` gives the notices the standard library's account
    once nothing else is refused: `with_library`, where `package.py` packs a
    wheel."""
    refused = [tag for tag in platform["wheel"] if not pypi_accepts(tag)]
    if refused:
        refuse(f"PyPI refuses the platform tag `{refused[0]}`, so no wheel is written")
    unfit = unmet(platform, binary)
    if unfit is not None:
        refuse(f"{unfit}, so no wheel is written")
    unnamed = notices.unnamed(platform["target"])
    if unnamed:
        refuse(
            f"the notices do not name `{unnamed[0]}`, which the program of "
            f"`{platform['target']}` links, so no wheel is written"
        )
    notices = library(notices)
    with tempfile.TemporaryDirectory() as folder:
        again = build(release, platform, binary, notices, Path(folder))
        path = build(release, platform, binary, notices, out)
        if again.read_bytes() != path.read_bytes():
            refuse(
                f"two builds of `{path.name}` differ, "
                "and a wheel is the same bytes from the same binary"
            )
    problems = wheel_problems(path, release, platform, notices, binary)
    if problems:
        refuse(f"the wheel `{path.name}` is wrong: " + "; ".join(problems))
    return path


# PyPI's rule for a wheel's platform tag, for the systems that `release.toml`
# builds for, as PyPI's own code holds it, so that a wheel carries from its
# first build the tags that a release's will: `is_valid_platform_tag` of
# `warehouse/utils/wheel.py` of PyPI's code, read at its commit 27a1542 on
# 2026-11-20. A tag of the static list; `macosx_10_<minor>_<arch>`,
# or `macosx_<major>_0_<arch>` for a major of `PYPI_MACOS_MAJORS`, each with an
# arch of `PYPI_MACOS_ARCHES`; `manylinux_<x>_<y>_<arch>` and
# `musllinux_<x>_<y>_<arch>` with an arch of `PYPI_LINUX_ARCHES`, and
# manylinux also `ppc64`. PyPI's other families (Windows, iOS, Android,
# Emscripten) are refused here: no platform of `release.toml` names one.
PYPI_STATIC = {
    "manylinux1_x86_64",
    "manylinux1_i686",
    "manylinux2010_x86_64",
    "manylinux2010_i686",
    "manylinux2014_x86_64",
    "manylinux2014_i686",
    "manylinux2014_aarch64",
    "manylinux2014_armv7l",
    "manylinux2014_ppc64",
    "manylinux2014_ppc64le",
    "manylinux2014_s390x",
    "linux_armv6l",
    "linux_armv7l",
}
PYPI_MACOS_ARCHES = {
    "ppc",
    "ppc64",
    "i386",
    "x86_64",
    "arm64",
    "intel",
    "fat",
    "fat3",
    "fat64",
    "universal",
    "universal2",
}
PYPI_MACOS_MAJORS = {"11", "12", "13", "14", "15", "26", "27"}
PYPI_LINUX_ARCHES = {"x86_64", "i686", "aarch64", "armv7l", "ppc64le", "s390x", "riscv64"}
PYPI_MACOS = re.compile(r"macosx_(?P<major>\d+)_(?P<minor>\d+)_(?P<arch>.*)")
PYPI_LINUX = re.compile(r"(?P<libc>many|musl)linux_\d+_\d+_(?P<arch>.*)")


def pypi_accepts(tag: str) -> bool:
    """Whether PyPI accepts `tag` as a wheel's platform tag (above)."""
    if tag in PYPI_STATIC:
        return True
    mac = PYPI_MACOS.fullmatch(tag)
    if mac and mac["arch"] in PYPI_MACOS_ARCHES:
        major, minor = str(mac["major"]), str(mac["minor"])
        return major == "10" or (major in PYPI_MACOS_MAJORS and minor == "0")
    linux = PYPI_LINUX.fullmatch(tag)
    if linux:
        libc, arch = str(linux["libc"]), str(linux["arch"])
        return arch in PYPI_LINUX_ARCHES or (libc == "many" and arch == "ppc64")
    return False


def fields(data: bytes) -> Message:
    """The fields of a wheel's `METADATA` or `WHEEL` as an installer reads
    them, by the standard library's parser of a message's head: a field's
    name in any case, each value it is given, and below the first empty line
    the rest, as one text."""
    return Parser(policy=compat32).parsestr(data.decode("utf-8", "replace"), headersonly=True)


def mode_problems(entries: list[zipfile.ZipInfo], allowed: dict[str, int]) -> list[str]:
    """What is wrong with the kind or the mode of an entry that the list
    allows: each is of the list's kind and mode, with no other bit. A zip made
    on Unix keeps both in the upper half of an entry's attributes. hatchling
    states the kind of the program alone, a regular file's, and one installer
    makes the program executable only where it is stated."""
    return [
        f"`{entry.filename}` is of the kind and mode {oct(entry.external_attr >> 16)}, "
        f"and the list gives it {oct(allowed[entry.filename])}"
        for entry in entries
        if entry.filename in allowed and entry.external_attr >> 16 != allowed[entry.filename]
    ]


def metadata_problems(release: Release, metadata_file: bytes) -> list[str]:
    """What is wrong with a wheel's `METADATA`, given its bytes: it says each
    field of the project (`Release.fields`) once, and no other, so that it
    names no dependency and asks for no Python that the project does not; and
    its description is the page of the wheel. A field's name is read in any
    case, as an installer reads it."""
    said = fields(metadata_file)
    left = Counter((name.lower(), value) for name, value in release.fields())
    more = []
    for name, value in said.items():
        if left[(name.lower(), value)] > 0:
            left[(name.lower(), value)] -= 1
        else:
            more.append(f"`{name}: {value}`")
    less = [
        f"`{name}: {value}`" for name, value in release.fields() if left[(name.lower(), value)] > 0
    ]
    wrong = []
    if more:
        wrong.append(f"it says {', '.join(more)}, which the project does not")
    if less:
        wrong.append(f"it does not say {', '.join(less)}")
    if said.get_payload() != release.readme:
        wrong.append(
            f"its description is not `{WHEEL_README.name}` of `{WHEEL_README.parent.name}/`"
        )
    return [f"its `METADATA` is not the project's: {', and '.join(wrong)}"] if wrong else []


def field_problems(
    release: Release, platform: Platform, wheel_file: bytes, metadata_file: bytes
) -> list[str]:
    """What is wrong with the fields of a wheel's `WHEEL` and `METADATA`,
    given each file's bytes: `WHEEL` says version 1.0, that the wheel is not
    pure Python, and the platform's tags; `METADATA` is the project's
    (`metadata_problems`). A field that is to be said once is refused when it
    is said twice, since an installer may read either."""
    problems = []
    said = fields(wheel_file)
    tags = sorted(said.get_all("Tag", []))
    if said.get_all("Wheel-Version") != ["1.0"] or said.get_all("Root-Is-Purelib") != ["false"]:
        problems.append(
            "its `WHEEL` is not version 1.0 with `Root-Is-Purelib: false`, each said once"
        )
    if tags != sorted(f"py3-none-{tag}" for tag in platform["wheel"]):
        problems.append(f"its `WHEEL` gives the tags {tags}, and its name the platform's")
    return problems + metadata_problems(release, metadata_file)


def licence_problems(
    licences: str, data: dict[str, bytes], platform: Platform, notices: Notices
) -> list[str]:
    """What is wrong with the licence files that a wheel holds in the folder
    `licences`, given its entries' bytes: each is, byte for byte, the
    repository's own, and the notices those that the wheel is checked
    against, which name every crate that the platform's program links; and
    the standard library's account is the bytes that its record sums, which
    are read from no toolchain here."""
    problems = []
    for name, wanted in licence_files(notices.text, notices.library)[:3]:
        held = data.get(f"{licences}/{name}")
        if held is not None and held != wanted:
            whose = (
                "the notices that it is checked against" if name == NOTICES else "the repository's"
            )
            problems.append(f"its `{name}` is not {whose}, byte for byte")
    library = data.get(f"{licences}/{LIBRARY}")
    if library is not None and hashlib.sha256(library).hexdigest() != notices.library_sha256:
        problems.append(
            f"its `{LIBRARY}` is not the standard library's account that "
            f"`{LINKED.relative_to(ROOT)}` records, byte for byte"
        )
    held = data.get(f"{licences}/{NOTICES}")
    if held is not None:
        problems += [
            f"its notices do not name `{crate}`, which the program of `{platform['target']}` links"
            for crate in notices.unnamed(platform["target"], held)
        ]
    return problems


def wheel_problems(
    path: Path,
    release: Release,
    platform: Platform,
    notices: Notices,
    binary: bytes | None = None,
) -> list[str]:
    """What is wrong with the wheel at `path` for `platform`, against the one
    list of what a wheel may hold: the program, executable, under
    `.data/scripts/`, and in `.dist-info/` the licence files, the notices,
    the standard library's account, `METADATA`, `WHEEL` and `RECORD`;
    nothing else, each once, each of the list's kind and mode with no other
    bit, in a zip of the one layout
    (`read_zip`), past which nothing is read. `RECORD` names each entry with
    its hash and size, `WHEEL` the platform's tags, which PyPI accepts, and
    `METADATA` the project's fields and no other. The licence files are the
    repository's and the notices are `notices`, byte for byte, and name every
    crate that the platform's program links. The program's own header says a
    program that the platform's target and tags promise (`unmet`). With
    `binary`, the program is those bytes."""
    script, info, licences = places(release)
    allowed = {
        script: stat.S_IFREG | 0o755,
        f"{info}/METADATA": 0o644,
        f"{info}/WHEEL": 0o644,
        f"{info}/RECORD": 0o644,
    }
    allowed |= {f"{licences}/{name}": 0o644 for name in LICENCE_FILES}
    problems = [
        f"PyPI refuses the platform tag `{tag}`"
        for tag in platform["wheel"]
        if not pypi_accepts(tag)
    ]
    if path.name != release.wheel_name(platform):
        problems.append(
            f"it is named `{path.name}`, "
            f"and `{RELEASE.name}` names it `{release.wheel_name(platform)}`"
        )
    entries, data, unread = read_zip(path.read_bytes())
    if unread:
        return problems + unread
    names = [entry.filename for entry in entries]
    problems += [
        f"it holds `{name}` twice" for name in sorted({n for n in names if names.count(n) > 1})
    ]
    problems += [
        f"it holds `{name}`, which no wheel may hold" for name in sorted(set(names) - set(allowed))
    ]
    problems += [f"it lacks `{name}`" for name in sorted(set(allowed) - set(names))]
    problems += mode_problems(entries, allowed)
    record = data.get(f"{info}/RECORD", b"").decode("utf-8", "replace").splitlines()
    wanted = sorted(
        [record_line(name, data[name]) for name in data if name != f"{info}/RECORD"]
        + [f"{info}/RECORD,,"]
    )
    if sorted(line for line in record if line) != wanted:
        problems.append("its `RECORD` does not give every entry, once, with its hash and size")
    problems += field_problems(
        release, platform, data.get(f"{info}/WHEEL", b""), data.get(f"{info}/METADATA", b"")
    )
    problems += licence_problems(licences, data, platform, notices)
    if script in data:
        unfit = unmet(platform, data[script])
        if unfit is not None:
            problems.append(unfit)
        if binary is not None and data[script] != binary:
            problems.append("its program is not the binary it was made from, byte for byte")
    return problems


def check_wheels(release: Release, notices: Notices, files: list[Path]) -> None:
    """Checks each wheel against its one list, by its name: a platform's
    wheel against `wheel_problems`, for the platform its name gives and with
    the notices `notices`; exits non-zero on any problem."""
    by_name = {release.wheel_name(platform): platform for platform in release.platforms}
    failed = False
    for file in files:
        platform = by_name.get(file.name)
        if platform:
            problems, held = (
                wheel_problems(file, release, platform, notices),
                (
                    "holds a program of its platform, its metadata, its licence files and the "
                    "notices of what the program links, the standard library's account, and no "
                    "other file, at tags PyPI accepts"
                ),
            )
        else:
            problems, held = [f"no platform of `{RELEASE.name}` names it"], ""
        failed = failed or bool(problems)
        print(f"{file}: " + ("; ".join(problems) if problems else held))
    if failed:
        sys.exit(1)
