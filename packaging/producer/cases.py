# SPDX-License-Identifier: Apache-2.0
"""The producer's own cases, which `package.py check` runs."""

import json
import os
import subprocess
import sys
import tempfile
import tomllib
import warnings
from collections.abc import Callable
from pathlib import Path

from producer.binaries import stand_in_binary, unmet
from producer.files import write_zip
from producer.planted import (
    early_faults,
    faulty_programs,
    laid_out,
    late_faults,
    of_system,
    one_more,
    other,
    other_processor,
    recorded,
)
from producer.release import PROGRAM, ROOT, Platform, Release, licence_files, python_spelling
from producer.wheels import Build, hatchling_build, pypi_accepts, wheel, wheel_problems

Cases = list[tuple[str, bool]]
"""Each case by its name, and whether it passed."""

# Where a case that fails is said to be, and what to do about it, in the form of
# a finding of `cargo xtask verify`.
HOME = "packaging/producer/cases.py"
FIX = (
    "Change `packaging/producer/` so that the case holds. "
    "`uv run --no-project packaging/package.py check` runs them all."
)


def self_check(release: Release, *, findings: bool = False) -> None:
    """The producer's own cases: the list of what a wheel may hold refuses each
    fault planted in a good wheel, PyPI's tag rule passes and refuses its cases,
    and a binary is held to its wheel's tags. Prints one line a case, or with
    `findings` one finding, as JSON, for each case that fails and nothing for
    one that passes; exits non-zero when one fails."""
    results = build_cases(release)
    results += fault_cases(release)
    results += program_cases(release)
    results += command_cases(release)
    results += tag_cases(release)
    results += binary_cases(release)
    results += name_cases()
    results += door_case(release)
    results += loading()
    for what, passed in results:
        if not findings:
            print(("pass: " if passed else "FAIL: ") + what)
        elif not passed:
            message = f"This case of the producer does not hold: {what}."
            said = {"path": HOME, "line": 1, "rule": "test", "message": message, "fix": FIX}
            print(json.dumps(said))
    if not all(passed for _, passed in results):
        sys.exit(1)


def refusal(act: Callable[[], object]) -> str:
    """What `act` says as it refuses, and nothing where it does not."""
    try:
        act()
    except SystemExit as stop:
        return str(stop.code)
    return ""


def build_cases(release: Release) -> Cases:
    """The cases of `wheel`, for which a stand-in builds: what it writes, and
    each thing that it refuses, before the build or after it."""
    platform = release.platforms[0]
    program = stand_in_binary(platform["target"])
    files = recorded(release, laid_out(release, platform, program))
    built: list[Path] = []

    def stand_in(*, differ: bool = False, more: bool = False) -> Build:
        """A builder that writes the laid-out wheel: its second build one byte
        off the first when `differ`, each with a file too many when `more`."""
        first = len(built)

        def build(release: Release, platform: Platform, _: bytes, out: Path) -> Path:
            built.append(out)
            written = one_more("more")(files) if more else files
            if differ and len(built) > first + 1:
                written = other("/METADATA", lambda held: held + b"\n")(written)
            return write_zip(out / release.wheel_name(platform), written)

        return build

    results: Cases = []
    with tempfile.TemporaryDirectory() as folder:
        out = Path(folder)
        good = write_zip(out / "good" / release.wheel_name(platform), files)
        twice = wheel(release, platform, program, out / "twice", stand_in())
        results.append(
            (
                "a wheel whose two builds are the same bytes is written",
                twice.read_bytes() == good.read_bytes() and len(built) == 2,
            )
        )
        said = refusal(lambda: wheel(release, platform, program, out / "a", stand_in(differ=True)))
        results.append(
            ("a wheel whose second build differs by one byte is refused", "two builds of" in said)
        )
        said = refusal(lambda: wheel(release, platform, program, out / "b", stand_in(more=True)))
        results.append(
            (
                "a wheel that is built with a file too many is refused, and not handed on",
                "is wrong: it holds `more`, which no wheel may hold" in said,
            )
        )
        before = len(built)
        untagged: Platform = {**platform, "wheel": ["linux_x86_64"]}
        said = refusal(lambda: wheel(release, untagged, program, out / "c", stand_in()))
        results.append(
            (
                "a wheel at a tag that PyPI refuses is refused before it is built",
                "PyPI refuses the platform tag `linux_x86_64`" in said and len(built) == before,
            )
        )
        foreign = stand_in_binary(other_processor(platform["target"]))
        said = refusal(lambda: wheel(release, platform, foreign, out / "d", stand_in()))
        results.append(
            (
                "a binary for another processor than its target's is refused before it is built",
                f"and `{platform['target']}` is for" in said
                and "so no wheel is written" in said
                and len(built) == before,
            )
        )
        nameless = Release()
        nameless.project = "-"
        said = refusal(lambda: hatchling_build(nameless, platform, program, out / "e"))
        results.append(
            (
                "a build that hatchling does not finish is refused in its words",
                "hatchling did not write the wheel" in said,
            )
        )
    return results


