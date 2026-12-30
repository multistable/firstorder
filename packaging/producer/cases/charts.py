# SPDX-License-Identifier: Apache-2.0
"""The cases of the charts, packed by a stand-in for helm, with no tool installed."""

import gzip
import io
import os
import re
import tarfile
import tempfile
from pathlib import Path

from producer.cases.outcomes import Cases, command, refusal
from producer.charts import charts
from producer.files import write_bytes
from producer.release import ROOT, Release

VERSION = "0.1.0-alpha.1.17"
REPOSITORY = "registry.invalid/owner/name"
DIGEST = "sha256:" + "a1" * 32
IMAGE = f"{REPOSITORY}@{DIGEST}"
ZEROS = "sha256:" + "0" * 64
# A chart as the tree holds one: its two files, with its placeholders.
CHART = "# A chart.\nname: some\nversion: 0.0.0\ntype: application\n"
VALUES = f'# Values.\nimage:\n  repository: {REPOSITORY}\n  digest: "{ZEROS}"\n\nreplicas: 2\n'


def stand_in_helm(chart: Path, out: Path) -> None:
    """Packs the chart at `chart` as the pinned helm does: under the name and
    the version that its `Chart.yaml` states, each file with its own time."""
    text = (chart / "Chart.yaml").read_text(encoding="utf-8")
    name, version = (
        re.findall(rf"^{key}: (.+)$", text, re.MULTILINE)[0] for key in ("name", "version")
    )
    buffer = io.BytesIO()
    with tarfile.open(fileobj=buffer, mode="w") as tar:
        for path in sorted(path for path in chart.rglob("*") if path.is_file()):
            info = tarfile.TarInfo(f"{name}/{path.relative_to(chart).as_posix()}")
            info.size, info.mtime = path.stat().st_size, int(path.stat().st_mtime)
            tar.addfile(info, io.BytesIO(path.read_bytes()))
    write_bytes(out / f"{name}-{version}.tgz", gzip.compress(buffer.getvalue(), mtime=0))


def laid(folder: Path, chart: str = CHART, values: str | None = VALUES) -> Path:
    """The chart `some` in `folder`, which it returns, of the files `chart`
    and `values`, and one template. With no `values`, it holds no such file."""
    write_bytes(folder / "some" / "Chart.yaml", chart.encode())
    write_bytes(folder / "some" / "templates" / "some.yaml", b"kind: Some\n")
    if values is not None:
        write_bytes(folder / "some" / "values.yaml", values.encode())
    return folder / "some"


def read(package: Path, name: str) -> str:
    """The file `name` of the chart that `package` holds."""
    with tarfile.open(package) as tar:
        found = tar.extractfile(f"{package.name.removesuffix(f'-{VERSION}.tgz')}/{name}")
        return found.read().decode() if found else ""


def chart_cases(release: Release) -> Cases:
    """A chart is packed with the merge's version and the image's digest, each
    over its placeholder, as the same bytes whenever its files were written; a
    chart whose placeholder is not where it is expected is refused, and so is
    an image that no digest names. Each chart of this checkout is one that is
    packed."""
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        some = laid(root / "tree")
        before = [(path, path.read_bytes()) for path in some.rglob("*") if path.is_file()]
        packages = []
        for day in (1, 2):
            for path, _ in before:
                os.utime(path, (day * 86_400, day * 86_400))
            packages += charts(VERSION, IMAGE, [some], root / f"day-{day}", pack=stand_in_helm)
        ours = sorted(path.parent for path in (ROOT / "charts").glob("*/Chart.yaml"))
        image = f"ghcr.io/{release.repository.removeprefix('https://github.com/')}@{DIGEST}"
        made = charts(VERSION, image, ours, root / "ours", pack=stand_in_helm)
        return [
            (
                "a chart is packed under its name and the merge's version, which it states",
                [path.name for path in packages] == [f"some-{VERSION}.tgz"] * 2
                and read(packages[0], "Chart.yaml") == CHART.replace("0.0.0", VERSION),
            ),
            (
                "a chart is packed with the image's digest over the zeros, its other values kept",
                read(packages[0], "values.yaml") == VALUES.replace(ZEROS, DIGEST),
            ),
            (
                "a chart is packed as the same bytes, though its files were written a day apart",
                packages[0].read_bytes() == packages[1].read_bytes(),
            ),
            (
                "a chart that is packed is left in the tree as it was",
                all(path.read_bytes() == data for path, data in before),
            ),
            (
                "each chart of `charts/` holds its placeholders where the packaging expects them",
                len(made) > 0
                and all(f'  digest: "{DIGEST}"\n' in read(path, "values.yaml") for path in made)
                and all(f"\nversion: {VERSION}\n" in read(path, "Chart.yaml") for path in made),
            ),
            *refusals(root),
        ]


def refusals(root: Path) -> Cases:
    """What the packaging of a chart refuses, each with nothing packed."""
    results: Cases = []
    apart = VALUES.replace("  digest", "other:\n  digest")
    elsewhere = VALUES.replace(REPOSITORY, "registry.invalid/another")
    for number, (what, chart, values, said) in enumerate(
        (
            ("whose digest is written already", CHART, VALUES.replace(ZEROS, DIGEST), "values 0"),
            ("whose digest does not follow its image's repository", CHART, apart, "values 0"),
            ("that names another repository than the image's", CHART, elsewhere, "values 0"),
            ("that holds the image's placeholder twice", CHART, VALUES * 2, "values 2"),
            ("that has no `values.yaml`", CHART, None, "values 0"),
            (
                "whose version is written already",
                CHART.replace("0.0.0", "0.1.0"),
                VALUES,
                "Chart 0",
            ),
        )
    ):
        some = laid(root / f"refused-{number}", chart, values)
        out = root / f"none-{number}"
        heard = refusal(
            lambda some=some, out=out: charts(VERSION, IMAGE, [some], out, pack=stand_in_helm)
        )
        file, times = said.split()
        results.append(
            (
                f"a chart {what} is refused, and is not packed",
                f"`{some / file}.yaml` holds its placeholder {times} times" in heard
                and not list(out.iterdir()),
            )
        )
    some, out = laid(root / "good"), root / "none"
    for what, image in (
        ("by a tag alone", f"{REPOSITORY}:{VERSION}"),
        ("by the digest of zeros, which no image has", f"{REPOSITORY}@{ZEROS}"),
        ("by a digest cut short", IMAGE[:-1]),
    ):
        heard = refusal(lambda image=image: charts(VERSION, image, [some], out, pack=stand_in_helm))
        results.append(
            (
                f"an image that is named {what} is refused, and no chart is packed with it",
                f"`{image}` names no image by its digest" in heard and not out.exists(),
            )
        )
    bare = laid(root / "bare", "name: some\n")
    given = ("--version", VERSION, "--image", IMAGE, "--out", str(out))
    ran = command("charts", *given, str(bare))
    results.append(
        (
            "`charts` exits 1 on a chart whose placeholder is not there, and says which file",
            ran.returncode == 1
            and f"`{bare / 'Chart.yaml'}` holds its placeholder 0 times" in ran.stderr,
        )
    )
    return results
