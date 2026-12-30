# SPDX-License-Identifier: Apache-2.0
# /// script
# requires-python = ">=3.11"
# ///
"""Packs the program, built once for a platform, into the wheel that carries it, the Linux
wheels' programs into one image, and the Helm charts that install it.

Run with `uv run --no-project packaging/package.py <command>`:

- `notices --out N` writes into the folder N the notices of every crate that
  the program links, for each platform the crates that cargo lists for its
  program, and the sums of the files that the notices were written from.
  cargo-about writes the crates' notices: the one that
  `tools/xtask/tools.toml` pins, where `cargo xtask doctor --install` puts it.
  The notices are refused unless they name exactly the crates that cargo
  lists. The notices of musl and of libunwind, which a Linux program links
  besides, are the files kept in `notices/`, each whole where the template
  names it; a line of the template that names a file which is not kept is
  refused, and not left in the notices. So are those of the app's pages, which
  every program carries: the list of their packages, which the build of the
  pages writes into `ui/bundle/files/`, and the licence of each font. Where the
  pages are not built, the command is refused, with the commands that build them.
- `platform --target T --binary B --notices N --out D` writes, from the binary
  B built for T and the notices of N, the platform's wheel into D. A binary
  whose own header does not say a program that T and the wheel's tags promise
  is refused before the build, and so are notices that do not name a crate
  that the program of T links, notices in which a line that names a kept
  file is left, and notices that were written from another lock, template or
  kept file than this checkout's, or when cargo listed other crates for the
  program of T than it lists now: cargo is asked again, with nothing fetched.
  hatchling writes the wheel, so this command runs with the interpreter of an
  environment installed from `wheel/build.txt`.
- `check-wheel --notices N FILE...` checks each wheel against the one list of
  what it may hold, by its name: its zip's layout, its tags against PyPI's own
  rule, its metadata against the project's, its licence files and the notices
  of N byte for byte, and the program in it against its platform. N is held
  to this checkout by the sums of what its notices were written from, as for
  `platform`; cargo is not asked here. A wheel is checked so when it is
  written, and again where every platform's are brought together.
- `image --wheels W --notices N --out D` writes into D the container image of
  the Linux wheels in W, each held first to its one list with the notices of
  N: their programs and licence files, on the base that `release.toml` pins,
  built twice by `docker buildx` and refused unless both builds hold those
  files and pack the same bytes. It writes the image as one tar of its OCI
  layout, `firstorder-<version>-image.oci.tar`, and its index as
  `firstorder-<version>-image-index.json`, whose SHA-256 is the image's
  digest, and prints that digest.
- `image-pin base|buildkit|buildx` prints the image's base or BuildKit, by
  its digest, or the version of `buildx`, as `release.toml` pins them.
- `image-matrix` prints, as JSON, the Linux platforms as the matrix of a
  workflow's job: for each its target, its runner, its wheel's name and the
  architecture that an OCI platform names.
- `program --wheel W --out P` writes the program that the wheel W carries to
  P, byte for byte, where a person or a workflow can run it.
- `merge-version` prints the merge's version of the checkout's commit: the
  workspace's version, which must be an alpha, a beta or a release candidate,
  a dot, and the count of commits on the first-parent line since the first
  commit that set that version (`producer/merges.py`). It needs the whole
  history.
- `charts --version V --image I --out O CHART...` packs a copy of each chart,
  a folder, into O as `<name>-<V>.tgz`, with V as its version and the image I,
  `<repository>@sha256:<64 hex>`, as the image that it names, each written
  over its placeholder, with the repository's `LICENSE` and `NOTICE`, and with
  each link of its page as a whole address at the checkout's commit; and prints
  the path of each. A chart whose name the push refuses, that does not hold its
  placeholders, that gives its version or its image twice, or whose page holds a
  picture or a link that leads to nothing, is refused (`producer/charts.py`).
  helm packs them: the one that `tools/xtask/tools.toml` pins, where
  `cargo xtask doctor --install` puts it.
- `chart-matrix` prints, as JSON, the name of each chart of `charts/` as the
  matrix of a workflow's job: the one list of what a merge packs and pushes.
- `files` prints the name of each platform's wheel, one a line, sorted: what a
  build makes, and nothing else.
- `matrix [--others]` prints, as JSON, the platforms as the matrix of a
  workflow's job: for each its target, its runner and its wheel's name. With
  `--others`, the platforms that `image-matrix` does not name alone.
- `version` prints, as JSON, the workspace's version, PyPI's spelling of it, the
  project on PyPI and the repository.
- `runtime python` prints the exact Python that `release.toml` pins to build the
  wheel with.
- `pin TOOL` prints the one version that `tools/xtask/tools.toml` pins a tool at.
- `left --sums S` reads what PyPI holds of the workspace's version and prints
  each wheel of the development build whose sums are S that is left to
  upload, one a line, after a sentence on standard error that says what PyPI
  holds. A build whose wheels are not this checkout's, of its version, is
  refused, and so is a version that PyPI holds with any file that the build
  did not make.
- `check` runs the producer's own cases, and prints a line for each. With
  `--charts` it runs none of them: it says of each chart of `charts/` whether
  `charts` would pack it at a merge, by a stand-in for helm and outside the
  tree, and whether `packaging/README.md` names it. With `--format json` either
  prints only what fails, each as a finding in the form of `cargo xtask verify`.

Every wheel takes the version of the workspace, `version` of
`[workspace.package]` in the root `Cargo.toml`, in one of the forms of
`VERSION`, and its names from `release.toml`; nothing here states either. The
standard library only, but for the wheels, which hatchling writes from the
lock's environment through `wheel/hatch_build.py`, for the notices, which
cargo and cargo-about write, and for the charts, which helm packs. Each wheel
is built twice and refused unless both builds are the same bytes, so one
machine packs the same binary into the same wheel each time. Nothing here says
that two machines do: a wheel's compressed bytes follow the zlib that each
machine's Python holds.
"""