def fault_cases(release: Release) -> Cases:
    """The cases of a good wheel, and of each fault planted in it: a wheel with
    one fault is refused for that fault, and for nothing else."""
    platform = release.platforms[0]
    program = stand_in_binary(platform["target"])
    files = laid_out(release, platform, program)
    whole = recorded(release, files)
    planted = [
        (what, recorded(release, fault(files)), words)
        for what, fault, words in early_faults(release)
    ]
    planted += [(what, fault(whole), words) for what, fault, words in late_faults(release)]
    results: Cases = []
    with tempfile.TemporaryDirectory() as folder:
        good = write_zip(Path(folder) / release.wheel_name(platform), whole)
        results.append(
            (
                "a wheel laid out as hatchling lays it out holds what the list gives",
                wheel_problems(good, release, platform, program) == [],
            )
        )
        for index, (what, entries, words) in enumerate(planted):
            with warnings.catch_warnings():
                # zipfile warns of the planted duplicate, which is the point.
                warnings.simplefilter("ignore", UserWarning)
                path = write_zip(Path(folder) / str(index) / good.name, entries)
            found = wheel_problems(path, release, platform)
            results.append((f"a wheel that {what} is refused", only(found, words)))
        found = wheel_problems(good, release, platform, program + b"\0")
        results.append(
            ("a wheel that is made from another binary is refused", only(found, "not the binary"))
        )
        named = Path(folder) / release.wheel_name(of_system(release, "-linux-"))
        named.write_bytes(good.read_bytes())
        found = wheel_problems(named, release, platform)
        results.append(
            ("a wheel that is named for another platform is refused", only(found, "names it"))
        )
        # PyPI takes a tag of macOS 11 or later at its minor 0 alone.
        mac = of_system(release, "-apple-")
        minor: Platform = {**mac, "wheel": [tag.replace("_0_", "_5_") for tag in mac["wheel"]]}
        entries = recorded(release, laid_out(release, minor, stand_in_binary(mac["target"])))
        path = write_zip(Path(folder) / release.wheel_name(minor), entries)
        found = wheel_problems(path, release, minor)
        results.append(
            (
                "a wheel at a tag that PyPI refuses is refused when it is checked",
                only(found, "PyPI refuses the platform tag"),
            )
        )
    return results


def only(found: list[str], words: str) -> bool:
    """Whether a wheel is refused for one thing, said in `words`."""
    return len(found) == 1 and words in found[0]


def program_cases(release: Release) -> Cases:
    """The cases of a wheel that is whole but for its program, which is not
    one of the platform that the wheel is named for."""
    linux = of_system(release, "-linux-")
    results: Cases = []
    with tempfile.TemporaryDirectory() as folder:
        for index, (what, program, words) in enumerate(faulty_programs(linux["target"])):
            entries = recorded(release, laid_out(release, linux, program))
            path = write_zip(Path(folder) / str(index) / release.wheel_name(linux), entries)
            found = wheel_problems(path, release, linux)
            results.append((f"a Linux wheel that holds {what} is refused", only(found, words)))
    return results


def command(*words: str) -> subprocess.CompletedProcess[str]:
    """A run of `package.py` with `words`, as a person or a workflow runs it."""
    script = ROOT / "packaging" / "package.py"
    line = [sys.executable, "-I", str(script), *words]
    return subprocess.run(line, check=False, capture_output=True, text=True)


