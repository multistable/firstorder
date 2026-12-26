# SPDX-License-Identifier: Apache-2.0
"""The image's own cases, which need no container.

A stand-in builds the image by hand from the build context that the producer
writes, as `docker buildx` lays one out. The build context holds each Linux
wheel's program and licence files; an image whose two builds agree is written,
and its index is the blob that its layout names; one whose builds differ, or
whose layout holds another program, the program by another name, another
platform, two images for one, no notices, or runs as another user or from
another entrypoint, is refused; and so are a missing wheel and a wrong one. The
tar that a layout is packed as names no owner, and no file's own time.
"""

import hashlib
import io
import json
import os
import re
import subprocess
import tarfile
import tempfile
import time
from pathlib import Path
from unittest import mock

from producer.binaries import stand_in_binary
from producer.cases.merges import commit
from producer.cases.outcomes import Cases, refusal
from producer.cases.planted import laid_out, other, recorded, stand_in_notices
from producer.files import write_bytes, write_zip
from producer.image import (
    DOCS,
    ENTRYPOINT,
    INDEX,
    MANIFEST,
    USER,
    Build,
    build_context,
    committed,
    held,
    image,
    linux,
    packed,
)
from producer.merges import alone, git
from producer.notices import Notices
from producer.release import EPOCH_SECONDS, LICENCE_FILES, NOTICES, PROGRAM, Release, licence_files


def layer(files: list[tuple[str, bytes]]) -> bytes:
    """A layer of `files`, as a build writes one, unpacked."""
    buffer = io.BytesIO()
    with tarfile.open(fileobj=buffer, mode="w", format=tarfile.PAX_FORMAT) as tar:
        for name, data in files:
            info = tarfile.TarInfo(name)
            info.size, info.mode = len(data), 0o555
            tar.addfile(info, io.BytesIO(data))
    return buffer.getvalue()


def stored(
    layout: Path, data: bytes, media: str, platform: dict[str, str] | None = None
) -> dict[str, object]:
    """Writes `data` as a blob of `layout`, and returns its descriptor."""
    digest = hashlib.sha256(data).hexdigest()
    write_bytes(layout / "blobs" / "sha256" / digest, data)
    descriptor: dict[str, object] = {
        "mediaType": media,
        "digest": f"sha256:{digest}",
        "size": len(data),
    }
    if platform is not None:
        descriptor["platform"] = platform
    return descriptor


def stand_in(  # noqa: PLR0913 -- a keyword for each fault that a case plants
    runs: dict[str, object] | None = None,
    *,
    again: bool = False,
    more: str = "",
    lacks: str = "",
    program: bytes = b"",
    at: str = PROGRAM,
    differ: bool = False,
    built: list[float] | None = None,
) -> Build:
    """A build that lays the image out by hand from its build context, as
    `docker buildx` does: an index of one image for each architecture of it,
    each on a base layer and a layer that holds its program at `/firstorder`
    and its licence files under `/usr/share/doc/firstorder/`, run as the image
    states. Each fault is planted where it is asked: `runs`, another user or
    entrypoint; `again`, the first image named twice; `more`, an image of one
    more architecture; `lacks`, a licence file left out; `program`, other bytes
    for the program; `at`, another name for the program in its layer;
    `differ`, a second build whose base is a byte off. The
    time of each build context's Containerfile that it is handed is added to
    `built`."""
    calls: list[Path] = []

    def build(_: Release, folder: Path, layout: Path) -> None:
        calls.append(folder)
        if built is not None:
            built.append((folder / "Containerfile").stat().st_mtime)
        base = stored(
            layout,
            layer([("etc/passwd", b"nonroot:x:65532:65532::/home/nonroot:/sbin/nologin\n")])
            + (b"\0" if differ and len(calls) > 1 else b""),
            "application/vnd.oci.image.layer.v1.tar",
        )
        architectures = sorted(
            path.name.removeprefix(f"{PROGRAM}-") for path in folder.glob(f"{PROGRAM}-*")
        )
        manifests = []
        for architecture in [*architectures, *([more] if more else [])]:
            own = folder / f"{PROGRAM}-{architecture}"
            files = [(at, program or (own.read_bytes() if own.exists() else b"\x7fELF"))]
            files += [
                (f"{DOCS}/{name}", (folder / f"licenses-{architecture}" / name).read_bytes())
                for name in LICENCE_FILES
                if name != lacks and (folder / f"licenses-{architecture}" / name).exists()
            ]
            config = {
                "architecture": architecture,
                "os": "linux",
                "config": {"User": USER, "Entrypoint": ENTRYPOINT, **(runs or {})},
            }
            manifest = {
                "schemaVersion": 2,
                "mediaType": MANIFEST,
                "config": stored(
                    layout, json.dumps(config).encode(), "application/vnd.oci.image.config.v1+json"
                ),
                "layers": [
                    base,
                    stored(layout, layer(files), "application/vnd.oci.image.layer.v1.tar"),
                ],
            }
            manifests.append(
                stored(
                    layout,
                    json.dumps(manifest).encode(),
                    MANIFEST,
                    {"architecture": architecture, "os": "linux"},
                )
            )
        manifests += manifests[:1] if again else []
        index = stored(
            layout,
            json.dumps({"schemaVersion": 2, "mediaType": INDEX, "manifests": manifests}).encode(),
            INDEX,
        )
        (layout / "index.json").write_text(json.dumps({"schemaVersion": 2, "manifests": [index]}))
        (layout / "oci-layout").write_text('{"imageLayoutVersion":"1.0.0"}')

    return build


