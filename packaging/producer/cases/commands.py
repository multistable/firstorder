# SPDX-License-Identifier: Apache-2.0
"""The cases of the commands of `package.py`, as a person or a workflow runs them."""

import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

from producer.binaries import stand_in_binary
from producer.cases.charts import IMAGE, PAGE, VERSION, chart_checkout, laid, read
from producer.cases.image import wheels
from producer.cases.merges import commit
from producer.cases.outcomes import Cases, command
from producer.cases.planted import laid_out, of_system, recorded, stand_in_notices
from producer.cases.stand_ins import stand_in_cargo, stand_in_checkout
from producer.charts import NAME
from producer.files import write_bytes, write_zip
from producer.image import linux
from producer.merges import alone, git
from producer.notices import WRITTEN_FROM, keep
from producer.release import PROGRAM, ROOT, Release


def command_cases(release: Release) -> Cases:
    """The cases of the commands that a workflow's step stands on: what
    `check-wheel` and `platform` say, and how each exits."""
    mac, linux = of_system(release, "-apple-"), of_system(release, "-linux-")
    notices = stand_in_notices(release)
    results: Cases = []
    with tempfile.TemporaryDirectory() as folder:
        on_mac = stand_in_binary(mac["target"])
        entries = recorded(release, laid_out(release, mac, on_mac, notices))
        good = write_zip(Path(folder) / release.wheel_name(mac), entries)
        held = str(Path(folder) / "notices")
        keep(notices, Path(held))
        # The good wheel's bytes under a Linux wheel's name, and under no platform's.
        wrong = Path(folder) / release.wheel_name(linux)
        unnamed = Path(folder) / "another-1.0-py3-none-any.whl"
        wrong.write_bytes(good.read_bytes())
        unnamed.write_bytes(good.read_bytes())
        checkout = stand_in_checkout(Path(folder) / "checkout", notices, Path(held))
        ran = command("check-wheel", "--notices", held, str(good), root=checkout)
        results.append(
            (
                "`check-wheel` exits 0 on a good wheel, and says what it holds",
                ran.returncode == 0 and ran.stdout.startswith(f"{good}: holds a program of"),
            )
        )
        ran = command("check-wheel", "--notices", held, str(good), str(wrong), root=checkout)
        said = ran.stdout.splitlines()
        results.append(
            (
                "`check-wheel` exits 1 when one wheel of two is refused, and says which",
                ran.returncode == 1
                and len(said) == 2
                and said[0].startswith(f"{good}: holds a program of")
                and said[1].startswith(f"{wrong}: ")
                and "is not a 64-bit little-endian ELF file" in said[1],
            )
        )
        ran = command("check-wheel", "--notices", held, str(unnamed), root=checkout)
        results.append(
            (
                "`check-wheel` exits 1 on a wheel that no platform of `release.toml` names",
                ran.returncode == 1
                and ran.stdout == f"{unnamed}: no platform of `release.toml` names it\n",
            )
        )
        binary = Path(folder) / PROGRAM
        binary.write_bytes(stand_in_binary(mac["target"]))
        out = Path(folder) / "out"
        given = ("--binary", str(binary), "--notices", held, "--out", str(out))
        # `platform` asks cargo for its target's crates: here a stand-in, which
        # lists those that the notices were written with, or one more; or no
        # cargo at all.
        crates = notices.linked[mac["target"]]
        same = stand_in_cargo(Path(folder) / "same", crates)
        wider = stand_in_cargo(Path(folder) / "wider", crates | {"tokio 1.0.0"})
        none = Path(folder) / "none"
        none.mkdir()
        ran = command("platform", "--target", "no-such", *given, root=checkout)
        results.append(
            (
                "`platform` refuses a target that `release.toml` does not name",
                ran.returncode == 1 and "`no-such` is no target of" in ran.stderr,
            )
        )
        ran = command("platform", "--target", linux["target"], *given, tools=same, root=checkout)
        results.append(
            (
                "`platform` refuses a binary of another system, and writes nothing",
                ran.returncode == 1
                and "is not a 64-bit little-endian ELF file, so no wheel is written" in ran.stderr
                and not out.exists(),
            )
        )
        ran = command("platform", "--target", mac["target"], *given, tools=wider, root=checkout)
        results.append(
            (
                (
                    "`platform` refuses a folder of notices written when cargo listed other crates "
                    "for its target than it lists now, and writes nothing"
                ),
                ran.returncode == 1
                and f"for the program of `{mac['target']}` than it lists now: 2 then, and 3 now, "
                "and `tokio 1.0.0` is in one list alone"
                in ran.stderr
                and not out.exists(),
            )
        )
        ran = command("platform", "--target", mac["target"], *given, tools=none, root=checkout)
        results.append(
            (
                (
                    "`platform` refuses, on a machine that finds no cargo, to pack a wheel, and "
                    "writes nothing"
                ),
                ran.returncode == 1
                and "this machine finds no `cargo` to run, and `cargo tree` is asked here"
                in ran.stderr
                and not out.exists(),
            )
        )
        (Path(held) / WRITTEN_FROM).write_text(f"{'0' * 64}  Cargo.lock\n", encoding="utf-8")
        ran = command("platform", "--target", mac["target"], *given, tools=same, root=checkout)
        results.append(
            (
                (
                    "`platform` refuses a folder of notices written from another lock, and writes "
                    "nothing"
                ),
                ran.returncode == 1
                and "were written from another `Cargo.lock`" in ran.stderr
                and not out.exists(),
            )
        )
    return results


