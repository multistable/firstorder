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
from collections.abc import Callable
from email.message import Message
from email.parser import BytesParser
from email.policy import compat32
from pathlib import Path

from producer.binaries import unmet
from producer.files import write_bytes
from producer.release import (
    EPOCH_SECONDS,
    LICENCE_FILES,
    PROGRAM,
    RELEASE,
    WHEEL_HOOK,
    Platform,
    Release,
    licence_files,
    wheel_project,
)

# What builds a platform's wheel from its program, into a folder, and returns its path.
Build = Callable[[Release, Platform, bytes, Path], Path]


def record_line(name: str, data: bytes) -> str:
    """The line of `RECORD` that gives an entry's hash and size."""
    digest = base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b"=").decode()
    return f"{name},sha256={digest},{len(data)}"


def hatchling_build(release: Release, platform: Platform, binary: bytes, out: Path) -> Path:
    """One build of the platform's wheel by hatchling, through the hook
    `wheel/hatch_build.py`, from a folder that holds the project, the hook,
    the readme, the licence files and the program, and nothing else, with
    `SOURCE_DATE_EPOCH` fixed. hatchling is the one installed beside the
    interpreter that runs this, from `wheel/build.txt`; nothing is fetched."""
    with tempfile.TemporaryDirectory() as folder:
        project = Path(folder)
        write_bytes(project / "pyproject.toml", wheel_project(release, platform).encode())
        write_bytes(project / WHEEL_HOOK.name, WHEEL_HOOK.read_bytes())
        write_bytes(project / "README.md", release.readme.encode())
        for name, data in licence_files():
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
        sys.exit(f"package.py: hatchling did not write the wheel: {done.stderr.strip()}")
    return out / done.stdout.strip().splitlines()[-1]


def wheel(
    release: Release, platform: Platform, binary: bytes, out: Path, build: Build = hatchling_build
) -> Path:
    """The platform's wheel, written by hatchling: the program, kept byte for
    byte, under `.data/scripts/`, and hatchling's `METADATA`, `WHEEL`, licence
    files and `RECORD`. Refused before the build when a tag is one PyPI
    refuses, or when the binary is one that its target and its tags would
    promise to a machine it does not run on (`unmet`); built twice, and
    refused unless both builds are the same bytes and the wheel holds the one
    list (`wheel_problems`) with this binary. `build` is hatchling's build,
    `hatchling_build`, but in the producer's own cases, which hand it a
    stand-in."""
    refused = [tag for tag in platform["wheel"] if not pypi_accepts(tag)]
    if refused:
        sys.exit(
            f"package.py: PyPI refuses the platform tag `{refused[0]}`, so no wheel is written."
        )
    unfit = unmet(platform, binary)
    if unfit:
        sys.exit(f"package.py: {unfit}, so no wheel is written.")
    with tempfile.TemporaryDirectory() as folder:
        again = build(release, platform, binary, Path(folder))
        path = build(release, platform, binary, out)
        if again.read_bytes() != path.read_bytes():
            sys.exit(
                f"package.py: two builds of `{path.name}` differ, "
                "and a wheel is the same bytes from the same binary."
            )
    problems = wheel_problems(path, release, platform, binary)
    if problems:
        sys.exit(f"package.py: the wheel `{path.name}` is wrong: " + "; ".join(problems) + ".")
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
        return mac["major"] == "10" or (mac["major"] in PYPI_MACOS_MAJORS and mac["minor"] == "0")
    linux = PYPI_LINUX.fullmatch(tag)
    if linux:
        return linux["arch"] in PYPI_LINUX_ARCHES or (
            linux["libc"] == "many" and linux["arch"] == "ppc64"
        )
    return False


def fields(data: bytes) -> Message:
    """The fields of a wheel's `METADATA` or `WHEEL` as an installer reads
    them, by the standard library's parser of a message's head: a field's
    name in any case, each value it is given, and nothing below the first
    empty line."""
    return BytesParser(policy=compat32).parsebytes(data, headersonly=True)


def mode_problems(entries: list[zipfile.ZipInfo], allowed: dict[str, int]) -> list[str]:
    """What is wrong with the kind or the mode of an entry that the list
    allows: each is a regular file, with the list's mode and no other bit. A
    zip made on Unix keeps both in the upper half of an entry's attributes;
    hatchling states the kind of the program alone, and a file whose kind is
    not stated is unpacked as a regular one."""
    problems = []
    for entry in entries:
        if entry.filename not in allowed:
            continue
        unix = entry.external_attr >> 16
        if stat.S_IFMT(unix) not in (0, stat.S_IFREG):
            problems.append(
                f"`{entry.filename}` is not a regular file: its kind and mode are {oct(unix)}"
            )
        elif stat.S_IMODE(unix) != allowed[entry.filename]:
            problems.append(
                f"`{entry.filename}` has mode {oct(stat.S_IMODE(unix))}, "
                f"and the list gives it {oct(allowed[entry.filename])}"
            )
    return problems


