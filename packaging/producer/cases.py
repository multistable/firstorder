# SPDX-License-Identifier: Apache-2.0
"""The producer's own cases, which `package.py check` runs."""

import json
import os
import subprocess
import sys
import tempfile
import tomllib
import warnings
from pathlib import Path

from producer.binaries import stand_in_binary
from producer.cases_of_notices import folder_cases, kept_cases, making_cases, notice_cases
from producer.cases_of_pins import pin_cases
from producer.cases_of_programs import binary_cases, program_cases
from producer.cases_of_zips import zip_cases
from producer.files import write_zip
from producer.notices import WRITTEN_FROM, Notices, keep
from producer.outcomes import Cases, command, only, refusal
from producer.planted import (
    early_faults,
    laid_out,
    late_faults,
    of_system,
    one_more,
    other,
    other_processor,
    recorded,
    stand_in_notices,
)
from producer.release import (
    LICENCE_FILES,
    PROGRAM,
    ROOT,
    Platform,
    Release,
    licence_files,
    python_spelling,
)
from producer.wheels import Build, hatchling_build, pypi_accepts, wheel, wheel_problems

# Where a case that fails is said to be, and what to do about it, in the form of
# a finding of `cargo xtask verify`.
HOME = "packaging/producer/cases.py"
FIX = (
    "Change `packaging/producer/` so that the case holds. "
    "`uv run --no-project packaging/package.py check` runs them all."
)


def self_check(release: Release, *, findings: bool = False) -> None:
    """The producer's own cases: the list of what a wheel may hold refuses each
    fault planted in a good wheel, in its zip, in its program or in its
    notices; PyPI's tag rule passes and refuses its cases; and a tool, and a
    file kept for the notices, is taken as it is pinned. Prints one line a
    case, or with `findings` one finding, as JSON, for each case that fails
    and nothing for one that passes; exits non-zero when one fails."""
    results = build_cases(release)
    results += fault_cases(release)
    results += zip_cases(release)
    results += program_cases(release)
    results += command_cases(release)
    results += tag_cases(release)
    results += binary_cases(release)
    results += notice_cases(release)
    results += kept_cases()
    results += making_cases(release)
    results += folder_cases(release)
    results += pin_cases()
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


def build_cases(release: Release) -> Cases:
    """The cases of `wheel`, for which a stand-in builds: what it writes, and
    each thing that it refuses, before the build or after it."""
    platform = release.platforms[0]
    program = stand_in_binary(platform["target"])
    notices = stand_in_notices(release)
    files = recorded(release, laid_out(release, platform, program, notices))
    built: list[Path] = []

    def stand_in(*, differ: bool = False, more: bool = False) -> Build:
        """A builder that writes the laid-out wheel: its second build one byte
        off the first when `differ`, each with a file too many when `more`."""
        first = len(built)

        def build(release: Release, platform: Platform, _: bytes, __: Notices, out: Path) -> Path:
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
        twice = wheel(release, platform, program, notices, out / "twice", build=stand_in())
        results.append(
            (
                "a wheel whose two builds are the same bytes is written",
                twice.read_bytes() == good.read_bytes() and len(built) == 2,
            )
        )
        said = refusal(
            lambda: wheel(
                release, platform, program, notices, out / "a", build=stand_in(differ=True)
            )
        )
        results.append(
            ("a wheel whose second build differs by one byte is refused", "two builds of" in said)
        )
        said = refusal(
            lambda: wheel(release, platform, program, notices, out / "b", build=stand_in(more=True))
        )
        results.append(
            (
                "a wheel that is built with a file too many is refused, and not handed on",
                "is wrong: it holds `more`, which no wheel may hold" in said,
            )
        )
        before = len(built)
        untagged: Platform = {**platform, "wheel": ["linux_x86_64"]}
        said = refusal(
            lambda: wheel(release, untagged, program, notices, out / "c", build=stand_in())
        )
        results.append(
            (
                "a wheel at a tag that PyPI refuses is refused before it is built",
                "PyPI refuses the platform tag `linux_x86_64`" in said and len(built) == before,
            )
        )
        foreign = stand_in_binary(other_processor(platform["target"]))
        said = refusal(
            lambda: wheel(release, platform, foreign, notices, out / "d", build=stand_in())
        )
        results.append(
            (
                "a binary for another processor than its target's is refused before it is built",
                f"and `{platform['target']}` is for" in said
                and "so no wheel is written" in said
                and len(built) == before,
            )
        )
        short = stand_in_notices(release, "tokio 1.0.0")
        said = refusal(
            lambda: wheel(release, platform, program, short, out / "f", build=stand_in())
        )
        results.append(
            (
                "notices that do not name a crate that the program links are refused before the "
                "wheel is built",
                "the notices do not name `tokio 1.0.0`, which the program of" in said
                and "so no wheel is written" in said
                and len(built) == before,
            )
        )
        nameless = Release()
        nameless.project = "-"
        said = refusal(lambda: hatchling_build(nameless, platform, program, notices, out / "e"))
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
    notices = stand_in_notices(release)
    files = laid_out(release, platform, program, notices)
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
                wheel_problems(good, release, platform, notices, program) == [],
            )
        )
        for index, (what, entries, words) in enumerate(planted):
            with warnings.catch_warnings():
                # zipfile warns of the planted duplicate, which is the point.
                warnings.simplefilter("ignore", UserWarning)
                path = write_zip(Path(folder) / str(index) / good.name, entries)
            found = wheel_problems(path, release, platform, notices)
            results.append((f"a wheel that {what} is refused", only(found, words)))
        found = wheel_problems(good, release, platform, notices, program + b"\0")
        results.append(
            ("a wheel that is made from another binary is refused", only(found, "not the binary"))
        )
        found = wheel_problems(good, release, platform, stand_in_notices(release, "tokio 1.0.0"))
        results.append(
            (
                "a wheel whose notices do not name a crate that its platform's program links is "
                "refused",
                only(found, "its notices do not name `tokio 1.0.0`, which the program of"),
            )
        )
        named = Path(folder) / release.wheel_name(of_system(release, "-linux-"))
        named.write_bytes(good.read_bytes())
        found = wheel_problems(named, release, platform, notices)
        results.append(
            ("a wheel that is named for another platform is refused", only(found, "names it"))
        )
        # PyPI takes a tag of macOS 11 or later at its minor 0 alone.
        mac = of_system(release, "-apple-")
        minor: Platform = {**mac, "wheel": [tag.replace("_0_", "_5_") for tag in mac["wheel"]]}
        on_mac = stand_in_binary(mac["target"])
        entries = recorded(release, laid_out(release, minor, on_mac, notices))
        path = write_zip(Path(folder) / release.wheel_name(minor), entries)
        found = wheel_problems(path, release, minor, notices)
        results.append(
            (
                "a wheel at a tag that PyPI refuses is refused when it is checked",
                only(found, "PyPI refuses the platform tag"),
            )
        )
    return results