def workflow_cases(release: Release) -> Cases:
    """The cases of the commands by which a workflow splits its platforms and
    takes a wheel's program: `matrix --others` names each platform that
    `image-matrix` does not, and `program` writes the wheel's program, byte
    for byte, ready to run."""
    results: Cases = []
    every = json.loads(command("matrix").stdout)["include"]
    others = json.loads(command("matrix", "--others").stdout)["include"]
    images = json.loads(command("image-matrix").stdout)["include"]
    apart = sorted(entry["target"] for entry in others)
    named = sorted(entry["target"] for entry in images)
    results.append(
        (
            "`matrix --others` and `image-matrix` part the platforms of `matrix` between them",
            sorted(apart + named) == sorted(entry["target"] for entry in every)
            and not set(apart) & set(named)
            and named == sorted(platform["target"] for platform, _ in linux(release)),
        )
    )
    notices = stand_in_notices(release)
    with tempfile.TemporaryDirectory() as folder:
        programs = wheels(release, Path(folder) / "wheels", notices)
        platform, architecture = linux(release)[0]
        out = Path(folder) / "out" / PROGRAM
        ran = command(
            "program",
            "--wheel",
            str(Path(folder) / "wheels" / release.wheel_name(platform)),
            "--out",
            str(out),
        )
        results.append(
            (
                "`program` writes the program that a wheel carries, byte for byte, ready to run",
                ran.returncode == 0
                and out.read_bytes() == programs[architecture]
                and out.stat().st_mode & 0o777 == 0o755,
            )
        )
        bare = write_zip(Path(folder) / "bare.whl", [("other.txt", b"a\n", 0o100644)])
        ran = command("program", "--wheel", str(bare), "--out", str(Path(folder) / "none"))
        results.append(
            (
                "`program` refuses a wheel that holds no program, and writes nothing",
                ran.returncode == 1
                and "holds no program at" in ran.stderr
                and not (Path(folder) / "none").exists(),
            )
        )
    return results


