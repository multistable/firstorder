# SPDX-License-Identifier: Apache-2.0
"""What PyPI holds of a development build's version, and what is left to upload.

A development build that PyPI also holds is uploaded as its pre-release holds
it, byte for byte. A version is uploaded once, so before an upload the files
that PyPI holds under the version are read and held to the build's sums:

- every wheel held, with the build's bytes: nothing is left to upload;
- some held, with the build's bytes: the rest is left to upload;
- any file held that is not one of the build's, by its name or its bytes: the
  version is refused, since PyPI never takes a version's file twice.
"""

import json
import sys
import urllib.error
import urllib.request
from pathlib import Path

from producer.release import Release

# PyPI's JSON API, read for one version of one project.
PYPI = "https://pypi.org/pypi/{project}/{version}/json"
# The one client name that the read gives PyPI.
AGENT = "package.py"
# How long the read waits for PyPI, in seconds.
WAIT = 30
# The move that clears a version that PyPI holds with other bytes.
BUMP = (
    "Move `version` of `[workspace.package]` in the root `Cargo.toml` in a pull request, "
    "make the development build of its commit, and release that commit."
)

Sums = dict[str, str]
"""Each file by its name, and its SHA-256."""


def read_sums(text: str) -> Sums:
    """The files and their SHA-256 that `SHA256SUMS` lists, as `sha256sum`
    writes them. Refuses a line in another form, and a file listed twice."""
    sums: Sums = {}
    for line in text.splitlines():
        digest, gap, name = line.partition("  ")
        if not gap or len(digest) != 64 or any(c not in "0123456789abcdef" for c in digest):
            sys.exit(f"package.py: `SHA256SUMS` holds the line `{line}`, not `<sha256>  <file>`.")
        if name in sums:
            sys.exit(f"package.py: `SHA256SUMS` lists `{name}` twice.")
        sums[name] = digest
    return sums


def held_sums(answer: dict[str, object]) -> Sums:
    """The files and their SHA-256 that PyPI's JSON API answers for a version."""
    files = answer.get("urls")
    if not isinstance(files, list):
        sys.exit("package.py: PyPI's answer for the version lists no files (`urls`).")
    return {str(file["filename"]): str(file["digests"]["sha256"]) for file in files}


def left_to_upload(release: Release, ours: Sums, held: Sums) -> list[str]:
    """The wheels of `ours` that PyPI does not hold yet, sorted, after holding
    `ours` to the wheels that this checkout names and `held` to `ours`.
    Refuses a build whose wheels are not this checkout's, of its version, and
    a version that PyPI holds with a file that is not the build's."""
    wanted = sorted(release.wheel_name(platform) for platform in release.platforms)
    if sorted(ours) != wanted:
        sys.exit(
            f"package.py: the build's sums list {', '.join(f'`{n}`' for n in sorted(ours))}, "
            f"and the wheels of {release.project} {release.python_version} at this commit are "
            f"{', '.join(f'`{n}`' for n in wanted)}. Release the commit that the build was made of."
        )
    other = sorted(name for name, digest in held.items() if ours.get(name) != digest)
    if other:
        sys.exit(
            f"package.py: PyPI holds {release.project} {release.python_version} with "
            f"{', '.join(f'`{n}`' for n in other)}, which this build did not make, and a "
            f"version is uploaded once. {BUMP}"
        )
    return [name for name in wanted if name not in held]


def read_pypi(release: Release) -> Sums:
    """What PyPI holds of the workspace's version: nothing where it answers
    that it holds no such version. Any other failure stops."""
    address = PYPI.format(project=release.project, version=release.python_version)
    request = urllib.request.Request(address, headers={"User-Agent": AGENT})
    try:
        with urllib.request.urlopen(request, timeout=WAIT) as response:
            return held_sums(json.load(response))
    except urllib.error.HTTPError as failed:
        if failed.code == 404:
            return {}
        sys.exit(f"package.py: PyPI answered {failed.code} for `{address}`. Run it again.")
    except (urllib.error.URLError, TimeoutError) as failed:
        sys.exit(f"package.py: PyPI was not reached at `{address}`: {failed}. Run it again.")


def upload_plan(release: Release, sums: Path) -> list[str]:
    """Prints what PyPI holds of the build whose sums are `sums`, and returns
    what is left to upload."""
    ours = read_sums(sums.read_text(encoding="utf-8"))
    left = left_to_upload(release, ours, read_pypi(release))
    held = len(ours) - len(left)
    print(
        f"PyPI holds {held} of the {len(ours)} wheels of {release.project} "
        f"{release.python_version}, each with this build's bytes; "
        + (f"left to upload: {', '.join(left)}." if left else "nothing is left to upload."),
        file=sys.stderr,
    )
    return left
