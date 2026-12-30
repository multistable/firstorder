# SPDX-License-Identifier: Apache-2.0
"""The charts, packed by a stand-in for helm, with no tool installed: the cases
of a chart that they lay out themselves, and what `check --charts` asks of the
charts of a checkout."""

import gzip
import io
import json
import os
import re
import shutil
import tarfile
import tempfile
from pathlib import Path

from producer.cases.outcomes import Cases, command, refusal
from producer.charts import charts
from producer.files import write_bytes
from producer.release import PROGRAM_CRATE, ROOT, Release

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
    the version that its `Chart.yaml` states, the last of each where it states
    more than one, and each file with its own time."""
    text = (chart / "Chart.yaml").read_text(encoding="utf-8")
    name, version = (
        re.findall(rf"^{key}: (.+)$", text, re.MULTILINE)[-1] for key in ("name", "version")
    )
    buffer = io.BytesIO()
    with tarfile.open(fileobj=buffer, mode="w") as tar:
        for path in sorted(path for path in chart.rglob("*") if path.is_file()):
            info = tarfile.TarInfo(f"{name}/{path.relative_to(chart).as_posix()}")
            info.size, info.mtime = path.stat().st_size, int(path.stat().st_mtime)
            tar.addfile(info, io.BytesIO(path.read_bytes()))
    write_bytes(out / f"{name}-{version}.tgz", gzip.compress(buffer.getvalue(), mtime=0))


def published(release: Release) -> str:
    """The repository of images that a merge pushes to, and that each chart
    of the tree names."""
    return f"ghcr.io/{release.repository.removeprefix('https://github.com/')}"


def verdicts(release: Release, folder: Path) -> list[tuple[str, str]]:
    """Each chart of `folder`, by its path from the folder above, with why the
    packaging would refuse to pack it at a merge, or nothing where it would
    pack it. Each is packed as `package.py charts` packs it, but by the
    stand-in for helm, and outside the tree."""
    image = f"{published(release)}@{DIGEST}"
    found = []
    with tempfile.TemporaryDirectory() as out:
        for chart in sorted(path.parent for path in folder.glob("*/Chart.yaml")):
            why = refusal(
                lambda chart=chart: charts(VERSION, image, [chart], Path(out), pack=stand_in_helm)
            )
            said = why.removeprefix("package.py: ").replace(f"{folder.parent}/", "")
            found.append((chart.relative_to(folder.parent).as_posix(), said))
    return found


def laid(folder: Path, chart: str = CHART, values: str | None = VALUES) -> Path:
    """The chart `some` in `folder`, which it returns, of the files `chart`
    and `values`, and one template. With no `values`, it holds no such file."""
    write_bytes(folder / "some" / "Chart.yaml", chart.encode())
    write_bytes(folder / "some" / "templates" / "some.yaml", b"kind: Some\n")
    if values is not None:
        write_bytes(folder / "some" / "values.yaml", values.encode())
    return folder / "some"


def again(values: str, repository: str) -> str:
    """The file `values` with its image named once more at its end, in other
    words than the placeholder's, so that the placeholder still stands once."""
    return f'{values}\nimage:\n  repository: {repository}\n  # Which image.\n  digest: "{ZEROS}"\n'


def read(package: Path, name: str) -> str:
    """The file `name` of the chart that `package` holds."""
    with tarfile.open(package) as tar:
        found = tar.extractfile(f"{package.name.removesuffix(f'-{VERSION}.tgz')}/{name}")
        return found.read().decode() if found else ""


def chart_cases() -> Cases:
    """A chart is packed with the merge's version and the image's digest, each
    over its placeholder, as the same bytes whenever its files were written; a
    chart whose placeholder is not where it is expected, or that gives again
    what stands there, is refused, and so is an image that no digest names."""
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        some = laid(root / "tree")
        before = [(path, path.read_bytes()) for path in some.rglob("*") if path.is_file()]
        packages = []
        for day in (1, 2):
            for path, _ in before:
                os.utime(path, (day * 86_400, day * 86_400))
            packages += charts(VERSION, IMAGE, [some], root / f"day-{day}", pack=stand_in_helm)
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
            *refusals(root),
        ]