def commit_case(release: Release) -> Cases:
    """The case of the commit that `charts` gives the links: that of its own
    checkout, here a stand-in, of one commit, with a chart. A program that
    makes a tar of the folder that it is given stands where the pinned helm
    does, and is pinned there by its hash."""
    script = f"""#!/bin/sh
# As `helm package <chart> --destination <folder>` runs.
tar -czf "$4/some-{VERSION}.tgz" -C "$2/.." some
"""
    pinned = hashlib.sha256(script.encode()).hexdigest()
    tools = f'[[tool]]\nname = "helm"\nversion = "0.0.0"\nprogram_sha256 = "{pinned}"\n'
    with tempfile.TemporaryDirectory() as folder:
        checkout = chart_checkout(Path(folder) / "checkout")
        some = laid(checkout / "charts")
        write_bytes(checkout / "tools" / "xtask" / "tools.toml", tools.encode())
        write_bytes(checkout / "target" / "tools" / "bin" / "helm", script.encode(), 0o755)
        line = ["git", "init", "--quiet", "-b", "main", str(checkout)]
        subprocess.run(line, check=True, env=alone())
        commit(checkout, {}, "a chart")
        head = git(checkout, "rev-parse", "HEAD").strip()
        out = Path(folder) / "out"
        given = ("--version", VERSION, "--image", IMAGE, "--out", str(out))
        ran = command("charts", *given, str(some), root=checkout)
        whole = f"{release.repository}/blob/{head}/charts/some/Chart.yaml"
        return [
            (
                "`charts` gives each link of a page the commit that its checkout stands at",
                ran.returncode == 0
                and read(out / f"some-{VERSION}.tgz", "README.md")
                == PAGE.replace("Chart.yaml", whole),
            )
        ]


def published_cases() -> Cases:
    """The cases of the charts of `image.yml`: the job that packs them takes the
    list of `chart-matrix` alone, and hands that same list on as the matrix of
    the job that pushes them, so that no chart is packed and not pushed; and
    the job that pushes takes the names that the packing takes, and no other.
    They read each line of the workflow that sets the list, hands it on or
    takes it, each that packs a chart, and the one that judges a name, and run
    none."""
    workflow = (ROOT / ".github" / "workflows" / "image.yml").read_text(encoding="utf-8")
    lines = [line.strip() for line in workflow.splitlines()]
    pack = "python3 -I packaging/package.py"
    listed = re.compile(r"matrix:|[^#]*(?:matrix=|\bfolders\b|package\.py charts\b)")
    return [
        (
            "`image.yml` packs each chart that `chart-matrix` names, and pushes each that it packs",
            [line for line in lines if listed.match(line)]
            == [
                "matrix: ${{ steps.pack.outputs.matrix }}",
                f"matrix=$({pack} chart-matrix)",
                'mapfile -t folders < <(jq -r \'"charts/" + .include[].chart\' <<< "$matrix")',
                (
                    f'{pack} charts --version "$VERSION" --image "$image" '
                    '--out packages "${folders[@]}"'
                ),
                'echo "matrix=$matrix" | tee -a "$GITHUB_OUTPUT"',
                "matrix: ${{ fromJSON(needs.charts.outputs.matrix) }}",
            ],
        ),
        (
            "`image.yml` pushes a chart under a name of the form that the packing holds it to",
            [line.partition(" || refuse ")[0] for line in lines if "$CHART =~" in line]
            == [f"[[ $CHART =~ ^{NAME.pattern}$ ]]"],
        ),
    ]


def door_case(release: Release) -> Cases:
    """The case of the line by which `cargo xtask verify` runs these cases, in
    `members.toml`: it names the Python that `release.toml` pins, so that the
    one is held to the other."""
    members = tomllib.loads((ROOT / "members.toml").read_text(encoding="utf-8"))
    checks = members["member"].get("packaging", {}).get("check", {})
    words = checks.get("cases", {}).get("run", "").split()
    asked = [words[at + 1] for at, word in enumerate(words[:-1]) if word == "--python"]
    case = "`members.toml` runs these cases on the Python that `release.toml` pins"
    return [(case, asked == [release.python])]


def loading() -> Cases:
    """The case of the one way `package.py` loads a module: `own`, from the
    script's own folder; a module of the same name planted in the working
    directory, or on `PYTHONPATH`, is not the one loaded."""
    packaging = ROOT / "packaging"
    with tempfile.TemporaryDirectory() as folder:
        planted = Path(folder)
        (planted / "producer").mkdir()
        (planted / "producer" / "__init__.py").write_text("raise SystemExit('planted')\n")
        environment = {**os.environ, "PYTHONPATH": folder}
        ran = subprocess.run(
            [sys.executable, "-I", str(packaging / "package.py"), "runtime", "python"],
            cwd=folder,
            env=environment,
            check=False,
            capture_output=True,
            text=True,
        )
    case = "a module of the producer's name planted on `PYTHONPATH` or beside it is not loaded"
    return [(case, ran.returncode == 0 and ran.stdout == f"{Release().python}\n")]
