# SPDX-License-Identifier: Apache-2.0
"""The container image, from the Linux wheels to the bytes that it is packed as.

Its build context is written from the program and the licence files of each
Linux wheel. `docker buildx` builds it twice, and each OCI layout that it writes is
held to hold those programs and files, and packed the same bytes on any machine;
the image is refused unless both builds pack alike.
"""

import gzip
import hashlib
import io
import json
import os
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time
from collections.abc import Callable
from pathlib import Path
from typing import NoReturn, TypedDict

from producer.files import write_bytes
from producer.notices import Notices
from producer.release import EPOCH_SECONDS, LICENCE_FILES, PROGRAM, ROOT, Platform, Release
from producer.wheels import places, wheel_problems
from producer.zips import read_zip

CONTAINERFILE = ROOT / "packaging" / "image" / "Containerfile"
# The architecture that an OCI platform names, for the processor that a Rust target names first.
ARCHITECTURES = {"x86_64": "amd64", "aarch64": "arm64"}
INDEX = "application/vnd.oci.image.index.v1+json"
MANIFEST = "application/vnd.oci.image.manifest.v1+json"
# Who the program runs as, and how it starts.
USER = "65532:65532"
ENTRYPOINT = [f"/{PROGRAM}"]
# Where the image holds the licence files.
DOCS = f"usr/share/doc/{PROGRAM}"

Held = dict[str, dict[str, bytes]]
"""For each architecture, the files that its image holds, by name: the program and
each licence file."""

Build = Callable[[Release, Path, Path], None]
"""What builds the image from a build context into an OCI layout, a folder."""


class Descriptor(TypedDict):
    """What names a blob: its digest and its size."""

    digest: str
    size: int


class Manifest(TypedDict):
    """What an image is made of: its configuration and its layers."""

    config: Descriptor
    layers: list[Descriptor]


def refuse(why: str) -> NoReturn:
    """Ends the run, and says why."""
    sys.exit(f"package.py: {why}.")


def linux(release: Release) -> list[tuple[Platform, str]]:
    """Each Linux platform of `release.toml`, with the architecture that an OCI
    platform names it by."""
    return [
        (platform, ARCHITECTURES[platform["target"].partition("-")[0]])
        for platform in release.platforms
        if "-linux-" in platform["target"]
    ]


def held(release: Release, wheels: Path, notices: Notices) -> Held:
    """The program and the licence files of each Linux platform's wheel in
    `wheels`, byte for byte, each wheel held first to its one list
    (`wheel_problems`) with the notices `notices`."""
    found: Held = {}
    script, _, licences = places(release)
    for platform, architecture in linux(release):
        path = wheels / release.wheel_name(platform)
        if not path.is_file():
            refuse(f"`{path}` is missing, and the image holds the program of each Linux wheel")
        problems = wheel_problems(path, release, platform, notices)
        if problems:
            refuse(f"the wheel `{path.name}` is wrong: " + "; ".join(problems))
        _, data, _ = read_zip(path.read_bytes())
        found[architecture] = {
            PROGRAM: data[script],
            **{name: data[f"{licences}/{name}"] for name in LICENCE_FILES},
        }
    return found


def build_context(holds: Held, out: Path) -> list[Path]:
    """Writes the build context into `out`: the Containerfile, and for each
    architecture its program as `firstorder-<architecture>` and its licence
    files under `licenses-<architecture>/`."""
    if out.exists():
        shutil.rmtree(out)
    written = [out / "Containerfile"]
    write_bytes(written[0], CONTAINERFILE.read_bytes())
    for architecture, files in holds.items():
        path = out / f"{PROGRAM}-{architecture}"
        write_bytes(path, files[PROGRAM], 0o555)
        written.append(path)
        for name in LICENCE_FILES:
            path = out / f"licenses-{architecture}" / name
            write_bytes(path, files[name])
            written.append(path)
    return written


