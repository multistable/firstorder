# SPDX-License-Identifier: Apache-2.0
"""The Helm charts, each packed as the chart of one merge.

In the tree a chart is version 0.0.0, and names its image by a digest of zeros,
which names none. Packed here, a copy of it takes the merge's version and the
digest of the image that the same run built, each written over its placeholder,
and the tree is left as it was. The pinned helm packs the copy. helm writes the
time of each file into the package, so every file of the copy has one fixed
time, and the same chart is packed as the same bytes each time.
"""

import os
import re
import shutil
import subprocess
import tempfile
from collections.abc import Callable
from pathlib import Path

from producer.pins import INSTALLED, pinned_program, pinned_tools
from producer.release import EPOCH_SECONDS, refuse

# An image by its digest, `<registry and path>@sha256:<64 hex>`.
IMAGE = re.compile(r"([a-z0-9][a-z0-9./_-]*)@(sha256:[0-9a-f]{64})")
# The digest that a chart names in the tree, which no image has.
NO_IMAGE = "sha256:" + "0" * 64
# The version of a chart in the tree, which names no build.
NO_BUILD = "0.0.0"

Pack = Callable[[Path, Path], None]
"""What packs a chart, a folder, into another folder, as `<name>-<version>.tgz`."""


def helm(chart: Path, out: Path) -> None:
    """Packs the chart at `chart` into `out` with the pinned helm, which is
    given an empty home and nothing else of the environment, so that no
    setting and no plugin of a person's machine changes what it packs."""
    program = pinned_program(pinned_tools(), "helm", INSTALLED)
    with tempfile.TemporaryDirectory() as home:
        line = [str(program), "package", str(chart), "--destination", str(out)]
        ran = subprocess.run(line, check=False, capture_output=True, text=True, env={"HOME": home})
    if ran.returncode != 0:
        refuse(f"`helm package` failed on the chart `{chart.name}`: {ran.stderr.strip()}")


def image_lines(repository: str, digest: str) -> str:
    """The lines of a chart's `values.yaml` that name its image."""
    return f'image:\n  repository: {repository}\n  digest: "{digest}"'


def written_over(path: Path, placeholder: str, text: str) -> str:
    """The file at `path` with `text` in place of the whole lines
    `placeholder`. Refused unless the file holds those lines, together and
    once: a placeholder that moved would be packed as it is. Refused too where
    the file gives the placeholder's key again, in other words, or holds more
    under it: helm takes the last of two equal keys, and says nothing."""
    held = path.read_text(encoding="utf-8") if path.is_file() else ""
    lines = re.compile(f"^{re.escape(placeholder)}$", re.MULTILINE)
    found = len(lines.findall(held))
    if found != 1:
        wanted = ", ".join(f"`{line.strip()}`" for line in placeholder.splitlines())
        refuse(
            f"`{path}` holds its placeholder {found} times, and the packaging writes over one that "
            f"stands there once, as these whole lines together: {wanted}. No chart is packed"
        )
    key = placeholder.partition(":")[0]
    given = len(re.findall(rf"^[\"']?{key}[\"']? *:", held, re.MULTILINE))
    if given != 1:
        refuse(
            f"`{path}` gives `{key}` {given} times at its top level, and helm takes the last of "
            "them, whatever the packaging writes over. No chart is packed"
        )
    # Past blank lines and comments, a line that is indented is still of the key.
    if re.match(r"(?:[ \t]*(?:#.*)?\n)*[ \t]+[^\s#]", lines.split(held)[1]):
        refuse(
            f"`{path}` holds more under `{key}` than its placeholder, and helm would take what is "
            "given again there, whatever the packaging writes over. No chart is packed"
        )
    return lines.sub(lambda _: text, held)


def charts(
    version: str, image: str, folders: list[Path], out: Path, *, pack: Pack = helm
) -> list[Path]:
    """Packs a copy of each chart of `folders` into `out`, as
    `<name>-<version>.tgz`, with `version` as its version and `image`, by its
    digest, as its image. Refused where `image` names none by a digest, and
    where a chart does not hold its two placeholders, gives its version or its
    image twice, or names in the tree another repository of images than
    `image`'s. `pack` is the pinned helm, but in the producer's own cases,
    which hand it a stand-in."""
    named = IMAGE.fullmatch(image)
    if named is None or named[2] == NO_IMAGE:
        refuse(f"`{image}` names no image by its digest, as `<repository>@sha256:<64 hex>` does")
    repository, digest = named.groups()
    out.mkdir(parents=True, exist_ok=True)
    packages = []
    with tempfile.TemporaryDirectory() as scratch:
        for folder in folders:
            written = {
                "Chart.yaml": written_over(
                    folder / "Chart.yaml", f"version: {NO_BUILD}", f"version: {version}"
                ),
                "values.yaml": written_over(
                    folder / "values.yaml",
                    image_lines(repository, NO_IMAGE),
                    image_lines(repository, digest),
                ),
            }
            copy = Path(scratch) / folder.name
            shutil.copytree(folder, copy)
            for name, text in written.items():
                (copy / name).write_text(text, encoding="utf-8")
            for path in copy.rglob("*"):
                os.utime(path, (EPOCH_SECONDS, EPOCH_SECONDS))
            pack(copy, out)
            package = out / f"{folder.name}-{version}.tgz"
            if not package.is_file():
                refuse(
                    f"the chart `{folder}` was packed, and not as `{package.name}`: its "
                    "`Chart.yaml` names it otherwise than its folder"
                )
            packages.append(package)
    return packages
