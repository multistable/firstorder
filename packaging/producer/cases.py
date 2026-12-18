# SPDX-License-Identifier: Apache-2.0
"""The producer's own cases, which `package.py check` runs."""

import json
import os
import subprocess
import sys
import tempfile
import warnings
from collections.abc import Callable
from pathlib import Path

from producer.binaries import meets_tags, stand_in_binary
from producer.files import Entry, write_zip
from producer.release import PROGRAM, ROOT, Platform, Release, licence_files, python_spelling
from producer.wheels import Build, pypi_accepts, record_line, wheel, wheel_problems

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
    platform = release.platforms[0]
    program = b"\x7fprogram"
    stem = f"{release.project.replace('-', '_')}-{release.python_version}"
    info = f"{stem}.dist-info"
    script = f"{stem}.data/scripts/{PROGRAM}"
    tags = "".join(f"Tag: py3-none-{tag}\n" for tag in platform["wheel"])
    # A wheel laid out by hand as hatchling lays it out, for the cases: they
    # run with no hatchling installed.
    files = [
        (script, program, 0o755),
        (f"{info}/METADATA", f"Metadata-Version: 2.4\n{release.metadata()}".encode(), 0o644),
    ]
    files += [
        (f"{info}/WHEEL", f"Wheel-Version: 1.0\nRoot-Is-Purelib: false\n{tags}".encode(), 0o644)
    ]
    files += [(f"{info}/licenses/{name}", data, 0o644) for name, data in licence_files()]
    files.append(
        (
            f"{info}/RECORD",
            "".join(f"{record_line(n, d)}\n" for n, d, _ in files).encode()
            + f"{info}/RECORD,,\n".encode(),
            0o644,
        )
    )
    results = built_twice(release, platform, program, files)
    results += fault_cases(release, platform, program, files)
    results += platform_cases(release, platform, program)
    results += name_cases()
    results.extend(loading())
    for what, passed in results:
        if not findings:
            print(("pass: " if passed else "FAIL: ") + what)
        elif not passed:
            message = f"This case of the producer does not hold: {what}."
            said = {"path": HOME, "line": 1, "rule": "test", "message": message, "fix": FIX}
            print(json.dumps(said))
    if not all(passed for _, passed in results):
        sys.exit(1)


def built_twice(release: Release, platform: Platform, program: bytes, files: list[Entry]) -> Cases:
    """The cases of a wheel that is built twice, from `files` as hatchling lays them out."""
    results: Cases = []
    with tempfile.TemporaryDirectory() as folder:
        good = write_zip(Path(folder) / "good" / release.wheel_name(platform), files)

        def stand_in(*, differ: bool) -> Build:
            """A builder that writes the laid-out wheel, its second build one
            byte off the first when `differ`."""
            builds: list[Path] = []

            def build(release: Release, platform: Platform, _: bytes, out: Path) -> Path:
                builds.append(out)
                changed = [
                    (
                        n,
                        d + b"\n" if differ and len(builds) > 1 and n.endswith("/METADATA") else d,
                        m,
                    )
                    for n, d, m in files
                ]
                return write_zip(out / release.wheel_name(platform), changed)

            return build

        twice = wheel(release, platform, program, Path(folder) / "twice", stand_in(differ=False))
        results.append(
            (
                "a wheel whose two builds are the same bytes is written",
                twice.read_bytes() == good.read_bytes(),
            )
        )
        try:
            wheel(release, platform, program, Path(folder) / "apart", stand_in(differ=True))
            apart = False
        except SystemExit as stop:
            apart = "two builds of" in str(stop.code)
        results.append(("a wheel whose second build differs by one byte is refused", apart))
    return results