def field_problems(
    release: Release, platform: Platform, wheel_file: bytes, metadata_file: bytes
) -> list[str]:
    """What is wrong with the fields of a wheel's `WHEEL` and `METADATA`,
    given each file's bytes: `WHEEL` says version 1.0, that the wheel is not
    pure Python, and the platform's tags; `METADATA` names the project at its
    version, and no dependency. A field that is to be said once is refused
    when it is said twice, since an installer may read either."""
    problems = []
    said = fields(wheel_file)
    tags = sorted(said.get_all("Tag", []))
    if said.get_all("Wheel-Version") != ["1.0"] or said.get_all("Root-Is-Purelib") != ["false"]:
        problems.append(
            "its `WHEEL` is not version 1.0 with `Root-Is-Purelib: false`, each said once"
        )
    if tags != sorted(f"py3-none-{tag}" for tag in platform["wheel"]):
        problems.append(f"its `WHEEL` gives the tags {tags}, and its name the platform's")
    named = fields(metadata_file)
    if named.get_all("Requires-Dist"):
        problems.append(
            "its `METADATA` names a dependency, which an installer would fetch beside the program"
        )
    project, version = named.get_all("Name"), named.get_all("Version")
    if project != [release.project] or version != [release.python_version]:
        problems.append(
            f"its `METADATA` does not name `{release.project}` at `{release.python_version}`, "
            "each once"
        )
    return problems


def wheel_problems(
    path: Path, release: Release, platform: Platform, binary: bytes | None = None
) -> list[str]:
    """What is wrong with the wheel at `path` for `platform`, against the one
    list of what a wheel may hold: the program, executable,
    under `.data/scripts/`, and in `.dist-info/` the two licence files,
    `METADATA`, `WHEEL` and `RECORD`; nothing else, each once, each a regular
    file with the list's mode and no other bit. `RECORD` names each entry
    with its hash and size, `WHEEL` the platform's tags, which PyPI accepts,
    and `METADATA` the project at its version and no dependency. The program
    is one that the platform's target and tags promise to no machine it does
    not run on (`unmet`). With `binary`, the program is those bytes."""
    stem = f"{release.project.replace('-', '_')}-{release.python_version}"
    info = f"{stem}.dist-info"
    script = f"{stem}.data/scripts/{PROGRAM}"
    allowed = {
        script: 0o755,
        f"{info}/METADATA": 0o644,
        f"{info}/WHEEL": 0o644,
        f"{info}/RECORD": 0o644,
    }
    allowed |= {f"{info}/licenses/{name}": 0o644 for name in LICENCE_FILES}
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
    with zipfile.ZipFile(path) as zip_file:
        entries = zip_file.infolist()
        names = [entry.filename for entry in entries]
        data = {name: zip_file.read(name) for name in set(names)}
    problems += [
        f"it holds `{name}` twice" for name in sorted({n for n in names if names.count(n) > 1})
    ]
    problems += [
        f"it holds `{name}`, which no wheel may hold" for name in sorted(set(names) - set(allowed))
    ]
    problems += [f"it lacks `{name}`" for name in sorted(set(allowed) - set(names))]
    problems += mode_problems(entries, allowed)
    record = data.get(f"{info}/RECORD", b"").decode().splitlines()
    wanted = sorted(
        [record_line(name, data[name]) for name in data if name != f"{info}/RECORD"]
        + [f"{info}/RECORD,,"]
    )
    if sorted(line for line in record if line) != wanted:
        problems.append("its `RECORD` does not give every entry, once, with its hash and size")
    problems += field_problems(
        release, platform, data.get(f"{info}/WHEEL", b""), data.get(f"{info}/METADATA", b"")
    )
    if script in data:
        unfit = unmet(platform, data[script])
        if unfit:
            problems.append(unfit)
        if binary is not None and data[script] != binary:
            problems.append("its program is not the binary it was made from, byte for byte")
    return problems


def check_wheels(release: Release, files: list[Path]) -> None:
    """Checks each wheel against its one list, by its name: a platform's
    wheel against `wheel_problems`, for the platform its name gives; exits
    non-zero on any problem."""
    by_name = {release.wheel_name(platform): platform for platform in release.platforms}
    failed = False
    for file in files:
        platform = by_name.get(file.name)
        if platform:
            problems, held = (
                wheel_problems(file, release, platform),
                "holds a program of its platform, its metadata and its licence files, "
                "and no other file, at tags PyPI accepts",
            )
        else:
            problems, held = [f"no platform of `{RELEASE.name}` names it"], ""
        failed = failed or bool(problems)
        print(f"{file}: " + ("; ".join(problems) if problems else held))
    if failed:
        sys.exit(1)
