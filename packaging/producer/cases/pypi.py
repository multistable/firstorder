# SPDX-License-Identifier: Apache-2.0
"""The cases of what PyPI holds of a development build's version, and what is left to upload."""

from producer.cases.outcomes import Cases, refusal
from producer.pypi import BUMP, held_sums, left_to_upload, read_sums
from producer.release import Release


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
    answer = {"urls": [{"filename": first, "digests": {"sha256": ours[first]}}]}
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
            f"`{first}`, which this build did not make" in said and BUMP in said,
        ),
        (
            "a version that PyPI holds with a file that the build did not make is refused",
            "`stray.whl`, which this build did not make" in other,
        ),
        (
            "a build whose sums do not list every wheel of this checkout's version is refused",
            "Release the commit that the build was made of" in refusal(
                lambda: left_to_upload(release, short, {})
            ),
        ),
        ("`SHA256SUMS` is read as `sha256sum` writes it", read_sums(line) == ours),
        (
            "a line of `SHA256SUMS` in another form is refused",
            "not `<sha256>  <file>`" in refusal(lambda: read_sums(f"abc  {first}")),
        ),
        (
            "a file that `SHA256SUMS` lists twice is refused",
            "lists" in refusal(lambda: read_sums(f"{line}\n{line}")),
        ),
        ("PyPI's answer is read as each file and its SHA-256", held_sums(answer) == {first: ours[first]}),
    ]
