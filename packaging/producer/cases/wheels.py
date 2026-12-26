# SPDX-License-Identifier: Apache-2.0
"""The cases of a wheel as it is built, and of each fault planted in a good one."""

import tempfile
import warnings
from pathlib import Path

from producer.binaries import stand_in_binary
from producer.cases.outcomes import Cases, only, refusal
from producer.cases.planted import (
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
from producer.files import write_zip
from producer.notices import Notices
from producer.release import Platform, Release
from producer.wheels import Build, hatchling_build, wheel, wheel_problems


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
                (
                    "notices that do not name a crate that the program links are refused before "
                    "the wheel is built"
                ),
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
                (
                    "a wheel whose notices do not name a crate that its platform's program links "
                    "is refused"
                ),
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
