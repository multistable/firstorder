# SPDX-License-Identifier: Apache-2.0
"""The Helm charts, each packed as the chart of one merge.

In the tree a chart is version 0.0.0, and names its image by a digest of zeros,
which names none. Packed here, a copy of it takes the merge's version and the
digest of the image that the same run built, each written over its placeholder,
and the tree is left as it was. The copy takes the repository's own two licence
files as well, and its page takes each link as a whole address at the merge's
commit, since nothing of the tree stands beside a package. The pinned helm packs
the copy. helm writes the time of each file into the package, so every file of
the copy has one fixed time, and the same chart at the same commit is packed as
the same bytes each time.
"""

import os
import re
import shutil
import subprocess
import tempfile
from collections.abc import Callable
from pathlib import Path
from typing import NamedTuple

from producer.pins import INSTALLED, pinned_program, pinned_tools
from producer.release import EPOCH_SECONDS, LICENCE_FILES, refuse

# An image by its digest, `<registry and path>@sha256:<64 hex>`.
IMAGE = re.compile(r"([a-z0-9][a-z0-9./_-]*)@(sha256:[0-9a-f]{64})")
# The digest that a chart names in the tree, which no image has.
NO_IMAGE = "sha256:" + "0" * 64
# The version of a chart in the tree, which names no build.
NO_BUILD = "0.0.0"
# A link of a page: what opens it, where it stands or on the line that gives it
# a name, and where it leads.
LINK = re.compile(r"(\]\(|^\[[^\]]+\]: *)([^)\s]+)", re.MULTILINE)
# What a whole address opens with.
SCHEME = re.compile(r"[a-z][a-z0-9+.-]*:")

Pack = Callable[[Path, Path], None]
"""What packs a chart, a folder, into another folder, as `<name>-<version>.tgz`."""


class Merge(NamedTuple):
    """The merge that a chart is packed for: its version, the image that its
    run built, by its digest, its commit, and the repository's address."""

    version: str
    image: str
    commit: str
    repository: str


def chart_folders(folder: Path) -> list[Path]:
    """Each chart of `folder`, a folder there that holds a `Chart.yaml`, by
    name: the one list of the charts that a merge packs and pushes. Refused
    where there is none."""
    found = sorted(path.parent for path in folder.glob("*/Chart.yaml"))
    if not found:
        refuse(f"`{folder.name}/` holds no chart, and a merge publishes each chart that it holds")
    return found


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


def whole_links(page: Path, root: Path, repository: str, commit: str) -> str:
    """The page at `page`, with each link to a file or a folder of the
    checkout at `root` as its whole address in `repository`, at `commit`. A
    link within the page stays as it is, and so does one that is whole
    already. Refused where there is no page, and where a link leads to nothing
    that the checkout holds. The tree alone is read: no address is asked, and
    nor is the part of a file that a link names."""
    if not page.is_file():
        refuse(f"`{page}` is not there, and a chart is published with its page. No chart is packed")

    def whole(link: re.Match[str]) -> str:
        path, mark, part = link[2].partition("#")
        if not path or SCHEME.match(path):
            return link[0]
        found = (page.parent / path).resolve()
        if not found.exists() or not found.is_relative_to(root):
            refuse(
                f"`{page}` links `{link[2]}`, which leads to nothing that the repository holds, "
                "and would lead nowhere from the published chart. No chart is packed"
            )
        kind = "tree" if found.is_dir() else "blob"
        there = found.relative_to(root).as_posix()
        return f"{link[1]}{repository}/{kind}/{commit}/{there}{mark}{part}"

    return LINK.sub(whole, page.read_text(encoding="utf-8"))


def charts(merge: Merge, folders: list[Path], out: Path, *, pack: Pack = helm) -> list[Path]:
    """Packs a copy of each chart of `folders`, each two folders below its
    repository's root, into `out`, as `<name>-<version>.tgz`: with the version
    and the image of `merge`, the image by its digest, with the repository's
    two licence files, and with the links of its page whole. Refused where the
    image is named by no digest, and where a chart does not hold its two
    placeholders, gives its version or its image twice, names in the tree
    another repository of images than the image's, or has no page, or one with
    a link that leads to nothing. `pack` is the pinned helm, but in the
    producer's own cases, which hand it a stand-in."""
    version, image, commit, address = merge
    named = IMAGE.fullmatch(image)
    if named is None or named[2] == NO_IMAGE:
        refuse(f"`{image}` names no image by its digest, as `<repository>@sha256:<64 hex>` does")
    repository, digest = named.groups()
    out.mkdir(parents=True, exist_ok=True)
    packages = []
    with tempfile.TemporaryDirectory() as scratch:
        for folder in folders:
            root = folder.resolve().parents[1]
            written = {
                "Chart.yaml": written_over(
                    folder / "Chart.yaml", f"version: {NO_BUILD}", f"version: {version}"
                ),
                "values.yaml": written_over(
                    folder / "values.yaml",
                    image_lines(repository, NO_IMAGE),
                    image_lines(repository, digest),
                ),
                "README.md": whole_links(folder / "README.md", root, address, commit),
            }
            copy = Path(scratch) / folder.name
            shutil.copytree(folder, copy)
            for name, text in written.items():
                (copy / name).write_text(text, encoding="utf-8")
            for name in LICENCE_FILES[:2]:
                shutil.copyfile(root / name, copy / name)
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
