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
from producer.charts import Merge, chart_folders, charts
from producer.files import write_bytes
from producer.release import EPOCH_SECONDS, PROGRAM_CRATE, ROOT, Release

VERSION = "0.1.0-alpha.1.17"
REPOSITORY = "registry.invalid/owner/name"
DIGEST = "sha256:" + "a1" * 32
IMAGE = f"{REPOSITORY}@{DIGEST}"
ZEROS = "sha256:" + "0" * 64
COMMIT = "c0" * 20
MERGE = Merge(VERSION, IMAGE, COMMIT, "https://forge.invalid/owner/name")
# A chart as the tree holds one: its two files, with its placeholders, and its page.
CHART = "# A chart.\nname: some\nversion: 0.0.0\ntype: application\n"
VALUES = f'# Values.\nimage:\n  repository: {REPOSITORY}\n  digest: "{ZEROS}"\n\nreplicas: 2\n'
PAGE = "# A chart\n\nSee [the chart](Chart.yaml).\n"
# A page with a link of each kind, and the same page as a package holds it.
LINKED = (
    "[A rule](../../docs/rules.md#one), [the docs](../../docs/), [below](#below) and "
    "[helm](https://helm.invalid/a).\n\n[the rules]: ../../docs/rules.md\n"
)
RULES = f"{MERGE.repository}/blob/{COMMIT}/docs/rules.md"
WHOLE = (
    f"[A rule]({RULES}#one), [the docs]({MERGE.repository}/tree/{COMMIT}/docs), [below](#below) "
    f"and [helm](https://helm.invalid/a).\n\n[the rules]: {RULES}\n"
)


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
    packaging would refuse to pack it at a merge, or that the page on
    packaging does not lead to its page; or nothing, where neither is so. Each
    is packed as `package.py charts` packs it, but by the stand-in for helm,
    and outside the tree."""
    merge = Merge(VERSION, f"{published(release)}@{DIGEST}", COMMIT, release.repository)
    told = (folder.parent / "packaging" / "README.md").read_text(encoding="utf-8")
    found = []
    with tempfile.TemporaryDirectory() as out:
        for chart in chart_folders(folder):
            why = refusal(lambda chart=chart: charts(merge, [chart], Path(out), pack=stand_in_helm))
            said = why.removeprefix("package.py: ").replace(f"{folder.parent}/", "")
            name = chart.relative_to(folder.parent).as_posix()
            if not said and f"](../{name}/README.md" not in told:
                said = f"`packaging/README.md` has no link to `../{name}/README.md`, the page of a "
                said += "chart that each merge publishes, so nobody is told of the chart there."
            found.append((name, said))
    return found


def laid(
    folder: Path,
    chart: str = CHART,
    values: str | None = VALUES,
    page: str | None = PAGE,
    name: str = "some",
) -> Path:
    """The chart in the folder `name` of `folder`, which it returns, of the
    files `chart`, `values` and `page`, and one template. With no `values`, or
    no `page`, it holds no such file."""
    some = folder / name
    write_bytes(some / "Chart.yaml", chart.encode())
    write_bytes(some / "templates" / "some.yaml", b"kind: Some\n")
    if values is not None:
        write_bytes(some / "values.yaml", values.encode())
    if page is not None:
        write_bytes(some / "README.md", page.encode())
    return some


def again(values: str, repository: str) -> str:
    """The file `values` with its image named once more at its end, in other
    words than the placeholder's, so that the placeholder still stands once."""
    return f'{values}\nimage:\n  repository: {repository}\n  # Which image.\n  digest: "{ZEROS}"\n'


def read(package: Path, name: str) -> str:
    """The file `name` of the chart that `package` holds, or nothing where it
    holds no such file."""
    with tarfile.open(package) as tar:
        path = f"{package.name.removesuffix(f'-{VERSION}.tgz')}/{name}"
        found = tar.extractfile(path) if path in tar.getnames() else None
        return found.read().decode() if found else ""


def times(package: Path) -> dict[str, float]:
    """The time of each entry of `package`, by the entry's name."""
    with tarfile.open(package) as tar:
        return {entry.name: entry.mtime for entry in tar.getmembers()}