def command_cases(release: Release) -> Cases:
    """The cases of the commands that a workflow's step stands on: what
    `check-wheel` and `platform` say, and how each exits."""
    mac, linux = of_system(release, "-apple-"), of_system(release, "-linux-")
    notices = stand_in_notices(release)
    results: Cases = []
    with tempfile.TemporaryDirectory() as folder:
        on_mac = stand_in_binary(mac["target"])
        entries = recorded(release, laid_out(release, mac, on_mac, notices))
        good = write_zip(Path(folder) / release.wheel_name(mac), entries)
        held = str(Path(folder) / "notices")
        keep(notices, Path(held))
        # The good wheel's bytes under a Linux wheel's name, and under no platform's.
        wrong = Path(folder) / release.wheel_name(linux)
        unnamed = Path(folder) / "another-1.0-py3-none-any.whl"
        wrong.write_bytes(good.read_bytes())
        unnamed.write_bytes(good.read_bytes())
        ran = command("check-wheel", "--notices", held, str(good))
        results.append(
            (
                "`check-wheel` exits 0 on a good wheel, and says what it holds",
                ran.returncode == 0 and ran.stdout.startswith(f"{good}: holds a program of"),
            )
        )
        ran = command("check-wheel", "--notices", held, str(good), str(wrong))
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
        ran = command("check-wheel", "--notices", held, str(unnamed))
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
        given = ("--binary", str(binary), "--notices", held, "--out", str(out))
        ran = command("platform", "--target", "no-such", *given)
        results.append(
            (
                "`platform` refuses a target that `release.toml` does not name",
                ran.returncode == 1 and "`no-such` is no target of" in ran.stderr,
            )
        )
        ran = command("platform", "--target", linux["target"], *given)
        results.append(
            (
                "`platform` refuses a binary of another system, and writes nothing",
                ran.returncode == 1
                and "is not a 64-bit little-endian ELF file, so no wheel is written" in ran.stderr
                and not out.exists(),
            )
        )
        (Path(held) / WRITTEN_FROM).write_text(f"{'0' * 64}  Cargo.lock\n", encoding="utf-8")
        ran = command("platform", "--target", mac["target"], *given)
        results.append(
            (
                "`platform` refuses a folder of notices written from another lock, and writes "
                "nothing",
                ran.returncode == 1
                and "were written from another `Cargo.lock`" in ran.stderr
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
            "the licence files of a wheel are `LICENSE` and `NOTICE`, as they stand here, and "
            "the notices that it is given",
            LICENCE_FILES == ("LICENSE", "NOTICE", "THIRD-PARTY-NOTICES")
            and licence_files(b"given")
            == [
                ("LICENSE", (ROOT / "LICENSE").read_bytes()),
                ("NOTICE", (ROOT / "NOTICE").read_bytes()),
                ("THIRD-PARTY-NOTICES", b"given"),
            ],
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