import sys

if sys.version_info < (3, 11):
    sys.exit("package.py needs Python 3.11 or later, which reads TOML.")

import argparse
import hashlib
import importlib.util
import json
from pathlib import Path
from types import ModuleType


def own(name: str) -> ModuleType:
    """Loads `name`, a module beside this script or a folder of modules, from
    this script's own folder alone, by a path made from this file's: never
    from the working directory, the environment or a site's packages, which
    `python3 -I` leaves out and which this path does not search. It writes
    no cache beside the module, so that a run leaves the tree as it was."""
    sys.dont_write_bytecode = True
    folder = Path(__file__).resolve().parent
    package = (folder / name).is_dir()
    path = folder / name / "__init__.py" if package else folder / f"{name}.py"
    spec = importlib.util.spec_from_file_location(
        name, path, submodule_search_locations=[str(folder / name)] if package else None
    )
    if spec is None or spec.loader is None:
        sys.exit(f"package.py: `{path}` is no module of Python's.")
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


own("producer")
from producer.cases.run import charts_check, self_check
from producer.charts import Merge, chart_folders, charts
from producer.files import write_bytes
from producer.image import committed, image, linux
from producer.merges import merge_version
from producer.notices import packing_notices, read_notices, with_library, write_notices
from producer.pins import pin, pinned_tools
from producer.pypi import upload_plan
from producer.release import ROOT, Release, refuse
from producer.wheels import check_wheels, places, wheel
from producer.zips import read_zip