def wheels(
    release: Release, folder: Path, notices: Notices, *, wrong: str = ""
) -> dict[str, bytes]:
    """Writes into `folder` a good wheel of each Linux platform, as hatchling
    lays one out, of the program that the build of its target writes, but the
    wheel of `wrong`, whose `METADATA` is a byte longer. Returns each
    architecture's program."""
    programs = {}
    for platform, architecture in linux(release):
        program = stand_in_binary(platform["target"])
        files = recorded(release, laid_out(release, platform, program, notices))
        if platform["target"] == wrong:
            files = other("/METADATA", lambda held: held + b"\n")(files)
        write_zip(folder / release.wheel_name(platform), files)
        programs[architecture] = program
    return programs


def image_cases(release: Release) -> Cases:
    """The image's cases, each a name and whether it passed."""
    notices = stand_in_notices(release)
    results: Cases = [
        (
            "the image's base and its BuildKit are each named by a digest, and buildx by a version",
            all(
                re.fullmatch(r"[^@\s]+@sha256:[0-9a-f]{64}", release.image[name])
                for name in ("base", "buildkit")
            )
            and re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", release.image["buildx"]) is not None,
        ),
        (
            "the image is of each Linux platform of `release.toml`, and of no other",
            [architecture for _, architecture in linux(release)] == ["arm64", "amd64"],
        ),
    ]
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        programs = wheels(release, root / "wheels", notices)
        holds = held(release, root / "wheels", notices)
        written = {
            path.relative_to(root / "context").as_posix(): path.read_bytes()
            for path in build_context(holds, root / "context")
        }
        licences = dict(licence_files(notices.text, notices.library))
        results.append(
            (
                "the image's build context holds each Linux wheel's program and licence files",
                all(written[f"{PROGRAM}-{a}"] == p for a, p in programs.items())
                and all(
                    written[f"licenses-{a}/{n}"] == licences[n]
                    for a in programs
                    for n in LICENCE_FILES
                ),
            )
        )
        built: list[float] = []
        made = image(release, root / "wheels", notices, root / "made", build=stand_in(built=built))
        index = made[1].read_bytes()
        with tarfile.open(made[0]) as archive:
            names = archive.getnames()
        results.append(
            (
                "an image whose two builds are the same bytes is written, built twice",
                len(built) == 2
                and [path.name for path in made] == [release.image_archive(), release.image_index()]
                and f"blobs/sha256/{hashlib.sha256(index).hexdigest()}" in names,
            )
        )
        results.append(
            (
                "the two builds' build contexts are a day apart by their files' time",
                len(built) == 2 and abs(built[1] - built[0] - 86_400) < 60,
            )
        )
        results.extend(refusals(release, root, notices, programs))
    return results


