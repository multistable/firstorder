# SPDX-License-Identifier: Apache-2.0
"""The cases of the notices, of the crates that they must name, and of the files kept for them."""

import contextlib
import hashlib
import io
import re
import subprocess
import tempfile
from pathlib import Path

from producer.cases.outcomes import Cases, refusal
from producer.cases.planted import stand_in_notices
from producer.cases.stand_ins import stand_in_run
from producer.files import write_bytes
from producer.notices import (
    PACKAGES,
    TEMPLATE,
    Kept,
    Notices,
    Run,
    font_licences,
    kept_files,
    kept_records,
    library_record,
    listed,
    made_notices,
    named,
    policy,
    policy_gaps,
    read_notices,
    toolchain,
    toolchain_library,
    unfit,
    unplaced,
    unread,
    write_notices,
)
from producer.release import PROGRAM, Release

# A value that a template writes escaped for HTML, as Handlebars writes one in two
# braces: the notices are text, so each value is written as it is, in three.
ESCAPED = re.compile(r"(?<!\{)\{\{(?![{#/!])[^}]*\}\}(?!\})")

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
            (
                "cargo-about is configured with the licences of `deny.toml` and the targets of "
                "`release.toml`"
            ),
            policy_gaps(*policy(release)) == [],
        ),
        (
            (
                "a configuration of cargo-about that accepts another licence than `deny.toml` "
                "allows is named"
            ),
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
            (
                "each kept file, and the standard library's account, was read for the compiler "
                "that `rust-toolchain.toml` pins"
            ),
            unread([*kept_records(), library_record()], toolchain()) == [],
        ),
        (
            (
                "the template names each kept file, the list of the pages' packages and the "
                "licence of each of their three fonts once, on a line of its own, and no other file"
            ),
            sorted(unplaced(TEMPLATE.read_bytes()))
            == sorted([*(kept["file"] for kept in kept_records()), PACKAGES, *font_licences()])
            and len(font_licences()) == 3,
        ),
        (
            "the template writes each value as it is, in three braces, and none escaped for HTML",
            ESCAPED.findall(TEMPLATE.read_text()) == []
            and ESCAPED.findall("{{name}} ({{{id}}}) {{#each used_by}}{{/each}}") == ["{{name}}"],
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
    return results + library_cases()


def at_sysroot(folder: Path) -> Run:
    """What runs rustc in the cases: asked for its toolchain's root, it
    prints `folder`; asked for anything else, it fails."""

    def run(line: list[str]) -> subprocess.CompletedProcess[str]:
        asked = line == ["rustc", "--print", "sysroot"]
        return subprocess.CompletedProcess(line, 0 if asked else 1, f"{folder}\n", "")

    return run


def library_cases() -> Cases:
    """The cases of the standard library's account, read from the pinned
    toolchain: taken whole where its record sums it, and refused, with the
    move that clears it, where it is not there or not those bytes."""
    held = b"<p>The standard library's own account.</p>\n"
    record: Kept = {
        "file": "COPYRIGHT-library.html",
        "rust": "1.0.0",
        "component": "rustc",
        "path": "share/doc/rust/COPYRIGHT-library.html",
        "sha256": hashlib.sha256(held).hexdigest(),
    }
    results: Cases = []
    with tempfile.TemporaryDirectory() as folder:
        whole, changed, bare = (Path(folder) / name for name in ("whole", "changed", "bare"))
        write_bytes(whole / record["path"], held)
        write_bytes(changed / record["path"], held.replace(b"own", b"owN"))
        bare.mkdir()
        results.append(
            (
                (
                    "the standard library's account in the pinned toolchain, of the bytes that its "
                    "record sums, is read whole for the wheel"
                ),
                toolchain_library(record, at_sysroot(whole)) == held,
            )
        )
        said = refusal(lambda: toolchain_library(record, at_sysroot(changed)))
        results.append(
            (
                (
                    "the standard library's account in the toolchain, with one byte changed, is "
                    "refused before a wheel is packed"
                ),
                f"`{changed / record['path']}` is not the file that "
                "`packaging/notices/linked.toml` records for Rust 1.0.0" in said,
            )
        )
        said = refusal(lambda: toolchain_library(record, at_sysroot(bare)))
        results.append(
            (
                (
                    "a toolchain that does not hold the standard library's account is refused, "
                    "with the path it was looked for at, the pinned toolchain and the move that "
                    "installs it"
                ),
                f"`{bare / record['path']}` is not there" in said
                and f"Rust {toolchain()}" in said
                and "`rustup toolchain install` at the repository's root" in said,
            )
        )
    return results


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
            (
                "the notices are made of what cargo-about writes, with each kept file whole where "
                "the template names it, and of what cargo lists for each target, with no command "
                "after the locked fetch that could reach the network"
            ),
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
        (
            (
                "notices whose template names a file that no record keeps are refused, and the "
                "line that names it is not left in them"
            ),
            "holds the line `<<< another >>>`, and `packaging/notices/linked.toml` records no "
            "kept file of that name"
            in str(
                made(
                    release,
                    kept,
                    stand_in_run(Notices(written.text + b"<<< another >>>\n", written.linked)),
                )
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
    return results


def writing_cases(release: Release) -> Cases:
    """The cases of the notices as the command writes them into a folder: by
    the cargo-about that is pinned, here a stand-in pinned by its own sum,
    with each file that `linked.toml` records, as its record sums it, and with
    the notices of the app's pages, whose built files a stand-in is too."""
    notices = stand_in_notices(release)
    records = kept_records()
    packages = b"# Licenses\n\n## a-package - 1.0.0 (MIT)\n"
    places = [*(record["file"] for record in records), PACKAGES, *font_licences()]
    names = "".join(f"<<< {place} >>>\n" for place in places)
    written = Notices(notices.text + names.encode(), notices.linked)
    program = b"another program"
    pins = [
        {
            "name": "cargo-about",
            "version": "1.0.0",
            "program_sha256": hashlib.sha256(program).hexdigest(),
        }
    ]
    ran: list[str] = []
    run = stand_in_run(written, ran=ran)
    with tempfile.TemporaryDirectory() as folder:
        tools, out, other, bundle = (
            Path(folder) / name for name in ("tools", "out", "other", "bundle")
        )
        write_bytes(tools / "cargo-about", program, 0o755)
        write_bytes(other / records[0]["file"], b"Another notice.\n")
        unpinned = refusal(lambda: write_notices(release, out, tools=tools, run=run))
        changed = refusal(
            lambda: write_notices(release, out, tools=tools, run=run, pins=pins, kept=other)
        )
        unbuilt = refusal(
            lambda: write_notices(release, out, tools=tools, run=run, pins=pins, bundle=bundle)
        )
        results: Cases = [
            (
                (
                    "a cargo-about of other bytes than the pinned is refused before it is run, "
                    "and no notices are written"
                ),
                f"`{tools / 'cargo-about'}` is not the `cargo-about`" in unpinned
                and ran == []
                and not out.exists(),
            ),
            (
                (
                    "a kept file of other bytes than its record sums is refused before a command "
                    "is run, and no notices are written"
                ),
                f"`{other / records[0]['file']}` is not the file that" in changed
                and ran == []
                and not out.exists(),
            ),
            (
                (
                    "notices written where the app's pages are not built are refused before a "
                    "command is run, with the two commands that build the pages, and none are "
                    "written"
                ),
                f"`{bundle / PACKAGES}` is not there" in unbuilt
                and "`pnpm --dir ui install --frozen-lockfile`, then "
                "`pnpm --dir ui --recursive run build`"
                in unbuilt
                and ran == []
                and not out.exists(),
            ),
        ]
        write_bytes(bundle / PACKAGES, packages)
        with contextlib.redirect_stdout(io.StringIO()):
            said = refusal(
                lambda: write_notices(release, out, tools=tools, run=run, pins=pins, bundle=bundle)
            )
        kept = kept_files(records) | {PACKAGES: packages} | font_licences()
        got = read_notices(out, release) if said == "" else notices
        results.append(
            (
                (
                    "the notices are written into their folder by the pinned cargo-about, with "
                    "each file that `linked.toml` records, the list of the pages' packages and "
                    "the licence of each of their fonts whole in them, once"
                ),
                len(kept) == len(places)
                and got.linked == notices.linked
                and got.text.startswith(notices.text)
                and all(got.text.count(held) == 1 for held in kept.values())
                and unplaced(got.text) == [],
            )
        )
    return results