def chart_cases() -> Cases:
    """A chart is packed with the merge's version and the image's digest, each
    over its placeholder, with the licence files and a page whose links are
    whole, every file at one time, and so as the same bytes whenever its files
    were written; a chart whose placeholder is not where it is expected, that
    gives again what stands there, or whose page leads nowhere or holds a
    picture, is refused, and so is an image that no digest names."""
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        for name in ("LICENSE", "NOTICE", "docs/rules.md"):
            write_bytes(root / name, f"This is {name}.\n".encode())
        some = laid(root / "tree", page=LINKED)
        before = [(path, path.read_bytes()) for path in some.rglob("*") if path.is_file()]
        packages = []
        for day in (1, 2):
            for path, _ in before:
                os.utime(path, (day * 86_400, day * 86_400))
            packages += charts(MERGE, [some], root / f"day-{day}", pack=stand_in_helm)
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
                "a chart is packed with the repository's `LICENSE` and its `NOTICE`",
                [read(packages[0], name) for name in ("LICENSE", "NOTICE")]
                == ["This is LICENSE.\n", "This is NOTICE.\n"],
            ),
            (
                "a chart's page is packed with each link to the tree whole, at the merge's commit",
                read(packages[0], "README.md") == WHOLE,
            ),
            (
                "a chart is packed as the same bytes, though its files were written a day apart",
                packages[0].read_bytes() == packages[1].read_bytes(),
            ),
            (
                "each file of a packed chart has the one fixed time, its licence files among them",
                times(packages[0])
                == {
                    f"some/{name}": EPOCH_SECONDS
                    for name in (
                        "Chart.yaml",
                        "LICENSE",
                        "NOTICE",
                        "README.md",
                        "templates/some.yaml",
                        "values.yaml",
                    )
                },
            ),
            (
                "a chart that is packed is left in the tree as it was",
                all(path.read_bytes() == data for path, data in before),
            ),
            *link_cases(root),
            *refusals(root),
            *page_refusals(root),
        ]


def link_cases(root: Path) -> Cases:
    """The forms of a link that Markdown reads as it reads the plain one, each
    whole in the packed page, and nothing else of the page changed."""
    results: Cases = []
    for number, (what, page) in enumerate(
        (
            ("a space follows its bracket", "[A rule]( {} ).\n"),
            ("a line break follows its bracket", "[A rule](\n{}).\n"),
            ("its definition is indented", "[A rule][a].\n\n   [a]: {}\n"),
            ("its address is on the line after its name", "[A rule][a].\n\n[a]:\n{}\n"),
        )
    ):
        some = laid(root / f"link-{number}", page=page.format("../../docs/rules.md"))
        packages = charts(MERGE, [some], root / f"linked-{number}", pack=stand_in_helm)
        results.append(
            (
                f"a chart's page is packed with a link whole where {what}",
                read(packages[0], "README.md") == page.format(RULES),
            )
        )
    return results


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
        heard = refusal(lambda some=some, out=out: charts(MERGE, [some], out, pack=stand_in_helm))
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
        merge = MERGE._replace(image=image)
        heard = refusal(lambda merge=merge: charts(merge, [some], out, pack=stand_in_helm))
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


def page_refusals(root: Path) -> Cases:
    """What the packaging refuses of a chart's page, each with nothing packed."""
    results: Cases = []
    for number, (what, page, said) in enumerate(
        (
            ("that has no page", None, "is not there"),
            (
                "whose page links a file that is not there",
                "[Gone](../../docs/gone.md#one)\n",
                "links `../../docs/gone.md#one`, which leads to nothing",
            ),
            (
                "whose page links what is outside the repository",
                "[Out](../../..)\n",
                "links `../../..`, which leads to nothing",
            ),
            ("whose page holds a picture", "![A](../../docs/rules.md)\n", "holds a picture"),
            (
                "whose page holds a picture by the name of its address",
                "![A][a]\n\n[a]: ../../docs/rules.md\n",
                "holds a picture",
            ),
        )
    ):
        some = laid(root / f"page-{number}", page=page)
        out = root / f"no-page-{number}"
        heard = refusal(lambda some=some, out=out: charts(MERGE, [some], out, pack=stand_in_helm))
        results.append(
            (
                f"a chart {what} is refused, and is not packed",
                f"`{some / 'README.md'}` {said}" in heard and not list(out.iterdir()),
            )
        )
    return results