def refusals(release: Release, root: Path, notices: Notices, programs: dict[str, bytes]) -> Cases:
    """The cases of an image that is refused, each for its one fault."""
    made = root / "wheels"

    def says(build: Build, words: str, at: Path = made) -> bool:
        return words in refusal(lambda: image(release, at, notices, root / "refused", build=build))

    wrong = root / "wrong"
    wheels(release, wrong, notices, wrong=linux(release)[0][0]["target"])
    entries = packed_entries(release, root)
    missing = root / "missing"
    missing.mkdir()
    return [
        (
            "an image whose two builds differ is refused",
            says(stand_in(differ=True), "two builds of the image differ"),
        ),
        (
            "an image whose program is not its wheel's is refused",
            says(stand_in(program=b"\x7fELF built elsewhere"), f"does not hold the `{PROGRAM}`"),
        ),
        (
            "an image of a platform beyond the wheels' is refused",
            says(stand_in(more="riscv64"), "the image index holds the platforms"),
        ),
        (
            (
                "an image whose layer names its program `.firstorder` or `../firstorder`, "
                "and not `firstorder`, is refused"
            ),
            all(
                says(stand_in(at=at), f"does not hold the `{PROGRAM}`")
                for at in (f".{PROGRAM}", f"../{PROGRAM}")
            ),
        ),
        (
            "an image whose layer names its program `./firstorder` is written",
            refusal(
                lambda: image(
                    release, made, notices, root / "dotted", build=stand_in(at=f"./{PROGRAM}")
                )
            )
            == "",
        ),
        (
            "an image that lacks the notices is refused",
            says(stand_in(lacks=NOTICES), f"does not hold the `{NOTICES}`"),
        ),
        (
            "an image that names two images for one platform is refused",
            says(stand_in(again=True), "two images for"),
        ),
        (
            "an image that runs as another user than 65532 is refused",
            says(stand_in({"User": "0:0"}), "runs as `0:0`"),
        ),
        (
            "an image that starts from another entrypoint than `/firstorder` is refused",
            says(stand_in({"Entrypoint": ["/bin/sh"]}), "from `['/bin/sh']`"),
        ),
        (
            "an image of a wheel that is missing is refused before it is built",
            says(stand_in(), "is missing", missing),
        ),
        (
            "an image of a wheel that is wrong is refused before it is built",
            says(stand_in(), "is wrong", wrong),
        ),
        (
            "an image is packed the same bytes twice, a day apart by the clock",
            packed_alike(release, root, programs),
        ),
        (
            "an image is packed with no owner's ids: each entry's user and group are 0",
            bool(entries) and all(entry.uid == 0 and entry.gid == 0 for entry in entries),
        ),
        (
            "an image is packed with no owner's names: each entry's user and group are unnamed",
            bool(entries) and all(entry.uname == "" and entry.gname == "" for entry in entries),
        ),
        (
            "an image is packed with each entry at the one fixed time, and none at its file's",
            bool(entries) and all(entry.mtime == EPOCH_SECONDS for entry in entries),
        ),
    ]


def packed_alike(release: Release, root: Path, programs: dict[str, bytes]) -> bool:
    """Whether a layout is packed the same bytes twice, the second with the
    clock a day on: a packer that stamped the time that it runs would differ."""
    notices = stand_in_notices(release)
    holds = held(release, root / "wheels", notices)
    folder = root / "alike"
    build_context(holds, folder / "context")
    stand_in()(release, folder / "context", folder / "layout")
    first = packed(folder / "layout", holds)
    later = time.time() + 86_400
    with (
        mock.patch("time.time", return_value=later),
        mock.patch("time.time_ns", return_value=int(later * 1e9)),
    ):
        second = packed(folder / "layout", holds)
    return first == second and set(programs) == set(holds)


def packed_entries(release: Release, root: Path) -> list[tarfile.TarInfo]:
    """The entries of the tar that a layout is packed as, once each file and
    folder of the layout is given a time of its own, two days on, and is owned
    by whoever runs the cases: what each entry says of its owner and its time."""
    notices = stand_in_notices(release)
    holds = held(release, root / "wheels", notices)
    folder = root / "owned"
    build_context(holds, folder / "context")
    stand_in()(release, folder / "context", folder / "layout")
    later = time.time() + 2 * 86_400
    for path in (folder / "layout").rglob("*"):
        os.utime(path, (later, later))
    archive, _ = packed(folder / "layout", holds)
    with tarfile.open(fileobj=io.BytesIO(archive), mode="r:") as tar:
        return tar.getmembers()


def label_case() -> Cases:
    """The image is labelled with the commit of its own checkout, though the
    environment names another repository, as a hook's `GIT_DIR` does."""
    with tempfile.TemporaryDirectory() as folder:
        ours, theirs = Path(folder) / "ours", Path(folder) / "theirs"
        heads = []
        for root, text in ((ours, "ours\n"), (theirs, "theirs\n")):
            root.mkdir()
            subprocess.run(
                ["git", "init", "--quiet", "-b", "main", str(root)], check=True, env=alone()
            )
            commit(root, {"README.md": text}, "a page")
            heads.append(git(root, "rev-parse", "HEAD").strip())
        with mock.patch.dict(os.environ, {"GIT_DIR": str(theirs / ".git")}):
            label, _ = committed(ours)
    return [
        (
            (
                "the image is labelled with its checkout's commit, though a hook's `GIT_DIR` names "
                "another repository"
            ),
            heads[0] != heads[1] and label == heads[0],
        )
    ]
