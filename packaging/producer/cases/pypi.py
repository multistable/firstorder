# SPDX-License-Identifier: Apache-2.0
"""The cases of what PyPI holds of a development build's version, and what is left to upload."""

import json
from email.message import Message
import urllib.error

from producer.cases.outcomes import Cases, refusal
from producer.pypi import BUMP, PYPI, Fetch, held_sums, left_to_upload, read_pypi, read_sums
from producer.release import Release


def answering(status: int = 200, body: bytes = b"") -> Fetch:
    """A stand-in for PyPI that answers every address with `status`, and with
    `body` where that is a success."""

    def get(address: str) -> bytes:
        if status != 200:
            raise urllib.error.HTTPError(address, status, "stand-in", Message(), None)
        return body

    return get


def silent(address: str) -> bytes:
    """A stand-in for PyPI that does not answer."""
    raise urllib.error.URLError("no answer")


def pypi_cases(release: Release) -> Cases:
    """The three states that a run cut short can leave PyPI in, each planted,
    and the refusals of a build that is not this checkout's and of sums out of
    form."""
    names = sorted(release.wheel_name(platform) for platform in release.platforms)
    ours = {name: f"{index:064x}" for index, name in enumerate(names, start=1)}
    first = names[0]
    said = refusal(lambda: left_to_upload(release, ours, {first: "f" * 64}))
    other = refusal(lambda: left_to_upload(release, ours, {**ours, "stray.whl": "e" * 64}))
    short = dict(list(ours.items())[1:])
    line = "\n".join(f"{digest}  {name}" for name, digest in ours.items())
    answer = json.dumps({"urls": [{"filename": first, "digests": {"sha256": ours[first]}}]})
    address = PYPI.format(project=release.project, version=release.python_version)
    unread = f"package.py: PyPI could not be read at `{address}`: "
    named = ", ".join(f"`{name}`" for name in names)
    return [
        (
            "with nothing held, every wheel of the build is left to upload",
            left_to_upload(release, ours, {}) == names,
        ),
        (
            "with every wheel held with the build's bytes, nothing is left to upload",
            left_to_upload(release, ours, dict(ours)) == [],
        ),
        (
            "with some wheels held with the build's bytes, the rest is left to upload",
            left_to_upload(release, ours, {first: ours[first]}) == names[1:],
        ),
        (
            "a version that PyPI holds with a wheel of other bytes is refused, with the move",
            said
            == f"package.py: PyPI holds {release.project} {release.python_version} with "
            f"`{first}`, which this build did not make, and a version is uploaded once. {BUMP}",
        ),
        (
            "a version that PyPI holds with a file that the build did not make is refused",
            other
            == f"package.py: PyPI holds {release.project} {release.python_version} with "
            f"`stray.whl`, which this build did not make, and a version is uploaded once. {BUMP}",
        ),
        (
            "a build whose sums do not list every wheel of this checkout's version is refused",
            refusal(lambda: left_to_upload(release, short, {}))
            == f"package.py: the build's sums list {', '.join(f'`{n}`' for n in sorted(short))}, "
            f"and the wheels of {release.project} {release.python_version} at this commit are "
            f"{named}. Run this again with `commit` set to the commit that the build was made of.",
        ),
        ("`SHA256SUMS` is read as `sha256sum` writes it", read_sums(line) == ours),
        (
            "a line of `SHA256SUMS` in another form is refused",
            refusal(lambda: read_sums(f"abc  {first}"))
            == f"package.py: `SHA256SUMS` holds the line `abc  {first}`, not `<sha256>  <file>`.",
        ),
        (
            "a file that `SHA256SUMS` lists twice is refused",
            refusal(lambda: read_sums(f"{line}\n{line}"))
            == f"package.py: `SHA256SUMS` lists `{first}` twice.",
        ),
        (
            "PyPI's answer is read as each file and its SHA-256",
            read_pypi(release, answering(body=answer.encode())) == {first: ours[first]},
        ),
        ("PyPI's 404 alone reads as nothing held", read_pypi(release, answering(404)) == {}),
        (
            "PyPI that answers 503 is refused as not read",
            refusal(lambda: read_pypi(release, answering(503)))
            == f"{unread}it answered 503. Run it again.",
        ),
        (
            "PyPI that does not answer is refused as not read",
            refusal(lambda: read_pypi(release, silent))
            == f"{unread}it did not answer (<urlopen error no answer>). Run it again.",
        ),
        *(
            (
                f"PyPI's answer {what} is refused as not read",
                refusal(lambda body=body: held_sums(body, address))
                == f"{unread}its answer is not the JSON of a version, with each file's digests. "
                "Run it again.",
            )
            for what, body in (
                ("that is not JSON", b"<html>"),
                ("that lacks its digests", json.dumps({"urls": [{"filename": first}]}).encode()),
            )
        ),
    ]
