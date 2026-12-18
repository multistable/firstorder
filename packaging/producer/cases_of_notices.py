# SPDX-License-Identifier: Apache-2.0
"""The cases of the notices, of the crates that they must name, and of the files kept for them."""

import hashlib
import subprocess
import tempfile
from pathlib import Path

from producer.files import write_bytes
from producer.notices import (
    TEMPLATE,
    WRITTEN_FROM,
    Kept,
    Notices,
    Run,
    crates_file,
    keep,
    kept_files,
    kept_records,
    listed,
    made_notices,
    named,
    policy,
    policy_gaps,
    read_notices,
    toolchain,
    unfit,
    unread,
    write_notices,
)
from producer.outcomes import Cases, command, refusal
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


def kept_cases() -> Cases:
    """The cases of the files kept for the notices: another project's own
    notice, carried whole, and read for the compiler that is pinned."""
    held = b"Another project's own notice.\n"
    record: Kept = {
        "file": "a-notice",
        "rust": "1.0.0",
        "source": "a place",
        "sha256": hashlib.sha256(held).hexdigest(),
    }
    results: Cases = [
        (
            "each file kept for the notices is the one that its record sums",
            refusal(lambda: kept_files(kept_records())) == "" and len(kept_records()) > 0,
        ),
        (
            "each kept file was read for the compiler that `rust-toolchain.toml` pins",
            unread(kept_records(), toolchain()) == [],
        ),
        (
            "the template names each kept file once, on a line of its own",
            all(
                TEMPLATE.read_text(encoding="utf-8").splitlines().count(f"<<< {kept['file']} >>>")
                == 1
                for kept in kept_records()
            ),
        ),
        (
            "a kept file that was read for another compiler is named",
            unread([record, {**record, "file": "another", "rust": "1.0.1"}], "1.0.1")
            == ["`a-notice` was read for Rust 1.0.0, and not for 1.0.1"],
        ),
    ]
    with tempfile.TemporaryDirectory() as folder:
        whole, other, empty = (Path(folder) / name for name in ("whole", "other", "empty"))
        write_bytes(whole / "a-notice", held)
        write_bytes(other / "a-notice", held + b"More.\n")
        empty.mkdir()
        results.append(
            (
                "a kept file of the bytes that its record sums is taken whole",
                kept_files([record], whole) == {"a-notice": held},
            )
        )
        for what, where in (("of other bytes", other), ("that is not there", empty)):
            said = refusal(lambda where=where: kept_files([record], where))
            results.append(
                (
                    f"a kept file {what} is refused",
                    f"`{where / 'a-notice'}` is not the file that `packaging/notices/linked.toml` "
                    "records, from a place" in said,
                )
            )
    return results


def stand_in_run(notices: Notices, fails: str = "", ran: list[str] | None = None) -> Run:
    """What runs cargo and cargo-about in the cases, on a machine with no
    network, whose lock may not change: `cargo fetch --locked` does nothing,
    `cargo tree` lists the crates that `notices` give its target, and
    `generate` writes the notices' text. Any other command fails, and so do
    one that could reach the network and the one whose second word is
    `fails`. Each command's second word is added to `ran`."""

    def run(line: list[str]) -> subprocess.CompletedProcess[str]:
        if ran is not None:
            ran.append(line[1])
        offline = "--frozen" in line or line[1:] == ["fetch", "--locked"]
        ended = 0 if offline and line[1] != fails else 1
        printed = ""
        if ended == 0 and line[1] == "tree":
            crates = notices.linked[line[line.index("--target") + 1]]
            printed = "".join(f"{' v'.join(crate.split())}\n" for crate in sorted(crates))
        elif ended == 0 and line[1] == "generate":
            Path(line[line.index("--output-file") + 1]).write_bytes(notices.text)
        elif line[1] != "fetch":
            ended = 1
        return subprocess.CompletedProcess(line, ended, printed, "it failed" if ended else "")

    return run


def made(release: Release, kept: dict[str, bytes], run: Run) -> Notices | str:
    """The notices as a stand-in's commands make them, or what they are
    refused with."""
    try:
        return made_notices(release, Path("cargo-about"), kept, run)
    except SystemExit as stop:
        return str(stop.code)


def making_cases(release: Release) -> Cases:
    """The cases of the notices as they are made: by cargo and cargo-about,
    each run by a stand-in, with a kept file in its place."""
    notices = stand_in_notices(release)
    kept = {"a-notice": b"Another project's own notice.\n"}
    names = b"<<< a-notice >>>\n"
    written = Notices(notices.text + names, notices.linked)
    whole = Notices(notices.text + kept["a-notice"], notices.linked)
    first, second = (platform["target"] for platform in release.platforms[:2])
    uneven = Notices(written.text, {**written.linked, first: written.linked[second] | {"tokio 1"}})
    results: Cases = [
        (
            "the notices are made of what cargo-about writes, with each kept file whole where "
            "the template names it, and of what cargo lists for each target, with no command "
            "after the locked fetch that could reach the network",
            made(release, kept, stand_in_run(written)) == whole,
        ),
        (
            "notices that cargo-about writes without a crate that cargo lists are refused",
            f"the notices are wrong: they do not name `tokio 1`, which the program of `{first}`"
            in str(made(release, kept, stand_in_run(uneven))),
        ),
        (
            "notices whose template names a kept file nowhere are refused",
            "holds the line `<<< a-notice >>>` 0 times"
            in str(made(release, kept, stand_in_run(notices))),
        ),
        (
            "notices whose template names a kept file twice are refused",
            "holds the line `<<< a-notice >>>` 2 times"
            in str(
                made(release, kept, stand_in_run(Notices(written.text + names, written.linked)))
            ),
        ),
    ]
    for word, name in (
        ("fetch", "cargo fetch"),
        ("tree", "cargo tree"),
        ("generate", "cargo-about generate"),
    ):
        said = str(made(release, kept, stand_in_run(written, word)))
        results.append(
            (
                f"a `{name}` that fails is refused in its words",
                f"`{name}` failed: it failed" in said,
            )
        )
    ran: list[str] = []
    with tempfile.TemporaryDirectory() as folder:
        tools, out = Path(folder) / "tools", Path(folder) / "out"
        write_bytes(tools / "cargo-about", b"another program", 0o755)
        said = refusal(lambda: write_notices(release, out, tools, stand_in_run(written, ran=ran)))
        results.append(
            (
                "a cargo-about of other bytes than the pinned is refused before it is run, "
                "and no notices are written",
                f"`{tools / 'cargo-about'}` is not the `cargo-about`" in said
                and ran == []
                and not out.exists(),
            )
        )
    return results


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
