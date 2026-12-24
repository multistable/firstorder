# SPDX-License-Identifier: Apache-2.0
"""What `release.toml` and the workspace state, read once.

That is the paths, names and versions, and the project that hatchling builds a
platform's wheel from.
"""

import json
import re
import sys
import tomllib
from pathlib import Path
from typing import NoReturn, TypedDict

ROOT = Path(__file__).resolve().parent.parent.parent
RELEASE = ROOT / "packaging" / "release.toml"
WHEEL_HOOK = ROOT / "packaging" / "wheel" / "hatch_build.py"
# The page that a wheel carries as its description.
WHEEL_README = ROOT / "packaging" / "wheel" / "README.md"
PROGRAM = "firstorder"
PROGRAM_CRATE = ROOT / "crates" / "hosts" / PROGRAM
# The notices of what the program links, as a wheel names them.
NOTICES = "THIRD-PARTY-NOTICES"
# The standard library's own account of the licences of the crates it is built
# from, as the toolchain names it and a wheel carries it.
LIBRARY = "COPYRIGHT-library.html"
# The licence files that each wheel holds: the project's own, the notices, and
# the standard library's account.
LICENCE_FILES = ("LICENSE", "NOTICE", NOTICES, LIBRARY)
# A fixed time for every entry of a zip, so that a rebuild is the same file:
# the earliest a zip can hold.
EPOCH = (1980, 1, 1, 0, 0, 0)
EPOCH_SECONDS = 315532800
# The version of the core metadata that a wheel's `METADATA` is written in, and
# the kind of text that its description is.
CORE_METADATA = "2.4"
README_TYPE = "text/markdown"


# The forms the workspace's version takes, which every registry reads alike:
# `X.Y.Z`, or a pre-release `X.Y.Z-alpha.N`, `X.Y.Z-beta.N` or `X.Y.Z-rc.N`;
# never build metadata (`+…`). PyPI spells a pre-release `X.Y.ZaN`, `X.Y.ZbN`,
# `X.Y.ZrcN`, which orders as SemVer does.
VERSION = re.compile(
    r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(?:-(alpha|beta|rc)\.(0|[1-9][0-9]*))?"
)
PYTHON_PRE = {"alpha": "a", "beta": "b", "rc": "rc"}


def refuse(why: str) -> NoReturn:
    """Ends the run, and says why."""
    sys.exit(f"package.py: {why}.")


def python_spelling(version: str) -> str:
    """The version as PyPI spells it: `1.2.3` stays, `1.2.3-rc.1` is `1.2.3rc1`.
    Refuses any other form."""
    found = VERSION.fullmatch(version)
    if found is None:
        sys.exit(
            f"package.py: the workspace's version `{version}` is not `X.Y.Z` or "
            "`X.Y.Z-alpha.N`, `-beta.N`, `-rc.N`, the forms a version takes."
        )
    major, minor, patch, pre, number = found.groups()
    return f"{major}.{minor}.{patch}" + (f"{PYTHON_PRE[pre]}{number}" if pre else "")


class Platform(TypedDict):
    """A platform of `release.toml`: its Rust target, GitHub's runner, and its wheel's tags."""

    target: str
    runner: str
    wheel: list[str]


class Release:
    """What `release.toml` and the workspace state, read once."""

    def __init__(self) -> None:
        """Reads the three files, and the wheel's page."""
        release = tomllib.loads(RELEASE.read_text(encoding="utf-8"))
        workspace = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
        crate = tomllib.loads((PROGRAM_CRATE / "Cargo.toml").read_text(encoding="utf-8"))
        self.project: str = release["pypi-project"]
        self.platforms: list[Platform] = release["platform"]
        self.python: str = release["python"]
        # The image's base and the BuildKit that builds it, each by its digest,
        # and the version of `buildx`.
        self.image: dict[str, str] = release["image"]
        self.version: str = workspace["workspace"]["package"]["version"]
        self.python_version: str = python_spelling(self.version)
        self.licence: str = workspace["workspace"]["package"]["license"]
        self.repository: str = workspace["workspace"]["package"]["repository"]
        self.description: str = crate["package"]["description"]
        self.readme: str = WHEEL_README.read_text(encoding="utf-8")

    def wheel_name(self, platform: Platform) -> str:
        """The name of a platform's wheel."""
        name = self.project.replace("-", "_")
        return f"{name}-{self.python_version}-py3-none-{'.'.join(platform['wheel'])}.whl"

    def image_archive(self) -> str:
        """The image's OCI layout, as one tar."""
        return f"{PROGRAM}-{self.version}-image.oci.tar"

    def image_index(self) -> str:
        """The image's index, whose SHA-256 is the image's digest."""
        return f"{PROGRAM}-{self.version}-image-index.json"

    def platform(self, target: str) -> Platform:
        """The platform of `target`, refused where `release.toml` has none."""
        for platform in self.platforms:
            if platform["target"] == target:
                return platform
        sys.exit(f"package.py: `{target}` is no target of `{RELEASE.relative_to(ROOT)}`.")

    def fields(self) -> list[tuple[str, str]]:
        """The fields that every wheel's `METADATA` carries, and no other: what
        hatchling writes from the project of `wheel_project`, in its order.
        The page of the wheel follows them, as the description."""
        return [
            ("Metadata-Version", CORE_METADATA),
            ("Name", self.project),
            ("Version", self.python_version),
            ("Summary", self.description),
            ("Project-URL", f"Repository, {self.repository}"),
            ("License-Expression", self.licence),
            *(("License-File", name) for name in LICENCE_FILES),
            ("Description-Content-Type", README_TYPE),
        ]


def licence_files(notices: bytes, library: bytes) -> list[tuple[str, bytes]]:
    """The licence files' names and bytes: the repository's own two, the
    notices `notices` of what the program links, and the standard library's
    account `library`."""
    own = [(name, (ROOT / name).read_bytes()) for name in LICENCE_FILES[:2]]
    return [*own, (NOTICES, notices), (LIBRARY, library)]


def wheel_project(release: Release, platform: Platform) -> str:
    """The `pyproject.toml` from which hatchling writes a platform's wheel:
    the project's names and version, core metadata 2.4, and the hook with the
    program and the tag. Strings are written as JSON writes them, which TOML
    reads alike."""
    q = json.dumps
    tag = f"py3-none-{'.'.join(platform['wheel'])}"
    return "\n".join(
        [
            "[build-system]",
            f"requires = [{q('hatchling')}]",
            f"build-backend = {q('hatchling.build')}",
            "",
            "[project]",
            f"name = {q(release.project)}",
            f"version = {q(release.python_version)}",
            f"description = {q(release.description)}",
            f"readme = {{ file = {q('README.md')}, content-type = {q(README_TYPE)} }}",
            f"license = {q(release.licence)}",
            f"license-files = [{', '.join(q(name) for name in LICENCE_FILES)}]",
            "",
            "[project.urls]",
            f"Repository = {q(release.repository)}",
            "",
            "[tool.hatch.build.targets.wheel]",
            "bypass-selection = true",
            f"core-metadata-version = {q(CORE_METADATA)}",
            "",
            "[tool.hatch.build.targets.wheel.hooks.custom]",
            f"path = {q(WHEEL_HOOK.name)}",
            f"program = {q(PROGRAM)}",
            f"tag = {q(tag)}",
            "",
        ]
    )
