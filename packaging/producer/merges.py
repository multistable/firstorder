# SPDX-License-Identifier: Apache-2.0
"""The merge's version: the version of the build of one merge to `main`, which
orders it among the versions that the registries take.

It is the workspace's version, an alpha, a beta or a release candidate
(`X.Y.Z-alpha.N`, `-beta.N`, `-rc.N`), then a dot and the count of commits on
the first-parent line since the first commit that moved the workspace's version
to that value: `0.1.0-alpha.1.17`. A version goes to PyPI from the commit that
moves it, so by SemVer's order a merge's version stands after the version that
it counts from, after every merge's version before it, and before the version
that the line moves to next: `0.1.0-alpha.1 < 0.1.0-alpha.1.17 < 0.1.0-alpha.2`.
Where a move of the version is reverted, the count goes on from that first
commit, so no merge's version is given twice; such a merge's version stands
before the version that was reverted. git gives every fact; nothing is stored.
"""

import os
import subprocess
import tomllib
from pathlib import Path

from producer.release import VERSION, refuse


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
        return str(tomllib.loads(ran.stdout)["workspace"]["package"]["version"])
    except (tomllib.TOMLDecodeError, KeyError, TypeError):
        return None


def merge_version(root: Path) -> str:
    """The merge's version of the commit that the checkout at `root` stands
    at. Refused on a shallow history, which cannot count, and where the
    workspace's version is no alpha, beta or release candidate: a stable
    version has no form that orders a merge's version after it."""
    if git(root, "rev-parse", "--is-shallow-repository").strip() != "false":
        refuse(
            "the checkout's history is shallow, and a merge's version counts the commits since "
            "the version moved: fetch the whole history (`fetch-depth: 0`)"
        )
    head = version_at(root, "HEAD")
    found = VERSION.fullmatch(head or "")
    if found is None or found.group(4) is None:
        refuse(
            f"the workspace's version `{head}` is no alpha, beta or release candidate, and a "
            "merge's version is one of those and the commits since it"
        )
    first = None
    for commit in git(root, "log", "--first-parent", "--format=%H", "--", "Cargo.toml").split():
        parents = git(root, "rev-list", "--parents", "-n", "1", commit).split()[1:]
        moved = (version_at(root, parents[0]) if parents else None) != version_at(root, commit)
        if moved and version_at(root, commit) == head:
            first = commit
    if first is None:
        refuse(f"no commit of the history sets the workspace's version `{head}`")
    since = git(root, "rev-list", "--count", "--first-parent", f"{first}..HEAD").strip()
    return f"{head}.{since}"
