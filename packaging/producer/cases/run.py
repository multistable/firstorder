# SPDX-License-Identifier: Apache-2.0
"""What `package.py check` runs: the producer's own cases, or, of the charts of
this checkout, whether each is one that the packaging packs."""

import json
import sys

from producer.cases.charts import chart_cases, check_cases, verdicts
from producer.cases.commands import (
    command_cases,
    commit_case,
    door_case,
    loading,
    published_cases,
    workflow_cases,
)
from producer.cases.folders import folder_cases
from producer.cases.image import image_cases, label_case
from producer.cases.merges import merge_cases
from producer.cases.names import name_cases, tag_cases
from producer.cases.notices import kept_cases, making_cases, notice_cases, writing_cases
from producer.cases.pins import pin_cases
from producer.cases.programs import binary_cases, program_cases
from producer.cases.pypi import pypi_cases
from producer.cases.wheels import build_cases, fault_cases
from producer.cases.zips import zip_cases
from producer.release import ROOT, Release

# Where a case that fails is said to be, and what to do about it, in the form of
# a finding of `cargo xtask verify`.
HOME = "packaging/producer/cases/run.py"
FIX = (
    "Change `packaging/producer/` so that the case holds. "
    "`uv run --no-project packaging/package.py check` runs them all."
)
# What to do about a chart that the packaging would refuse, or does not tell of.
CHART_FIX = (
    "Mend the file as the message says: a chart's placeholders stand where the "
    "packaging writes over them, its name is lower-case letters, digits and single "
    "hyphens, its page holds no picture, each link of its page leads to what the "
    "repository holds, and `packaging/README.md` links that page. "
    "`uv run --no-project packaging/package.py check --charts` holds every chart."
)


def self_check(release: Release, *, findings: bool = False) -> None:
    """The producer's own cases: the list of what a wheel may hold refuses each
    fault planted in a good wheel, in its zip, in its program or in its
    notices; PyPI's tag rule passes and refuses its cases; and a tool, and a
    file kept for the notices, is taken as it is pinned. Prints one line a
    case, or with `findings` one finding, as JSON, for each case that fails
    and nothing for one that passes; exits non-zero when one fails."""
    results = build_cases(release)
    results += fault_cases(release)
    results += zip_cases(release)
    results += program_cases(release)
    results += command_cases(release)
    results += tag_cases(release)
    results += binary_cases(release)
    results += notice_cases(release)
    results += kept_cases()
    results += making_cases(release)
    results += writing_cases(release)
    results += folder_cases(release)
    results += pin_cases()
    results += pypi_cases(release)
    results += image_cases(release)
    results += label_case()
    results += workflow_cases(release)
    results += published_cases()
    results += commit_case(release)
    results += merge_cases()
    results += chart_cases()
    results += check_cases(release)
    results += name_cases()
    results += door_case(release)
    results += loading()
    for what, passed in results:
        if not findings:
            print(("pass: " if passed else "FAIL: ") + what)
        elif not passed:
            message = f"This case of the producer does not hold: {what}."
            said = {"path": HOME, "line": 1, "rule": "test", "message": message, "fix": FIX}
            print(json.dumps(said))
    if not all(passed for _, passed in results):
        sys.exit(1)


def charts_check(release: Release, *, findings: bool = False) -> None:
    """The check `placeholders` of the member `charts`: each chart of `charts/`
    is one that the packaging packs, under a name that the push takes, its
    placeholders where they are expected, with no link of its page dead and no
    picture there, and the page on packaging links it. Prints one line a chart,
    or with `findings` one finding, as JSON, at the file at fault of each chart
    that is not so; exits non-zero when one is not, or where there is none to
    hold."""
    found = verdicts(release, ROOT / "charts")
    for chart, why in found:
        if not findings:
            passes = f"pass: `{chart}` is packed at a merge, and `packaging/README.md` links it"
            print(f"FAIL: {why}" if why else passes)
        elif why:
            named = (f"{chart}/values.yaml", f"{chart}/README.md", "packaging/README.md")
            file = next((name for name in named if f"`{name}`" in why), f"{chart}/Chart.yaml")
            said = {"path": file, "line": 1, "rule": "placeholders"}
            print(json.dumps({**said, "message": why, "fix": CHART_FIX}))
    if any(why for _, why in found):
        sys.exit(1)
