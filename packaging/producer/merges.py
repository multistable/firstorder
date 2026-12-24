# SPDX-License-Identifier: Apache-2.0
"""The number of the build of one merge to `main`, which orders it among the releases.

It is the workspace's version, which names the pre-release cut last, then a dot
and the count of commits on the first-parent line since the commit that last
moved that version: `0.1.0-alpha.1.17`. The version is moved by the commit that
a pre-release is cut from, so the count starts there, at 0. By SemVer's order a
build of a merge stands after the pre-release that it follows and before the
next, `0.1.0-alpha.1 < 0.1.0-alpha.1.17 < 0.1.0-alpha.2`, and after every build
before it. git gives every fact; nothing is stored.
"""

import os
import subprocess
import sys
import tomllib
from pathlib import Path
from typing import NoReturn

from producer.release import VERSION


def refuse(why: str) -> NoReturn:
    """Ends the run, and says why."""
    sys.exit(f"package.py: {why}.")


def alone() -> dict[str, str]:
    """The environment, without git's variables: one that names another
    repository, as a hook sets one, would be read in place of the checkout's own."""
    return {name: value for name, value in os.environ.items() if not name.startswith("GIT_")}


def git(root: Path, *words: str) -> str:
    """What git prints for `words`, in the checkout at `root` alone."""
    line = ["git", "-C", str(root), *words]
    ran = subprocess.run(line, check=False, capture_output=True, text=True, env=alone())
    if ran.returncode != 0:
        refuse(f"`git {' '.join(words)}` failed: {ran.stderr.strip()}")
    return ran.stdout


def version_at(root: Path, commit: str) -> str | None:
    """The workspace's version in the root `Cargo.toml` of `commit`, or None
    where that commit holds no such file or no such field."""
    line = ["git", "-C", str(root), "show", f"{commit}:Cargo.toml"]
    ran = subprocess.run(line, check=False, capture_output=True, text=True, env=alone())
    if ran.returncode != 0:
        return None
    try:
        return tomllib.loads(ran.stdout)["workspace"]["package"]["version"]
    except (tomllib.TOMLDecodeError, KeyError, TypeError):
        return None


def merge_version(root: Path) -> str:
    """The number of the build of the commit that the checkout at `root`
    stands at. Refused on a shallow history, which cannot count, and where the
    workspace's version is no pre-release: a stable version has no form that
    orders a build after it."""
    if git(root, "rev-parse", "--is-shallow-repository").strip() != "false":
        refuse(
            "the checkout's history is shallow, and a merge's number counts the commits since "
            "the version moved: fetch the whole history (`fetch-depth: 0`)"
        )
    head = version_at(root, "HEAD")
    found = VERSION.fullmatch(head or "")
    if found is None or found.group(4) is None:
        refuse(
            f"the workspace's version `{head}` is no pre-release, and a merge's number is a "
            "pre-release's version and the commits since it"
        )
    for commit in git(root, "log", "--first-parent", "--format=%H", "--", "Cargo.toml").split():
        parents = git(root, "rev-list", "--parents", "-n", "1", commit).split()[1:]
        if (version_at(root, parents[0]) if parents else None) != head:
            since = git(root, "rev-list", "--count", "--first-parent", f"{commit}..HEAD").strip()
            return f"{head}.{since}"
    refuse(f"no commit of the history sets the workspace's version `{head}`")