def chart_checkout(folder: Path) -> Path:
    """A checkout in `folder`, which it returns: this one's `packaging/`, and
    the files beside it that the commands of the charts read, with no chart."""
    skipped = shutil.ignore_patterns("names")
    shutil.copytree(ROOT / "packaging", folder / "packaging", ignore=skipped)
    crate = PROGRAM_CRATE.relative_to(ROOT) / "Cargo.toml"
    for name in ("Cargo.toml", "LICENSE", "NOTICE", crate):
        write_bytes(folder / name, (ROOT / name).read_bytes())
    return folder


def check_cases(release: Release) -> Cases:
    """The cases of `check --charts`, by which a chart that a merge could not
    pack, or that the page on packaging does not tell of, is refused before
    it, and of `chart-matrix`: each in a stand-in for a checkout, which holds
    this one's packaging and one chart, or none, or two."""
    values = VALUES.replace(REPOSITORY, published(release))
    moved = values.replace("  digest", "  tag: none\n  digest")
    asked = ("check", "--charts", "--format", "json")
    results: Cases = []
    with tempfile.TemporaryDirectory() as folder:
        checkout = chart_checkout(Path(folder) / "checkout")
        packaging = checkout / "packaging" / "README.md"
        untold = packaging.read_bytes()
        told = untold + b"\n[A chart](../charts/some/README.md#some)\n"
        told += b"\n[Another](../charts/some_chart/README.md)\n"
        packaging.write_bytes(told)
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
        some = "charts/some"
        for what, fault, file, said in (
            (
                "digest moved",
                {"values": moved},
                f"{some}/values.yaml",
                "holds its placeholder 0 times",
            ),
            (
                "image is named again",
                {"values": again(values, published(release))},
                f"{some}/values.yaml",
                "gives `image` 2 times",
            ),
            (
                "version is written",
                {"chart": CHART.replace("0.0.0", "0.1.0")},
                f"{some}/Chart.yaml",
                "holds its placeholder 0 times",
            ),
            (
                "name is not its folder's",
                {"chart": CHART.replace("some", "other")},
                f"{some}/Chart.yaml",
                "names it otherwise than its folder",
            ),
            (
                "name the push refuses",
                {"name": "some_chart", "chart": CHART.replace("some", "some_chart")},
                f"{some}_chart/Chart.yaml",
                "a chart's name is lower-case letters, digits and single hyphens",
            ),
            (
                "page links a file that is not there",
                {"page": "[Gone](gone.md)\n"},
                f"{some}/README.md",
                "links `gone.md`, which leads to nothing",
            ),
            (
                "page the packaging's page does not link",
                {},
                "packaging/README.md",
                f"has no link to `../{some}/README.md`",
            ),
        ):
            shutil.rmtree(checkout / "charts")
            laid(checkout / "charts", **{"values": values, **fault})
            packaging.write_bytes(told if fault else untold)
            ran = command(*asked, root=checkout)
            found = [json.loads(line) for line in ran.stdout.splitlines()]
            results.append(
                (
                    f"`check --charts` finds a chart whose {what}, at its file",
                    ran.returncode == 1
                    and [(one["rule"], one["path"]) for one in found] == [("placeholders", file)]
                    and said in found[0]["message"],
                )
            )
        shutil.copytree(checkout / some, checkout / "charts" / "third")
        write_bytes(checkout / "charts" / "none" / "README.md", b"No chart.\n")
        ran = command("chart-matrix", root=checkout)
        results.append(
            (
                "`chart-matrix` names each folder of `charts/` that holds a chart, and no other",
                ran.returncode == 0
                and json.loads(ran.stdout) == {"include": [{"chart": "some"}, {"chart": "third"}]},
            )
        )
    return results