def fault_cases(release: Release, platform: Platform, program: bytes, files: list[Entry]) -> Cases:
    """The cases of a good wheel of `files`, and of each fault planted in it."""
    results: Cases = []
    script = files[0][0]
    with tempfile.TemporaryDirectory() as folder:
        good = write_zip(Path(folder) / "good" / release.wheel_name(platform), files)

        def planted(
            name: str,
            change: Callable[[list[Entry]], list[Entry]],
            words: str,
            binary: bytes | None = None,
        ) -> None:
            with warnings.catch_warnings():
                # zipfile warns of the planted duplicate, which is the point.
                warnings.simplefilter("ignore", UserWarning)
                path = write_zip(Path(folder) / name / good.name, change([*files]))
            found = wheel_problems(path, release, platform, binary)
            results.append(
                (
                    f"a wheel that {name.replace('-', ' ')} is refused",
                    any(words in p for p in found),
                )
            )

        results.append(
            (
                "a wheel laid out as hatchling lays it out holds what the list gives",
                wheel_problems(good, release, platform, program) == [],
            )
        )
        planted(
            "holds-one-more-file",
            lambda f: [*f[:-1], (f"{PROGRAM}/__init__.py", b"", 0o644), f[-1]],
            "which no wheel may hold",
        )
        planted(
            "holds-a-file-of-pathspec",
            lambda f: [*f[:-1], ("pathspec/__init__.py", b"", 0o644), f[-1]],
            "`pathspec/__init__.py`, which no wheel",
        )
        planted(
            "holds-a-file-of-hatchling",
            lambda f: [*f[:-1], ("hatchling/build.py", b"", 0o644), f[-1]],
            "`hatchling/build.py`, which no wheel",
        )
        planted(
            "names-a-dependency",
            lambda f: [
                (n, d + b"Requires-Dist: pathspec\n", m) if n.endswith("/METADATA") else (n, d, m)
                for n, d, m in f
            ],
            "names a dependency",
        )
        planted("lacks-the-program", lambda f: f[1:], f"lacks `{script}`")
        planted(
            "holds-the-program-unexecutable",
            lambda f: [(f[0][0], f[0][1], 0o644), *f[1:]],
            "has mode 0o644",
        )
        planted(
            "holds-another-program-than-its-record",
            lambda f: [(f[0][0], b"other", 0o755), *f[1:]],
            "`RECORD`",
        )
        planted("holds-the-program-twice", lambda f: [f[0], *f], "twice")
        planted("is-made-from-another-binary", lambda f: f, "not the binary", b"another")
        planted(
            "gives-other-tags-in-wheel",
            lambda f: [
                (n, d.replace(b"Tag: py3-none-", b"Tag: py3-none-x"), m)
                if n.endswith("/WHEEL")
                else (n, d, m)
                for n, d, m in f
            ],
            "its `WHEEL` gives the tags",
        )
        results.append(named_for_another(release, platform, good))
    return results


def named_for_another(release: Release, platform: Platform, good: Path) -> tuple[str, bool]:
    """The case of a good wheel under the name of another platform's."""
    other = next(p for p in release.platforms if p["wheel"] != platform["wheel"])
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / release.wheel_name(other)
        path.write_bytes(good.read_bytes())
        found = wheel_problems(path, release, platform)
    case = "a wheel that is named for another platform is refused"
    return (case, any("names it" in problem for problem in found))


def platform_cases(release: Release, platform: Platform, program: bytes) -> Cases:
    """The cases of the tags that PyPI takes, and of a binary held to its wheel's."""
    results: Cases = []
    try:
        with tempfile.TemporaryDirectory() as folder:
            wheel(release, {**platform, "wheel": ["linux_x86_64"]}, program, Path(folder))
        refused = False
    except SystemExit as stop:
        refused = "PyPI refuses the platform tag `linux_x86_64`" in str(stop.code)
    results.append(("the producer refuses to write a wheel that the list refuses", refused))
    results.extend(
        (f"PyPI's rule accepts `{tag}`", pypi_accepts(tag))
        for tag in (
            "macosx_10_12_x86_64",
            "macosx_11_0_arm64",
            "manylinux_2_17_aarch64",
            "manylinux2014_x86_64",
            "musllinux_1_1_x86_64",
        )
    )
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

    def meets(platform: Platform, binary: bytes) -> str:
        try:
            meets_tags(platform, binary)
        except SystemExit as stop:
            return str(stop.code)
        return ""

    results.append(
        (
            "every platform of `release.toml` meets a stand-in binary of its target",
            all(meets(p, stand_in_binary(p["target"])) == "" for p in release.platforms),
        )
    )
    by_target = {p["target"]: p for p in release.platforms}
    linux = by_target.get("x86_64-unknown-linux-musl", release.platforms[-1])
    lying: Platform = {
        **linux,
        "wheel": [tag.replace("x86_64", "aarch64") for tag in linux["wheel"]],
    }
    results.append(
        (
            "an x86_64 binary's wheel tagged aarch64 is refused",
            "is for `aarch64`" in meets(lying, stand_in_binary(linux["target"])),
        )
    )
    mac = by_target.get("aarch64-apple-darwin", release.platforms[0])
    results.append(
        (
            "an arm64 macOS wheel tagged macosx_10_9 is refused",
            "promises 10.9"
            in meets({**mac, "wheel": ["macosx_10_9_arm64"]}, stand_in_binary(mac["target"])),
        )
    )
    results.append(
        (
            "a binary for another processor is refused",
            "is for `x86_64`" in meets(mac, stand_in_binary("x86_64-apple-darwin")),
        )
    )
    results.append(
        (
            "a Linux binary that loads a C library is refused",
            "loads a C library" in meets(linux, stand_in_binary(linux["target"], interpreter=True)),
        )
    )
    return results


def name_cases() -> Cases:
    """The cases of a version's spelling, and of the licence files."""
    results: Cases = []
    try:
        python_spelling("0.1.0+build.1")
        results.append(("a version in no form that a registry reads is refused", False))
    except SystemExit:
        results.append(("a version in no form that a registry reads is refused", True))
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