def blob(layout: Path, descriptor: Descriptor) -> bytes:
    """The blob that `descriptor` names in `layout`, refused unless its bytes
    are the digest and the size that it states."""
    algorithm, _, digest = descriptor["digest"].partition(":")
    path = layout / "blobs" / algorithm / digest
    data = path.read_bytes() if path.is_file() else b""
    if (
        algorithm != "sha256"
        or hashlib.sha256(data).hexdigest() != digest
        or len(data) != descriptor["size"]
    ):
        refuse(
            f"the blob `{descriptor['digest']}` of `{layout}` "
            "is not the digest and size that its descriptor states"
        )
    return data


def file_in(layer: bytes, name: str) -> bytes | None:
    """The file `name` of a layer, gzipped or not, where it holds one, by that
    name or by `./` and that name."""
    data = gzip.decompress(layer) if layer[:2] == b"\x1f\x8b" else layer
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:") as tar:
        for member in tar.getmembers():
            if member.name.removeprefix("./") == name and member.isfile():
                found = tar.extractfile(member)
                return found.read() if found else None
    return None


def image_index(layout: Path) -> bytes:
    """The one image index that the layout's `index.json` names, and its bytes."""
    top = json.loads((layout / "index.json").read_bytes())
    named = top.get("manifests", [])
    if len(named) != 1 or named[0].get("mediaType") != INDEX:
        refuse(f"`{layout}/index.json` names {len(named)} manifests, and it names one image index")
    return blob(layout, named[0])


def checked(layout: Path, holds: Held) -> bytes:
    """Holds the layout to the image that is stated: one index of the
    architectures of `holds` alone, one image each, whose configuration runs
    the program as the user and from the entrypoint stated, one of whose layers
    holds at `/firstorder` that architecture's program, byte for byte, and one
    of whose layers holds each of its licence files under
    `/usr/share/doc/firstorder/`. Returns the index's bytes."""
    data = image_index(layout)
    platforms: dict[str, Manifest] = {}
    for descriptor in json.loads(data).get("manifests", []):
        platform = descriptor.get("platform", {})
        if descriptor.get("mediaType") != MANIFEST or platform.get("os") != "linux":
            refuse(f"the image index names `{descriptor.get('digest')}`, which is no Linux image")
        architecture = platform.get("architecture")
        if architecture in platforms:
            refuse(f"the image index names two images for {architecture}")
        platforms[architecture] = json.loads(blob(layout, descriptor))
    if sorted(platforms) != sorted(holds):
        refuse(
            f"the image index holds the platforms {sorted(platforms)}, "
            f"and it holds {sorted(holds)} alone"
        )
    for architecture, files in holds.items():
        manifest = platforms[architecture]
        config = json.loads(blob(layout, manifest["config"])).get("config", {})
        if config.get("User") != USER or config.get("Entrypoint") != ENTRYPOINT:
            refuse(
                f"the {architecture} image runs as `{config.get('User')}` "
                f"from `{config.get('Entrypoint')}`, and it runs as `{USER}` from `{ENTRYPOINT}`"
            )
        layers = [blob(layout, layer) for layer in manifest["layers"]]
        for name, wanted, at in [
            (PROGRAM, files[PROGRAM], PROGRAM),
            *((name, files[name], f"{DOCS}/{name}") for name in LICENCE_FILES),
        ]:
            found = [held for layer in layers if (held := file_in(layer, at)) is not None]
            if found != [wanted]:
                refuse(
                    f"the {architecture} image does not hold the `{name}` of its wheel "
                    f"at `/{at}`, once"
                )
    return data