def main() -> None:
    """Does what the command line asks for."""
    says = (__doc__ or "").partition("\n\n")[0]
    parser = argparse.ArgumentParser(prog="package.py", description=says)
    commands = parser.add_subparsers(dest="command", required=True)
    platform = commands.add_parser("platform")
    platform.add_argument("--target", required=True)
    platform.add_argument("--binary", required=True, type=Path)
    platform.add_argument("--notices", required=True, type=Path)
    platform.add_argument("--out", required=True, type=Path)
    check_wheel = commands.add_parser("check-wheel")
    check_wheel.add_argument("--notices", required=True, type=Path)
    check_wheel.add_argument("files", nargs="+", type=Path)
    commands.add_parser("notices").add_argument("--out", required=True, type=Path)
    commands.add_parser("pin").add_argument("tool")
    commands.add_parser("left").add_argument("--sums", required=True, type=Path)
    check = commands.add_parser("check")
    check.add_argument("--charts", action="store_true")
    check.add_argument("--format", choices=["text", "json"], default="text")
    commands.add_parser("files")
    commands.add_parser("matrix").add_argument("--others", action="store_true")
    commands.add_parser("version")
    commands.add_parser("runtime").add_argument("name", choices=["python"])
    built = commands.add_parser("image")
    built.add_argument("--wheels", required=True, type=Path)
    built.add_argument("--notices", required=True, type=Path)
    built.add_argument("--out", required=True, type=Path)
    commands.add_parser("image-pin").add_argument("name", choices=["base", "buildkit", "buildx"])
    commands.add_parser("image-matrix")
    program = commands.add_parser("program")
    program.add_argument("--wheel", required=True, type=Path)
    program.add_argument("--out", required=True, type=Path)
    commands.add_parser("merge-version")
    packed = commands.add_parser("charts")
    packed.add_argument("--version", required=True)
    packed.add_argument("--image", required=True)
    packed.add_argument("--out", required=True, type=Path)
    packed.add_argument("charts", nargs="+", type=Path, metavar="CHART")
    commands.add_parser("chart-matrix")
    args = parser.parse_args()

    release = Release()
    if args.command == "check-wheel":
        check_wheels(release, read_notices(args.notices, release), args.files)
    elif args.command == "notices":
        write_notices(release, args.out)
    elif args.command == "pin":
        print(pin(pinned_tools(), args.tool))
    elif args.command == "left":
        for name in upload_plan(release, args.sums):
            print(name)
    elif args.command == "check":
        run = charts_check if args.charts else self_check
        run(release, findings=args.format == "json")
    elif args.command == "files":
        for name in sorted(release.wheel_name(platform) for platform in release.platforms):
            print(name)
    elif args.command == "matrix":
        apart = [platform["target"] for platform, _ in linux(release)] if args.others else []
        include = [
            {
                "target": platform["target"],
                "runner": platform["runner"],
                "wheel": release.wheel_name(platform),
            }
            for platform in release.platforms
            if platform["target"] not in apart
        ]
        print(json.dumps({"include": include}))
    elif args.command == "runtime":
        print(release.python)
    elif args.command == "image":
        written = image(release, args.wheels, read_notices(args.notices, release), args.out)
        for path in written:
            print(path)
        print(f"sha256:{hashlib.sha256(written[1].read_bytes()).hexdigest()}")
    elif args.command == "image-pin":
        print(release.image[args.name])
    elif args.command == "image-matrix":
        include = [
            {
                "target": platform["target"],
                "runner": platform["runner"],
                "wheel": release.wheel_name(platform),
                "architecture": architecture,
            }
            for platform, architecture in linux(release)
        ]
        print(json.dumps({"include": include}))
    elif args.command == "program":
        _, files, why = read_zip(args.wheel.read_bytes())
        script = places(release)[0]
        if script not in files:
            said = "; ".join(why) or "it holds no such entry"
            refuse(f"`{args.wheel}` holds no program at `{script}`: {said}")
        write_bytes(args.out, files[script], 0o755)
    elif args.command == "merge-version":
        print(merge_version(ROOT))
    elif args.command == "charts":
        merge = Merge(args.version, args.image, committed()[0], release.repository)
        for path in charts(merge, args.charts, args.out):
            print(path)
    elif args.command == "chart-matrix":
        include = [{"chart": chart.name} for chart in chart_folders(ROOT / "charts")]
        print(json.dumps({"include": include}))
    elif args.command == "version":
        print(
            json.dumps(
                {
                    "version": release.version,
                    "python": release.python_version,
                    "project": release.project,
                    "repository": release.repository,
                }
            )
        )
    else:
        found = release.platform(args.target)
        notices = packing_notices(args.notices, release, found["target"])
        binary = args.binary.read_bytes()
        print(wheel(release, found, binary, notices, args.out, library=with_library))


if __name__ == "__main__":
    main()