def refusals(root: Path) -> Cases:
    """What the packaging of a chart refuses, each with nothing packed."""
    results: Cases = []
    written = VALUES.replace(ZEROS, DIGEST)
    apart = VALUES.replace("  digest", "other:\n  digest")
    elsewhere = VALUES.replace(REPOSITORY, "registry.invalid/another")
    quoted = f'{VALUES}"image": {{repository: {REPOSITORY}, digest: "{DIGEST}"}}\n'
    under = VALUES.replace("replicas", f'  # Another.\n  digest: "{DIGEST}"\n\nreplicas')
    none = "holds its placeholder 0 times"
    for number, (what, chart, values, said) in enumerate(
        (
            ("whose digest is written already", CHART, written, f"values {none}"),
            (
                "whose digest does not follow its image's repository",
                CHART,
                apart,
                f"values {none}",
            ),
            ("that names another repository than the image's", CHART, elsewhere, f"values {none}"),
            (
                "that holds the image's placeholder twice",
                CHART,
                VALUES * 2,
                "values holds its placeholder 2 times",
            ),
            (
                "that names its image again, in other words",
                CHART,
                again(VALUES, REPOSITORY),
                "values gives `image` 2 times",
            ),
            (
                "that names its image again, by its key in quotes",
                CHART,
                quoted,
                "values gives `image` 2 times",
            ),
            (
                "that gives its image's digest again, under the placeholder",
                CHART,
                under,
                "values holds more under `image`",
            ),
            ("that has no `values.yaml`", CHART, None, f"values {none}"),
            (
                "whose version is written already",
                CHART.replace("0.0.0", "0.1.0"),
                VALUES,
                f"Chart {none}",
            ),
            (
                "that gives its version again",
                f"{CHART}version: 0.1.0\n",
                VALUES,
                "Chart gives `version` 2 times",
            ),
        )
    ):
        some = laid(root / f"refused-{number}", chart, values)
        out = root / f"none-{number}"
        heard = refusal(
            lambda some=some, out=out: charts(VERSION, IMAGE, [some], out, pack=stand_in_helm)
        )
        file, _, words = said.partition(" ")
        results.append(
            (
                f"a chart {what} is refused, and is not packed",
                f"`{some / file}.yaml` {words}" in heard and not list(out.iterdir()),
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


def check_cases(release: Release) -> Cases:
    """The cases of `check --charts`, by which a chart that a merge could not
    pack is refused before it: each in a stand-in for a checkout, which holds
    this one's packaging and one chart, or none."""
    values = VALUES.replace(REPOSITORY, published(release))
    moved = values.replace("  digest", "  tag: none\n  digest")
    asked = ("check", "--charts", "--format", "json")
    results: Cases = []
    with tempfile.TemporaryDirectory() as folder:
        checkout = Path(folder)
        skipped = shutil.ignore_patterns("names")
        shutil.copytree(ROOT / "packaging", checkout / "packaging", ignore=skipped)
        for path in (ROOT / "Cargo.toml", PROGRAM_CRATE / "Cargo.toml"):
            write_bytes(checkout / path.relative_to(ROOT), path.read_bytes())
        ran = command(*asked, root=checkout)
        results.append(
            (
                "`check --charts` fails where there is no chart to hold",
                ran.returncode == 1 and not ran.stdout and "holds no chart" in ran.stderr,
            )
        )
        laid(checkout / "charts", values=values)
        ran = command(*asked, root=checkout)
        results.append(
            (
                "`check --charts` finds nothing in a chart that holds its placeholders",
                ran.returncode == 0 and not ran.stdout,
            )
        )
        for what, chart, given, file, said in (
            ("digest moved", CHART, moved, "values", "holds its placeholder 0 times"),
            (
                "image is named again",
                CHART,
                again(values, published(release)),
                "values",
                "gives `image` 2 times",
            ),
            (
                "version is written",
                CHART.replace("0.0.0", "0.1.0"),
                values,
                "Chart",
                "holds its placeholder 0 times",
            ),
            (
                "name is not its folder's",
                CHART.replace("some", "other"),
                values,
                "Chart",
                "names it otherwise than its folder",
            ),
        ):
            laid(checkout / "charts", chart, given)
            ran = command(*asked, root=checkout)
            found = [json.loads(line) for line in ran.stdout.splitlines()]
            results.append(
                (
                    f"`check --charts` finds a chart whose {what}, at its file",
                    ran.returncode == 1
                    and [(one["rule"], one["path"]) for one in found]
                    == [("placeholders", f"charts/some/{file}.yaml")]
                    and said in found[0]["message"],
                )
            )
    return results
