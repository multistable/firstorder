# Packaging

What packs the built program for each place that it is installed from. Nothing is released yet: the registries hold placeholders, and the program is taken from a development build.

| Here | What it is |
|---|---|
| [`names/`](names/) | The placeholders that hold the packages' names on the registries. [`release.yml`](../.github/workflows/release.yml) builds and publishes them. |
| [`release.toml`](release.toml) | The one home of the platforms that the program is built for, and of each one's wheel tags. |
| [`package.py`](package.py), [`producer/`](producer/) | Packs a built program into its wheel, and holds the wheel to one list of what it may hold. |
| [`wheel/`](wheel/) | hatchling's build hook, the lock of hatchling and what it needs, and the page that a wheel carries. |

## The wheel

The wheel `firstorder-cli` carries the program `firstorder` for one platform, and no Python module. Installed by `uv` or `pip`, it puts the command `firstorder` on the path, with nothing to build.

A wheel is built for each platform that [`release.toml`](release.toml) lists: today macOS on arm64, and Linux on arm64 and on x86-64. Linux is built against musl and linked statically, so one file loads no C library of the machine, and its wheel carries both the `manylinux` and the `musllinux` tags.

A wheel holds the program, byte for byte, the metadata that hatchling writes, and the project's `LICENSE` and `NOTICE`. `package.py` refuses a wheel that holds anything else, one whose two builds differ by a byte, and a program that its tags would promise to a machine it does not run on: when it packs the wheel, and again when it checks one. A wheel does not yet carry the notices of the crates that the program links, and until it does no wheel is published.

## A development build

A development build is the three wheels of one commit of `main`, kept on GitHub as the pre-release `dev-<commit>`, with their sums and the attestation of their build. No registry receives anything. [`dev-build.yml`](../.github/workflows/dev-build.yml) makes it, started by hand:

```sh
gh workflow run dev-build.yml --ref main -f publish=nothing       # a dry run
gh workflow run dev-build.yml --ref main -f publish=pre-release   # the pre-release
```

- **A development build is of the commit that `main` stands at when the run starts.** No other commit can be chosen: the attestation names the commit that the workflow ran at, and `pre-release` is refused on any other ref.
- **A dry run** runs the producer's cases, builds the program on a runner of each platform, packs each wheel, installs it by `uv` and by `pip` and compares what the installed command says with what the program says, and sums the wheels. The wheels and `SHA256SUMS` are the run's artifacts for a day. It makes no tag, no release and no attestation. It may start from another ref (`--ref <branch>`): it then builds that ref's head, which tries a change to the build on every platform before it merges.
- **A pre-release** adds the attestation and the release. The repository's releases are immutable, so a published one cannot be changed and a commit is built once: a run that would publish a commit whose tag stands is refused before it builds anything.
- **Today `pre-release` is refused,** until a wheel carries the notices of what the program links.

The pre-release `dev-<commit>` holds five files:

| File | What it is |
|---|---|
| `firstorder_cli-<version>-py3-none-<tags>.whl`, three | The wheel of each platform. The version is the workspace's, as PyPI spells it, so two builds differ by their address and their bytes, not by their version. |
| `SHA256SUMS` | The SHA-256 of each wheel. |
| `provenance.sigstore.json` | The attestation of the wheels' build, as a bundle, for a check with no network. |

### Checking a file

```sh
sha256sum --check --ignore-missing SHA256SUMS
gh attestation verify <wheel> --repo multistable/firstorder \
  --signer-workflow multistable/firstorder/.github/workflows/dev-build.yml \
  --source-ref refs/heads/main --source-digest <commit>
```

The first line checks each wheel that stands beside `SHA256SUMS`, one or all three, and prints `OK` for each; where it prints nothing, it checked nothing. The second refuses a file that this workflow did not build, on `main`, at that commit. With `--bundle provenance.sigstore.json` it reads the attestation from that file, and not from GitHub. `gh release verify dev-<commit> --repo multistable/firstorder` checks the attestation that GitHub makes of an immutable release.

### Taking one

A project that takes a development build names each wheel by its address, with the platform's marker on the requirement itself:

```toml
[dependency-groups]
dev = [
    "firstorder-cli @ https://github.com/multistable/firstorder/releases/download/dev-<commit>/firstorder_cli-<version>-py3-none-macosx_11_0_arm64.whl ; sys_platform == 'darwin' and platform_machine == 'arm64'",
    "firstorder-cli @ https://github.com/multistable/firstorder/releases/download/dev-<commit>/firstorder_cli-<version>-py3-none-manylinux_2_17_aarch64.manylinux2014_aarch64.musllinux_1_1_aarch64.whl ; sys_platform == 'linux' and platform_machine == 'aarch64'",
    "firstorder-cli @ https://github.com/multistable/firstorder/releases/download/dev-<commit>/firstorder_cli-<version>-py3-none-manylinux_2_17_x86_64.manylinux2014_x86_64.musllinux_1_1_x86_64.whl ; sys_platform == 'linux' and platform_machine == 'x86_64'",
]
```

`uv lock` writes one entry for each address, with its hash and its marker, and `uv sync` refuses a file of other bytes. Every line carries a marker and none names the package alone: a bare `firstorder-cli` is asked of the registry, which holds a placeholder under that name.

## On a laptop

```sh
uv run --no-project packaging/package.py check   # the producer's own cases; a line for each
```

`cargo xtask verify` runs the same cases, with the `uv` that [`tools/xtask/tools.toml`](../tools/xtask/tools.toml) pins and on the Python that [`release.toml`](release.toml) names. The first run on a machine fetches that Python through `uv`, once.

To pack the wheel of a Mac on Apple silicon, as the workflow does:

```sh
cargo build --locked --release --package firstorder --target aarch64-apple-darwin
uv venv --python "$(uv run --no-project packaging/package.py runtime python)" target/wheel-env
uv pip install --python target/wheel-env --require-hashes --only-binary :all: -r packaging/wheel/build.txt
target/wheel-env/bin/python -I packaging/package.py platform --target aarch64-apple-darwin \
  --binary target/aarch64-apple-darwin/release/firstorder --out target/wheels
```

The last command prints the wheel that it wrote. `uv run --no-project packaging/package.py check-wheel <wheel>` checks one again.
