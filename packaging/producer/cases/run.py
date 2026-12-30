# SPDX-License-Identifier: Apache-2.0
"""What `package.py check` runs: the producer's own cases, or, of the charts of
this checkout, whether each is one that the packaging packs."""

import json
import sys

from producer.cases.charts import chart_cases, check_cases, verdicts
from producer.cases.commands import command_cases, door_cases, loading, workflow_cases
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
from producer.release import ROOT, Release, refuse

# Where a case that fails is said to be, and what to do about it, in the form of
# a finding of `cargo xtask verify`.
HOME = "packaging/producer/cases/run.py"
FIX = (
    "Change `packaging/producer/` so that the case holds. "
    "`uv run --no-project packaging/package.py check` runs them all."
)
# What to do about a chart that the packaging would refuse.
CHART_FIX = (
    "Mend the chart as the message says, so that its placeholders stand where the "
    "packaging writes over them. "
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
    results += merge_cases()
    results += chart_cases()
    results += check_cases(release)
    results += name_cases()
    results += door_cases(release)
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
    holds its placeholders where the packaging expects them. Prints one line a
    chart, or with `findings` one finding, as JSON, at the file at fault of
    each chart that the packaging would refuse; exits non-zero when it would
    refuse one, or finds none to hold."""
    found = verdicts(release, ROOT / "charts")
    if not found:
        refuse("`charts/` holds no chart, so none is held to what the packaging expects")
    for chart, why in found:
        if not findings:
            passes = f"pass: `{chart}` holds its placeholders where the packaging expects them"
            print(f"FAIL: {why}" if why else passes)
        elif why:
            file = "values.yaml" if f"`{chart}/values.yaml`" in why else "Chart.yaml"
            said = {"path": f"{chart}/{file}", "line": 1, "rule": "placeholders"}
            print(json.dumps({**said, "message": why, "fix": CHART_FIX}))
    if any(why for _, why in found):
        sys.exit(1)