def command_cases(release: Release) -> Cases:
    """The cases of the commands that a workflow's step stands on: what
    `check-wheel` and `platform` say, and how each exits."""
    mac, linux = of_system(release, "-apple-"), of_system(release, "-linux-")
    results: Cases = []
    with tempfile.TemporaryDirectory() as folder:
        entries = recorded(release, laid_out(release, mac, stand_in_binary(mac["target"])))
        good = write_zip(Path(folder) / release.wheel_name(mac), entries)
        # The good wheel's bytes under a Linux wheel's name, and under no platform's.
        wrong = Path(folder) / release.wheel_name(linux)
        unnamed = Path(folder) / "another-1.0-py3-none-any.whl"
        wrong.write_bytes(good.read_bytes())
        unnamed.write_bytes(good.read_bytes())
        ran = command("check-wheel", str(good))
        results.append(
            (
                "`check-wheel` exits 0 on a good wheel, and says what it holds",
                ran.returncode == 0 and ran.stdout.startswith(f"{good}: holds a program of"),
            )
        )
        ran = command("check-wheel", str(good), str(wrong))
        said = ran.stdout.splitlines()
        results.append(
            (
                "`check-wheel` exits 1 when one wheel of two is refused, and says which",
                ran.returncode == 1
                and len(said) == 2
                and said[0].startswith(f"{good}: holds a program of")
                and said[1].startswith(f"{wrong}: ")
                and "is not a 64-bit little-endian ELF file" in said[1],
            )
        )
        ran = command("check-wheel", str(unnamed))
        results.append(
            (
                "`check-wheel` exits 1 on a wheel that no platform of `release.toml` names",
                ran.returncode == 1
                and ran.stdout == f"{unnamed}: no platform of `release.toml` names it\n",
            )
        )
        binary = Path(folder) / PROGRAM
        binary.write_bytes(stand_in_binary(mac["target"]))
        out = Path(folder) / "out"
        ran = command("platform", "--target", "no-such", "--binary", str(binary), "--out", str(out))
        results.append(
            (
                "`platform` refuses a target that `release.toml` does not name",
                ran.returncode == 1 and "`no-such` is no target of" in ran.stderr,
            )
        )
        ran = command(
            "platform", "--target", linux["target"], "--binary", str(binary), "--out", str(out)
        )
        results.append(
            (
                "`platform` refuses a binary of another system, and writes nothing",
                ran.returncode == 1
                and "is not a 64-bit little-endian ELF file, so no wheel is written" in ran.stderr
                and not out.exists(),
            )
        )
    return results


def tag_cases(release: Release) -> Cases:
    """The cases of the tags that PyPI takes."""
    results: Cases = [
        (f"PyPI's rule accepts `{tag}`", pypi_accepts(tag))
        for tag in (
            "macosx_10_12_x86_64",
            "macosx_11_0_arm64",
            "manylinux_2_17_aarch64",
            "manylinux2014_x86_64",
            "musllinux_1_1_x86_64",
        )
    ]
    results.extend(
        (f"PyPI's rule refuses `{tag}`", not pypi_accepts(tag))
        for tag in (
            "linux_x86_64",
            "macosx_11_5_arm64",
            "macosx_16_0_arm64",
            "musllinux_1_1_ppc64",
            "manylinux_2_17_riscv32",
        )
    )
    results.append(
        (
            "every platform of `release.toml` carries tags PyPI accepts",
            all(pypi_accepts(t) for p in release.platforms for t in p["wheel"]),
        )
    )
    return results


