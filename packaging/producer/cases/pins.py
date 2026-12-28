# SPDX-License-Identifier: Apache-2.0
"""The cases of a tool taken at the version, and by the bytes, that it is pinned at."""

import hashlib
import tempfile
from pathlib import Path

from producer.cases.outcomes import Cases, command, refusal
from producer.files import write_bytes
from producer.pins import Row, pin, pinned_program, pinned_tools


def pin_cases() -> Cases:
    """The cases of a tool taken at the version, and by the bytes, that
    `tools/xtask/tools.toml` pins."""
    rows = pinned_tools()
    held = b"the program"
    sum_of_it = hashlib.sha256(held).hexdigest()
    row: Row = {"name": "tool", "version": "1.2.3", "program_sha256": sum_of_it}
    twice = [row, {**row, "version": "1.2.4"}]
    results: Cases = [
        (
            "a tool that is pinned for each machine at one version is taken at it",
            pin([row, dict(row)], "tool") == "1.2.3",
        ),
        (
            "a tool that is pinned at two versions is refused",
            "pins `tool` at 1.2.3 and 1.2.4" in refusal(lambda: pin(twice, "tool")),
        ),
        (
            "a tool that is not pinned is refused",
            "pins `another` at no version" in refusal(lambda: pin([row], "another")),
        ),
    ]
    unversioned: Row = {"name": "tool", "program_sha256": sum_of_it}
    for what, pinned in (
        ("whose one row gives no version", [unversioned]),
        ("of which one row gives a version and another none", [row, unversioned]),
        ("whose row gives an empty version", [{**row, "version": ""}]),
    ):
        said = refusal(lambda pinned=pinned: pin(pinned, "tool"))
        results.append(
            (
                f"a tool {what} is refused",
                "a row of `tool` in `tools/xtask/tools.toml` gives no `version`" in said,
            )
        )
    ran = command("pin", "uv")
    results.append(
        (
            "`pin uv` prints the one version that `tools/xtask/tools.toml` gives `uv`",
            ran.returncode == 0
            and [ran.stdout] == sorted({f"{r['version']}\n" for r in rows if r["name"] == "uv"}),
        )
    )
    ran = command("pin", "no-such")
    results.append(
        (
            "`pin` refuses a tool that `tools/xtask/tools.toml` does not name",
            ran.returncode == 1 and "pins `no-such` at no version" in ran.stderr,
        )
    )
    with tempfile.TemporaryDirectory() as folder:
        installed, other, empty = (Path(folder) / name for name in ("installed", "other", "empty"))
        write_bytes(installed / "tool", held, 0o755)
        write_bytes(other / "tool", held + b"\0", 0o755)
        empty.mkdir()
        results.append(
            (
                "a pinned tool's program of the pinned bytes is taken from where the door puts it",
                pinned_program([row], "tool", installed) == installed / "tool",
            )
        )
        for what, where in (("of other bytes", other), ("that is not installed", empty)):
            said = refusal(lambda where=where: pinned_program([row], "tool", where))
            results.append(
                (
                    f"a pinned tool's program {what} is refused",
                    f"`{where / 'tool'}` is not the `tool` 1.2.3 that" in said
                    and "`cargo xtask doctor --install` puts it there" in said,
                )
            )
        unsummed: Row = {"name": "tool", "version": "1.2.3"}
        said = refusal(lambda: pinned_program([row, unsummed], "tool", installed))
        results.append(
            (
                "a pinned tool of which one row gives no sum of its program is refused",
                "a row of `tool` in `tools/xtask/tools.toml` gives no `program_sha256`" in said,
            )
        )
    return results