def packed(layout: Path, holds: Held) -> tuple[bytes, bytes]:
    """Checks the layout `layout` (`checked`), and returns it as one tar, its
    entries sorted, each with a fixed time and no owner, and the image index's
    own bytes, whose SHA-256 is the image's digest."""
    index = checked(layout, holds)
    buffer = io.BytesIO()
    with tarfile.open(fileobj=buffer, mode="w", format=tarfile.PAX_FORMAT) as tar:
        for path in sorted(layout.rglob("*")):
            info = tarfile.TarInfo(path.relative_to(layout).as_posix())
            info.mtime, info.uname, info.gname = EPOCH_SECONDS, "", ""
            if path.is_dir():
                info.type, info.mode = tarfile.DIRTYPE, 0o755
                tar.addfile(info)
            else:
                data = path.read_bytes()
                info.size, info.mode = len(data), 0o644
                tar.addfile(info, io.BytesIO(data))
    return buffer.getvalue(), index


def committed() -> tuple[str, str]:
    """The commit of the checkout, and the time of it in seconds since the
    epoch, as git gives them."""
    line = ["git", "-C", str(ROOT), "log", "-1", "--format=%H %ct"]
    ran = subprocess.run(line, check=False, capture_output=True, text=True)
    if ran.returncode != 0:
        refuse(f"git does not give the checkout's commit: {ran.stderr.strip()}")
    commit, _, seconds = ran.stdout.strip().partition(" ")
    return commit, seconds


def buildx(release: Release, folder: Path, layout: Path) -> None:
    """Builds the image of the build context `folder` into the OCI layout
    `layout` with `docker buildx`, for each Linux platform, with no cache, on
    the base that `release.toml` pins, every time of what the build adds no
    later than the commit's (`SOURCE_DATE_EPOCH`, `rewrite-timestamp`), and
    labelled with the repository, the version and the commit."""
    commit, seconds = committed()
    platforms = ",".join(f"linux/{architecture}" for _, architecture in linux(release))
    line = [
        "docker",
        "buildx",
        "build",
        "--no-cache",
        "--platform",
        platforms,
        "--provenance=false",
        "--sbom=false",
        "--build-arg",
        f"BASE={release.image['base']}",
        "--build-arg",
        f"SOURCE={release.repository}",
        "--build-arg",
        f"VERSION={release.version}",
        "--build-arg",
        f"REVISION={commit}",
        "--file",
        str(folder / "Containerfile"),
        "--output",
        f"type=oci,tar=false,dest={layout},rewrite-timestamp=true",
        str(folder),
    ]
    environment = {**os.environ, "SOURCE_DATE_EPOCH": seconds}
    if subprocess.run(line, check=False, env=environment).returncode != 0:
        refuse("`docker buildx build` failed, as it says above, so no image is written")


def image(
    release: Release, wheels: Path, notices: Notices, out: Path, *, build: Build = buildx
) -> list[Path]:
    """The image of the Linux wheels in `wheels` (`held`), built twice, each
    build from a build context of its own whose files are a day later than the
    other's, so that nothing of the first is in the second and a file's own
    time left in the image is seen; refused unless both builds hold the
    wheels' programs and licence files (`checked`) and pack the same bytes.
    Writes into `out` the image as one tar, `firstorder-<version>-image.oci.tar`,
    and its index, `firstorder-<version>-image-index.json`, whose SHA-256 is
    the image's digest. `build` is `buildx`, but in the producer's own cases,
    which hand it a stand-in."""
    holds = held(release, wheels, notices)
    builds = []
    with tempfile.TemporaryDirectory() as folder:
        for day in (1, 2):
            written = build_context(holds, Path(folder) / f"build-context-{day}")
            later = time.time() + day * 86_400
            for path in written:
                os.utime(path, (later, later))
            layout = Path(folder) / f"layout-{day}"
            build(release, written[0].parent, layout)
            builds.append(packed(layout, holds))
    if builds[0] != builds[1]:
        refuse("two builds of the image differ, and an image is the same bytes from the same wheels")
    archive, index = out / release.image_archive(), out / release.image_index()
    write_bytes(archive, builds[0][0])
    write_bytes(index, builds[0][1])
    return [archive, index]
