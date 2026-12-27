# SPDX-License-Identifier: Apache-2.0
"""The cases of the tags that PyPI takes, of a version's spelling, and of the licence files."""

from producer.cases.outcomes import Cases, refusal
from producer.release import LICENCE_FILES, ROOT, Release, licence_files, python_spelling
from producer.wheels import pypi_accepts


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
            (
                "the licence files of a wheel are `LICENSE` and `NOTICE`, as they stand here, and "
                "the notices and the standard library's account that it is given"
            ),
            LICENCE_FILES == ("LICENSE", "NOTICE", "THIRD-PARTY-NOTICES", "COPYRIGHT-library.html")
            and licence_files(b"given", b"account")
            == [
                ("LICENSE", (ROOT / "LICENSE").read_bytes()),
                ("NOTICE", (ROOT / "NOTICE").read_bytes()),
                ("THIRD-PARTY-NOTICES", b"given"),
                ("COPYRIGHT-library.html", b"account"),
            ],
        )
    )
    return results
