# SPDX-License-Identifier: Apache-2.0
"""The cases of the folder that holds the notices, as a wheel is packed with
it and checked against it."""

import tempfile
from pathlib import Path

from producer.cases.outcomes import Cases, command, refusal
from producer.cases.planted import stand_in_notices
from producer.cases.stand_ins import stand_in_run
from producer.files import write_bytes
from producer.notices import (
    WRITTEN_FROM,
    Notices,
    crates_file,
    font_licences,
    keep,
    kept_records,
    library_record,
    packing_notices,
    read_notices,
)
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
                from_lock[0].endswith("  Cargo.lock\n")
                and read_notices(whole, release)
                == Notices(notices.text, notices.linked, library_record()["sha256"]),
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
        results += sum_cases(release, whole, Path(folder) / "sums")
        results += left_cases(release, notices, Path(folder) / "left")
        results += listing_cases(release, whole)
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


def sum_cases(release: Release, whole: Path, folder: Path) -> Cases:
    """The cases of what a folder says its notices were written from, against
    this checkout: `whole` is a folder of this checkout's, and each folder
    made under `folder` says one thing otherwise."""
    lines = (whole / WRITTEN_FROM).read_text(encoding="utf-8").splitlines(keepends=True)
    notices = read_notices(whole, release)
    results: Cases = [
        (
            (
                "a folder says the sum of the lock, of cargo-about's configuration, of the "
                "template, of the records of the kept files, of each kept file, of the lock of "
                "the pages' packages and of the licence of each of their fonts"
            ),
            [line.partition("  ")[2] for line in lines]
            == [
                "Cargo.lock\n",
                "packaging/notices/about.toml\n",
                "packaging/notices/notices.hbs\n",
                "packaging/notices/linked.toml\n",
                *(f"packaging/notices/{kept['file']}\n" for kept in kept_records()),
                "ui/pnpm-lock.yaml\n",
                *(f"ui/design-system/fonts/{name}\n" for name in font_licences()),
            ],
        )
    ]

    def said(name: str, written_from: list[str]) -> str:
        """What a folder that says `written_from` is refused with."""
        keep(notices, folder / name)
        write_bytes(folder / name / WRITTEN_FROM, "".join(written_from).encode())
        return refusal(lambda: read_notices(folder / name, release))

    for index, line in enumerate(lines):
        name = line.partition("  ")[2].strip()
        other = [*lines[:index], f"{'0' * 64}  {name}\n", *lines[index + 1 :]]
        results.append(
            (
                f"a folder whose notices were written from another `{name}` is refused",
                f"were written from another `{name}` than this checkout's" in said(name, other),
            )
        )
    results.append(
        (
            (
                "a folder that does not say the sum of a file that the notices are written from "
                "is refused"
            ),
            "were written from another `Cargo.lock` than this checkout's"
            in said("fewer", lines[1:]),
        )
    )
    results.append(
        (
            (
                "a folder that says the sum of a file that this checkout does not write notices "
                "from is refused"
            ),
            "were written from another `another` than this checkout's"
            in said("more", [*lines, f"{'0' * 64}  another\n"]),
        )
    )
    return results


def left_cases(release: Release, notices: Notices, folder: Path) -> Cases:
    """The cases of notices that a kept file is missing from: in the folder,
    where the line that names it is left; and in the checkout, where the file
    itself is not."""
    left = Notices(notices.text + b"<<< a-notice >>>\n", notices.linked)
    keep(left, folder / "left")
    keep(notices, folder / "whole")
    (folder / "none").mkdir()
    first = kept_records()[0]["file"]
    return [
        (
            "a folder whose notices still hold the line that names a kept file is refused",
            f"the notices of `{folder / 'left'}` hold the line `<<< a-notice >>>`, where a kept "
            "file was to stand" in refusal(lambda: read_notices(folder / "left", release)),
        ),
        (
            "a checkout that lacks a kept file is refused in the words of that file's record",
            f"`{folder / 'none' / first}` is not the file that `packaging/notices/linked.toml` "
            "records" in refusal(lambda: read_notices(folder / "whole", release, folder / "none")),
        ),
    ]


def listing_cases(release: Release, whole: Path) -> Cases:
    """The cases of a folder of notices against what cargo lists now for the
    target that a wheel is packed for: a manifest can change what a program
    links and leave the lock as it was."""
    notices = read_notices(whole, release)
    target = release.platforms[0]["target"]
    then = notices.linked[target]
    one = min(then)
    differs = f"for the program of `{target}` than it lists now"

    def packed(now: frozenset[str], fails: str = "") -> Notices | str:
        """The notices that the wheel of `target` is packed with where cargo
        lists the crates `now` for it, or what the folder is refused with."""
        run = stand_in_run(Notices(notices.text, {**notices.linked, target: now}), fails)
        try:
            return packing_notices(whole, release, target, run)
        except SystemExit as stop:
            return str(stop.code)

    return [
        (
            (
                "a wheel is packed with a folder of notices where cargo lists for the target the "
                "crates that it listed when they were written"
            ),
            packed(then) == notices,
        ),
        (
            (
                "a folder of notices written before the target's program linked one crate more "
                "is refused"
            ),
            f"{differs}: {len(then)} then, and {len(then) + 1} now, and `tokio 1.0.0` is in "
            "one list alone" in str(packed(then | {"tokio 1.0.0"})),
        ),
        (
            (
                "a folder of notices written before the target's program linked one crate fewer "
                "is refused"
            ),
            f"{differs}: {len(then)} then, and {len(then) - 1} now, and `{one}` is in one "
            "list alone" in str(packed(then - {one})),
        ),
        (
            "a `cargo tree` that fails as a wheel is packed is refused in its words",
            "`cargo tree` failed: it failed" in str(packed(then, "tree")),
        ),
    ]
