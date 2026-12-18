# SPDX-License-Identifier: Apache-2.0
"""The cases of the folder that holds the notices, as a wheel is packed with
it and checked against it."""

import tempfile
from pathlib import Path

from producer.cases.outcomes import Cases, command, refusal
from producer.cases.planted import stand_in_notices
from producer.files import write_bytes
from producer.notices import WRITTEN_FROM, crates_file, keep, read_notices
from producer.release import Release


def folder_cases(release: Release) -> Cases:
    """The cases of the folder that holds the notices, each platform's crates
    and what they were written from, as a wheel is packed with it and checked
    against it."""
    notices = stand_in_notices(release)
    first = release.platforms[0]["target"]
    results: Cases = []
    with tempfile.TemporaryDirectory() as folder:
        whole, partial, unsaid, stale = (
            Path(folder) / name for name in ("whole", "partial", "unsaid", "stale")
        )
        for held in (whole, partial, unsaid, stale):
            keep(notices, held)
        (partial / crates_file(first)).unlink()
        (unsaid / WRITTEN_FROM).unlink()
        from_lock = (stale / WRITTEN_FROM).read_text(encoding="utf-8").splitlines(keepends=True)
        other_lock = f"{'0' * 64}  Cargo.lock\n"
        write_bytes(stale / WRITTEN_FROM, "".join([other_lock, *from_lock[1:]]).encode())
        results.append(
            (
                "the folder of the notices is read as the notices and each platform's crates",
                from_lock[0].endswith("  Cargo.lock\n") and read_notices(whole, release) == notices,
            )
        )
        results.append(
            (
                "a folder that lacks the crates of a platform is refused",
                f"what they were written from (`{partial / crates_file(first)}`)"
                in refusal(lambda: read_notices(partial, release)),
            )
        )
        results.append(
            (
                "a folder that does not say what its notices were written from is refused",
                f"what they were written from (`{unsaid / WRITTEN_FROM}`)"
                in refusal(lambda: read_notices(unsaid, release)),
            )
        )
        another = (
            f"the notices of `{stale}` were written from another `Cargo.lock` than this checkout's"
        )
        results.append(
            (
                "a folder whose notices were written from another lock is refused",
                another in refusal(lambda: read_notices(stale, release)),
            )
        )
        ran = command("check-wheel", "--notices", str(partial), str(Path(folder) / "a.whl"))
        results.append(
            (
                "`check-wheel` refuses a folder of notices that lacks a platform's crates",
                ran.returncode == 1 and "`package.py notices --out" in ran.stderr,
            )
        )
        ran = command("check-wheel", "--notices", str(stale), str(Path(folder) / "a.whl"))
        results.append(
            (
                "`check-wheel` refuses a folder of notices written from another lock",
                ran.returncode == 1 and another in ran.stderr,
            )
        )
    return results
