# SPDX-License-Identifier: Apache-2.0
"""How a case reads what the producer did.

That is what it refused with, whether a wheel is refused for one thing alone,
and what a command printed.
"""

import os
import subprocess
import sys
from collections.abc import Callable
from pathlib import Path

from producer.release import ROOT

Cases = list[tuple[str, bool]]
"""Each case by its name, and whether it passed."""


def refusal(act: Callable[[], object]) -> str:
    """What `act` says as it refuses, and nothing where it does not."""
    try:
        act()
    except SystemExit as stop:
        return str(stop.code)
    return ""


def only(found: list[str], words: str) -> bool:
    """Whether a wheel is refused for one thing, said in `words`."""
    return len(found) == 1 and words in found[0]


def command(
    *words: str, tools: Path | None = None, root: Path = ROOT
) -> subprocess.CompletedProcess[str]:
    """A run of `package.py` with `words`, as a person or a workflow runs it,
    in the checkout at `root`: this one, or a stand-in (`stand_in_checkout`).
    With `tools`, the programs that the command finds are those of that
    folder, and no other: the machine's own cargo is not asked."""
    script = root / "packaging" / "package.py"
    line = [sys.executable, "-I", str(script), *words]
    environment = {**os.environ, "PATH": str(tools)} if tools else None
    return subprocess.run(line, check=False, capture_output=True, text=True, env=environment)