def binary_cases(release: Release) -> Cases:
    """The cases of a binary held to its target and to its wheel's tags."""
    mac, linux = of_system(release, "-apple-"), of_system(release, "-linux-")
    on_mac, on_linux = stand_in_binary(mac["target"]), stand_in_binary(linux["target"])
    arch = linux["target"].split("-", maxsplit=1)[0]
    lie = "x86_64" if arch == "aarch64" else "aarch64"
    lying: Platform = {**linux, "wheel": [tag.replace(arch, lie) for tag in linux["wheel"]]}
    # A Mach-O header that states no load command, and so no oldest macOS.
    silent = on_mac[:16] + bytes(8) + on_mac[24:32]
    refused: list[tuple[str, Platform, bytes, str]] = [
        (
            "a wheel tagged for another processor than its binary's",
            lying,
            on_linux,
            f"is for `{lie}`, and the program is for `{arch}`",
        ),
        (
            "a macOS binary that needs a newer macOS than its wheel's tag promises",
            mac,
            stand_in_binary(mac["target"], (99, 0)),
            "the program needs macOS 99.0, and the tag",
        ),
        (
            "a binary for another processor than its target's",
            mac,
            stand_in_binary(other_processor(mac["target"])),
            f"and `{mac['target']}` is for",
        ),
        (
            "a Linux binary that loads a C library",
            linux,
            stand_in_binary(linux["target"], interpreter=True),
            "loads a C library",
        ),
        ("a Linux binary for a macOS target", mac, on_linux, "is not a 64-bit Mach-O file"),
        ("a macOS binary for a Linux target", linux, on_mac, "is not a 64-bit little-endian ELF"),
        ("a macOS binary that states no oldest macOS", mac, silent, "in no load command"),
        ("a macOS binary cut short in its header", mac, on_mac[:36], "is cut short"),
        ("a Linux binary cut short in its header", linux, on_linux[:64], "is cut short"),
        (
            "a macOS target's wheel tagged for Linux",
            {**mac, "wheel": linux["wheel"]},
            on_mac,
            "is not one of macOS",
        ),
        (
            "a Linux target's wheel tagged for macOS",
            {**linux, "wheel": mac["wheel"]},
            on_linux,
            "is not one of Linux",
        ),
    ]
    results: Cases = [
        (
            "every platform of `release.toml` meets a stand-in binary of its target",
            all(unmet(p, stand_in_binary(p["target"])) is None for p in release.platforms),
        )
    ]
    results.extend(
        (f"{what} is refused", words in (unmet(platform, binary) or ""))
        for what, platform, binary, words in refused
    )
    return results


def name_cases() -> Cases:
    """The cases of a version's spelling, and of the licence files."""
    results: Cases = [
        (
            "a version in no form that a registry reads is refused",
            "is not `X.Y.Z`" in refusal(lambda: python_spelling("0.1.0+build.1")),
        )
    ]
    spelled = [
        python_spelling(version)
        for version in ("1.2.3", "1.2.3-alpha.1", "1.2.3-beta.1", "1.2.3-rc.1")
    ]
    results.append(
        (
            "PyPI's spelling of a version is `1.2.3`, `1.2.3a1`, `1.2.3b1` and `1.2.3rc1`",
            spelled == ["1.2.3", "1.2.3a1", "1.2.3b1", "1.2.3rc1"],
        )
    )
    results.append(
        (
            "the licence files of a wheel are `LICENSE` and `NOTICE`, as they stand here",
            licence_files()
            == [(name, (ROOT / name).read_bytes()) for name in ("LICENSE", "NOTICE")],
        )
    )
    return results


def door_case(release: Release) -> Cases:
    """The case of the line by which `cargo xtask verify` runs these cases, in
    `members.toml`: it names the Python that `release.toml` pins, so that the
    one is held to the other."""
    members = tomllib.loads((ROOT / "members.toml").read_text(encoding="utf-8"))
    checks = members["member"].get("packaging", {}).get("check", {})
    words = checks.get("cases", {}).get("run", "").split()
    asked = [words[at + 1] for at, word in enumerate(words[:-1]) if word == "--python"]
    case = "`members.toml` runs these cases on the Python that `release.toml` pins"
    return [(case, asked == [release.python])]


def loading() -> Cases:
    """The case of the one way `package.py` loads a module: `own`, from the
    script's own folder; a module of the same name planted in the working
    directory, or on `PYTHONPATH`, is not the one loaded."""
    packaging = ROOT / "packaging"
    with tempfile.TemporaryDirectory() as folder:
        planted = Path(folder)
        (planted / "producer").mkdir()
        (planted / "producer" / "__init__.py").write_text("raise SystemExit('planted')\n")
        environment = {**os.environ, "PYTHONPATH": folder}
        ran = subprocess.run(
            [sys.executable, "-I", str(packaging / "package.py"), "runtime", "python"],
            cwd=folder,
            env=environment,
            check=False,
            capture_output=True,
            text=True,
        )
    case = "a module of the producer's name planted on `PYTHONPATH` or beside it is not loaded"
    return [(case, ran.returncode == 0 and ran.stdout == f"{Release().python}\n")]
