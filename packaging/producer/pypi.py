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
from collections.abc import Callable
from pathlib import Path
from typing import NoReturn

from producer.release import Release, refuse

# PyPI's JSON API, read for one version of one project.
PYPI = "https://pypi.org/pypi/{project}/{version}/json"
# The one client name that the read gives PyPI.
AGENT = "package.py"
# How long the read waits for PyPI, in seconds.
WAIT = 30
# The status by which PyPI says that it holds no such version.
NOT_HELD = 404
# The digits of a SHA-256, as `sha256sum` writes one.
DIGITS = 64
# The move that clears a version that PyPI holds with other bytes.
BUMP = (
    "Move `version` of `[workspace.package]` in the root `Cargo.toml` in a pull request, "
    "make the development build of its commit, and run this again with `commit` set to it."
)

Sums = dict[str, str]
"""Each file by its name, and its SHA-256."""

Fetch = Callable[[str], bytes]
"""What reads the body that an address answers: PyPI, or a case's stand-in."""


def read_sums(text: str) -> Sums:
    """The files and their SHA-256 that `SHA256SUMS` lists, as `sha256sum`
    writes them. Refuses a line in another form, and a file listed twice."""
    sums: Sums = {}
    for line in text.splitlines():
        digest, gap, name = line.partition("  ")
        if not gap or len(digest) != DIGITS or any(c not in "0123456789abcdef" for c in digest):
            refuse(f"`SHA256SUMS` holds the line `{line}`, not `<sha256>  <file>`")
        if name in sums:
            refuse(f"`SHA256SUMS` lists `{name}` twice")
        sums[name] = digest
    return sums


def unread(address: str, why: str) -> NoReturn:
    """Stops: PyPI could not be read at `address`, for the reason `why`."""
    refuse(f"PyPI could not be read at `{address}`: {why}. Run it again")


def held_sums(body: bytes, address: str) -> Sums:
    """The files and their SHA-256 that PyPI's JSON API answers for a
    version, in `body`, read from `address`. A body that is not what PyPI
    sends is refused as PyPI that could not be read."""
    try:
        files = json.loads(body)["urls"]
        return {str(file["filename"]): str(file["digests"]["sha256"]) for file in files}
    except (ValueError, KeyError, TypeError):
        unread(address, "its answer is not the JSON of a version, with each file's digests")


def left_to_upload(release: Release, ours: Sums, held: Sums) -> list[str]:
    """The wheels of `ours` that PyPI does not hold yet, sorted, after holding
    `ours` to the wheels that this checkout names and `held` to `ours`.
    Refuses a build whose wheels are not this checkout's, of its version, and
    a version that PyPI holds with a file that is not the build's."""
    wanted = sorted(release.wheel_name(platform) for platform in release.platforms)
    if sorted(ours) != wanted:
        refuse(
            f"the build's sums list {', '.join(f'`{n}`' for n in sorted(ours))}, "
            f"and the wheels of {release.project} {release.python_version} at this commit are "
            f"{', '.join(f'`{n}`' for n in wanted)}. Run this again with `commit` set to the "
            "commit that the build was made of"
        )
    other = sorted(name for name, digest in held.items() if ours.get(name) != digest)
    if other:
        refuse(
            f"PyPI holds {release.project} {release.python_version} with "
            f"{', '.join(f'`{n}`' for n in other)}, which this build did not make, and a "
            f"version is uploaded once. {BUMP.removesuffix('.')}"
        )
    return [name for name in wanted if name not in held]


def fetch(address: str) -> bytes:
    """The body that `address` answers, read with the one client name. Raises
    `urllib.error.HTTPError` for a status that is not a success."""
    request = urllib.request.Request(address, headers={"User-Agent": AGENT})  # noqa: S310 -- `PYPI` states `https`
    with urllib.request.urlopen(request, timeout=WAIT) as response:  # noqa: S310 -- `PYPI` states `https`
        return bytes(response.read())


def read_pypi(release: Release, get: Fetch = fetch) -> Sums:
    """What PyPI holds of the workspace's version, read by `get`: nothing
    where PyPI answers 404, that it holds no such version. Any other status,
    no answer, or a body that is not what PyPI sends is refused."""
    address = PYPI.format(project=release.project, version=release.python_version)
    try:
        body = get(address)
    except urllib.error.HTTPError as failed:
        if failed.code == NOT_HELD:
            return {}
        unread(address, f"it answered {failed.code}")
    except (urllib.error.URLError, TimeoutError) as failed:
        unread(address, f"it did not answer ({failed})")
    return held_sums(body, address)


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
