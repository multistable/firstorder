# SPDX-License-Identifier: Apache-2.0
"""The cases of the notices, of the crates that they must name, and of a pinned tool."""

import hashlib
import subprocess
import tempfile
from pathlib import Path

from producer.files import write_bytes
from producer.notices import (
    Notices,
    Run,
    crates_file,
    keep,
    listed,
    made_notices,
    named,
    policy,
    policy_gaps,
    read_notices,
    unfit,
)
from producer.outcomes import Cases, command, refusal
from producer.pins import Row, pin, pinned_program, pinned_tools
from producer.planted import stand_in_notices
from producer.release import PROGRAM, Release

# What `cargo tree` prints for a program: itself by its path, a crate, a
# procedural macro, and a crate that it listed above.
TREE = """\
firstorder v0.1.0 (/a path/to it)
serde v1.0.0
serde_derive v1.0.0 (proc-macro)

serde v1.0.0 (*)
"""


def notice_cases(release: Release) -> Cases:
    """The cases of what notices name, of what cargo lists, and of the one
    held against the other."""
    notices = stand_in_notices(release)
    linked = notices.linked
    target = release.platforms[0]["target"]
    program = f"{PROGRAM} {release.version}"
    below = notices.text + b"\n- tokio 1.0.0\n"
    wider = {**linked, target: linked[target] | {"tokio 1.0.0"}}
    narrower = {name: frozenset([program]) for name in linked}
    return [
        (
            "notices name each crate that stands below a line `Used by:`, and no other line",
            named(below) == frozenset([program, "serde 1.0.0"]),
        ),
        (
            "cargo's listing is read as each crate once, at its version",
            listed(TREE) == frozenset(["firstorder 0.1.0", "serde 1.0.0", "serde_derive 1.0.0"]),
        ),
        (
            "a line of cargo's listing in another form is refused",
            "in a form that is not read here: `serde`" in refusal(lambda: listed("serde\n")),
        ),
        ("notices that name exactly what is linked are held", unfit(notices.text, linked) == []),
        (
            "notices that do not name a crate that one platform's program links are refused",
            unfit(notices.text, wider)
            == [f"they do not name `tokio 1.0.0`, which the program of `{target}` links"],
        ),
        (
            "notices that name a crate that no platform's program links are refused",
            unfit(notices.text, narrower)
            == ["they name `serde 1.0.0`, which the program of no platform links"],
        ),
        (
            "cargo-about is configured with the licences of `deny.toml` and the targets of "
            "`release.toml`",
            policy_gaps(*policy(release)) == [],
        ),
        (
            "a configuration of cargo-about that accepts another licence than `deny.toml` "
            "allows is named",
            policy_gaps({"accepted": ["MIT", "ISC"], "targets": [target]}, ["MIT"], [target])
            == ["`accepted` is not `allow` of `deny.toml`"],
        ),
        (
            "a configuration of cargo-about for other targets than `release.toml` names is named",
            policy_gaps({"accepted": ["MIT"], "targets": []}, ["MIT"], [target])
            == ["`targets` are not the targets of `packaging/release.toml`"],
        ),
    ]


def stand_in_run(notices: Notices, fails: str = "") -> Run:
    """What runs cargo and cargo-about in the cases, on a machine with no
    network: `cargo fetch` does nothing, `cargo tree` lists the crates that
    `notices` give its target, and `generate` writes the notices' text. Any
    other command, and one that could reach the network, fails, and so does
    the one whose second word is `fails`."""

    def run(line: list[str]) -> subprocess.CompletedProcess[str]:
        ended = 0
        printed = ""
        if line[1] == fails or (line[1] != "fetch" and "--frozen" not in line):
            ended = 1
        elif line[1] == "tree":
            crates = notices.linked[line[line.index("--target") + 1]]
            printed = "".join(f"{' v'.join(crate.split())}\n" for crate in sorted(crates))
        elif line[1] == "generate":
            Path(line[line.index("--output-file") + 1]).write_bytes(notices.text)
        elif line[1] != "fetch":
            ended = 1
        return subprocess.CompletedProcess(line, ended, printed, "it failed" if ended else "")

    return run


def making_cases(release: Release) -> Cases:
    """The cases of the notices as they are made: by cargo and cargo-about,
    each run by a stand-in."""
    notices = stand_in_notices(release)
    first, second = (platform["target"] for platform in release.platforms[:2])
    uneven = Notices(
        notices.text, {**notices.linked, first: notices.linked[second] | {"tokio 1.0.0"}}
    )
    about = Path("cargo-about")
    results: Cases = [
        (
            "the notices are made of what cargo-about writes and of what cargo lists for each "
            "target, with no command after the fetch that could reach the network",
            made_notices(release, about, stand_in_run(notices)) == notices,
        ),
        (
            "notices that cargo-about writes without a crate that cargo lists are refused",
            f"the notices are wrong: they do not name `tokio 1.0.0`, which the program of `{first}`"
            in refusal(lambda: made_notices(release, about, stand_in_run(uneven))),
        ),
    ]
    for word, name in (
        ("fetch", "cargo fetch"),
        ("tree", "cargo tree"),
        ("generate", "cargo-about generate"),
    ):
        said = refusal(lambda word=word: made_notices(release, about, stand_in_run(notices, word)))
        results.append(
            (
                f"a `{name}` that fails is refused in its words",
                f"`{name}` failed: it failed" in said,
            )
        )
    return results


def folder_cases(release: Release) -> Cases:
    """The cases of the folder that holds the notices and each platform's
    crates, as a wheel is packed with it and checked against it."""
    notices = stand_in_notices(release)
    first = release.platforms[0]["target"]
    results: Cases = []
    with tempfile.TemporaryDirectory() as folder:
        whole, partial, stale = (Path(folder) / name for name in ("whole", "partial", "stale"))
        for held in (whole, partial, stale):
            keep(notices, held)
        (partial / crates_file(first)).unlink()
        write_bytes(stale / crates_file(first), b"firstorder 0.0.0\nserde 1.0.0\n")
        results.append(
            (
                "the folder of the notices is read as the notices and each platform's crates",
                read_notices(whole, release) == notices,
            )
        )
        results.append(
            (
                "a folder that lacks the crates of a platform is refused",
                f"each platform's crates (`{partial / crates_file(first)}`)"
                in refusal(lambda: read_notices(partial, release)),
            )
        )
        results.append(
            (
                "a folder whose crates are those of another version of the program is refused",
                f"does not list `{PROGRAM} {release.version}`"
                in refusal(lambda: read_notices(stale, release)),
            )
        )
        ran = command("check-wheel", "--notices", str(partial), str(Path(folder) / "a.whl"))
        results.append(
            (
                "`check-wheel` refuses a folder of notices that lacks a platform's crates",
                ran.returncode == 1 and "`package.py notices --out" in ran.stderr,
            )
        )
    return results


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
    return results
