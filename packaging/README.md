# Packaging

What packs the built program for each place that it is installed from. Nothing is released yet. Until the first release the program is taken in one of three ways, none ready for use: [the image of each merge](#the-image-of-each-merge), [the charts of each merge](#the-charts-of-each-merge), which name that image for a cluster, and under which the program does not run whole yet, or [a development build](#a-development-build), whose wheels [PyPI](#on-pypi) may hold too. Whatever else carries firstorder's names on crates.io, npm and PyPI is a placeholder, with no code.

| Here | What it is |
|---|---|
| [`names/`](names/) | The placeholders that hold the packages' names on the registries. Each is published already, and no workflow publishes one again: [`release.yml`](../.github/workflows/release.yml) builds and checks them in its dry run. |
| [`release.toml`](release.toml) | The one home of the platforms that the program is built for, of each one's wheel tags, and of the image's base and builder. |
| [`package.py`](package.py), [`producer/`](producer/) | Packs a built program into its wheel, and holds the wheel to one list of what it may hold; builds the container image from the Linux wheels' programs; packs the Helm charts of a merge; and gives a merge's version. Its own cases are in [`producer/cases/`](producer/cases/). |
| [`notices/`](notices/) | The configuration and the template from which cargo-about writes the notices of what the program links and carries, and the notices of musl and of libunwind, each its project's own file. |
| [`wheel/`](wheel/) | hatchling's build hook, the lock of hatchling and what it needs, and the page that a wheel carries. |
| [`image/`](image/) | The Containerfile of the container image of the Linux programs. |

The app at the forge, through which the program is to reach repositories, is described in [`app/`](app/README.md), beside the manifest that one is registered from.

## The wheel

The wheel `firstorder-cli` carries the program `firstorder` for one platform, and no Python module. Installed by `uv` or `pip`, it puts the command `firstorder` on the path, with nothing to build.

A wheel is built for each platform that [`release.toml`](release.toml) lists: today macOS on arm64, and Linux on arm64 and on x86-64. Linux is built against musl and linked statically, so one file loads no C library of the machine, and its wheel carries both the `manylinux` and the `musllinux` tags.

A wheel holds the program, byte for byte, the metadata that hatchling writes, the project's `LICENSE` and `NOTICE`, `THIRD-PARTY-NOTICES`: the notices of every crate that the program links, of the packages and the fonts of the app's pages, which it carries, and, for Linux, of musl and of LLVM's libunwind; and `COPYRIGHT-library.html`, the standard library's own account of the crates that it is built from. `package.py` refuses a wheel that holds anything else, and one whose two builds differ by a byte.

`package.py` holds a wheel to four more things, when it packs one and again when it checks one:

- **Its zip is of the one layout that hatchling writes,** so that two installers do not read two wheels from one file.
  - The entries stand one after another from the file's first byte, then the directory, then the closing record, with no comment and no byte that none of them names.
  - Each entry is stored or deflated, and its packed bytes are the whole entry and nothing more. No more of an entry is unpacked than one byte past the size that its row states, so an entry that unpacks to more than it states is refused there. The bound is what the entry itself states: one that truthfully states a very large size is unpacked to it before anything else refuses it.
  - Its own header and its row of the directory say it alike, field for field, and its name byte for byte: UTF-8, with no NUL.
  - No header and no row carries an extra field or a comment, and each row says an entry made on Unix, of the kind and mode that the list gives it.
  - The directory is its entries' rows and nothing more, and the closing record counts them.

  What is not held: the bits that follow a deflated stream's end inside its last byte. Changed, they unpack to the same entry.
- **Its metadata is the project's fields, and no other.** So it names no dependency, and asks for no Python that the project does not.
- **Its licence files are the repository's, byte for byte,** and its notices are those of the checkout that it is checked in, which name every crate that the platform's program links.
- **Its program is read, never run.** Its header and what the header points at say a program for the platform's system and processor, with a place to start at in a part that is run, and every part that is loaded inside the file. On Linux it asks for no program interpreter, and so loads no C library of the machine; on macOS it needs no newer macOS than the wheel's tag promises. Nothing read there says that the program runs: the workflow installs each wheel on a runner of its platform, and runs it.

### The notices

`package.py notices` writes the notices once, for the three platforms. cargo-about writes them: the one that [`tools/xtask/tools.toml`](../tools/xtask/tools.toml) pins by version and by hash, which `cargo xtask doctor --install` puts in `target/tools`. It reads each crate's licence from the crate's own package, and nothing is fetched but the crates of `Cargo.lock`.

A second reader of the same lock holds them: `cargo tree` lists the crates that each platform's program is built from, with the features that its build resolves, and the notices are refused unless they name exactly those. The command writes that list beside the notices, one file for each platform, and a wheel is packed with the folder and checked against it.

Every program embeds the built pages of the app, and the pages hold packages and fonts of others, so the notices carry theirs too. The build of the pages lists the packages that it bundled, each with its licence's text, in `ui/bundle/files/licenses.md`; each font's licence stands beside it in `ui/design-system/fonts/`. The template names each file on a line of its own, and it stands there whole. So the pages are built before the notices are written, and `notices` is refused, with the commands that build them, where they are not.

The folder also says what its notices were written from: `written-from.sha256` holds the sum of `Cargo.lock`, of cargo-about's configuration, of the template, of `linked.toml`, of each kept file, of `ui/pnpm-lock.yaml` and of each font's licence. `platform` and `check-wheel` refuse a folder that was written from another of them than the checkout's, so notices written before the lock moved are written again.

A manifest can change what a program links and leave the lock as it was: a crate that was needed by the tests alone becomes one that the program is built from. No sum of the folder moves then. So `platform`, which packs the wheel of one target, asks cargo again for the crates of that target's program, with nothing fetched, and refuses a folder whose list for the target is another. `check-wheel` does not ask cargo, and holds a folder by its sums alone: a folder written before such a change is refused where a wheel is packed with it, and not where one is only checked against it. Nor does either see that the app's code came to import another package of the same lock: nothing compares the list of the pages' packages with the pages that a program embeds, and `build.yml` writes the one and hands on the other in one job.

### What a Linux program links besides its crates

A Linux program is linked statically with two things that no crate names. Both come with the standard library that rustup installs for a musl target, in `lib/rustlib/<target>/lib/self-contained/`: musl, as `libc.a`, and LLVM's libunwind, as `libunwind.a`. The notices carry each project's own file whole: musl's `COPYRIGHT` and libunwind's `LICENSE.TXT`. [`notices/linked.toml`](notices/linked.toml) records each file's source and sum, and `package.py notices` refuses a kept file of other bytes.

The template names each kept file on a line of its own, `<<< <file> >>>`, and the file stands in the notices in that line's place. `notices` refuses to write unless the template names every recorded file and every file of the pages' notices once, and no other file. `platform` and `check-wheel` refuse notices in which such a line is left.

The notices name Rust's standard library and its licence. The standard library is itself built from other crates, and the notices do not carry theirs: they say where the Rust project's own account is, `share/doc/rust/COPYRIGHT-library.html` of a toolchain of that version, and that the wheel carries it.

Every wheel, macOS's too, carries that account as a file of its own beside the notices, unchanged. Nothing of it is committed: rustup installs it with the `rustc` component, which every profile holds, so a toolchain that builds the program holds it. `platform` reads it from the toolchain that `rust-toolchain.toml` pins, at `path` of the table `[library]` of `linked.toml` under `rustc --print sysroot`, and refuses it unless it is the bytes that the table sums; where it is not there, `rustup toolchain install` at the repository's root installs it. `check-wheel` reads no toolchain, and holds a wheel's copy to the table's sum alone. For Rust 1.100.1 the `rustc` components of the three hosts that pack a wheel (macOS on arm64, Linux on arm64 and on x86-64) hold the same bytes, so one sum serves all three.

Each record of `linked.toml`, and its table `[library]`, names the Rust version that its file was read for, and the producer's cases hold that version to [`rust-toolchain.toml`](../rust-toolchain.toml). When the compiler moves, the cases fail until each file is read again, in these steps:

```sh
rust=1.100.1   # the new `channel` of rust-toolchain.toml
curl -fsSO "https://static.rust-lang.org/dist/channel-rust-$rust.toml"
```

1. **The standard libraries.** In that manifest, `[pkg.rust-std.target.x86_64-unknown-linux-musl]` and the same for `aarch64` each give an `xz_url` and its `xz_hash`. Fetch both archives, and hold each to its hash with `sha256sum`.
2. **musl's version.** Unpack `self-contained/libc.a` from each archive, and read the version that it states of itself, in its member `version.lo`: `strings -a libc.a | grep -Ex '[0-9]+\.[0-9]+\.[0-9]+'` prints that one line. Both said `1.2.5` for Rust 1.100.1. musl's file is `https://git.musl-libc.org/cgit/musl/plain/COPYRIGHT?h=v<version>`.
3. **LLVM's commit.** `git_commit_hash` of `[pkg.rustc]` in the manifest is the compiler's commit. The commit of LLVM that it builds is the submodule `src/llvm-project` at that commit: `gh api "repos/rust-lang/rust/contents/src/llvm-project?ref=<the compiler's commit>" --jq .sha`. libunwind's file is `libunwind/LICENSE.TXT` of `rust-lang/llvm-project` at it.
4. **The records.** Put each file in `notices/` unchanged, and write its `rust`, its version or commit, its `source` and its `sha256` in `linked.toml`.
5. **The standard library's account.** In the same manifest, `[pkg.rustc.target.<host>]` gives the `rustc` component's `xz_url` and `xz_hash` for each host that packs a wheel: `aarch64-apple-darwin`, `aarch64-unknown-linux-gnu` and `x86_64-unknown-linux-gnu`. Fetch each, hold it to its hash, and read `rustc/share/doc/rust/COPYRIGHT-library.html` out of it. If the three are the same bytes, write their `sha256` and the new `rust` in `[library]`; if they differ, one sum cannot hold them, and the table is changed to one sum for each host before the build goes on.

## The image

The container image `firstorder` holds, for Linux on x86-64 and on arm64, the static program that the platform's wheel carries, byte for byte, and the wheel's licence files under `/usr/share/doc/firstorder/`. It is never compiled a second way: its build context is written from the wheels. Its base is distroless's static image of Debian 13, which holds the system's TLS roots and no shell, and runs as its `nonroot` user, 65532; the program is its entrypoint, `/firstorder`. [`release.toml`](release.toml) pins the base and the BuildKit that builds it, each by its digest, and the `buildx` that drives it; no bot reads those pins, so each is moved by hand.

`package.py image` builds it with `docker buildx`, for both platforms, twice, each with no cache and from a build context whose files are a day later than the other's. The commit's time, as `SOURCE_DATE_EPOCH`, is the time of what the build adds: the image's configuration, the history of its own steps, and every file of the layer that it writes, which BuildKit's `rewrite-timestamp` brings back to the commit's time wherever it is later. The base's layers and the history of its steps are the base's own, with the base's times, which its digest pins. Each OCI layout that a build writes is held to one index of the two platforms, each image run as 65532 from `/firstorder`, holding its wheel's program and licence files, once; and it is packed as one tar, the same bytes on any machine. The image is refused unless both builds pack alike. It writes the tar, `firstorder-<version>-image.oci.tar`, and the image's index, `firstorder-<version>-image-index.json`, whose SHA-256 is the image's digest. The producer's own cases build it with a stand-in, with no container.

[`build.yml`](../.github/workflows/build.yml), which [`dev-build.yml`](../.github/workflows/dev-build.yml) and [`image.yml`](../.github/workflows/image.yml) both call, builds it on a runner of each Linux platform from the wheels of the run, runs `describe` in that platform's image and compares what it says with what the wheel's program says, and holds the two runners' images to the same bytes. It hands the image on, as the run's artifact `image`, with its `SHA256SUMS`, and pushes it to no registry but one on the runner. `image.yml` pushes it ([below](#the-image-of-each-merge)).

To build it here, with the run's wheels in `wheels/` and its notices in `notices/`, with a builder on the pinned BuildKit:

```sh
docker buildx create --name firstorder --driver docker-container \
  --driver-opt "image=$(uv run --no-project packaging/package.py image-pin buildkit)"
BUILDX_BUILDER=firstorder uv run --no-project packaging/package.py image \
  --wheels wheels --notices notices --out target/image
```

An image built here is labelled with the commit that the checkout stands at, whatever the working tree holds.

### The image of each merge

[`image.yml`](../.github/workflows/image.yml) runs at each merge to `main`. It builds the image of that commit, pushes it to `ghcr.io/multistable/firstorder` by its digest, under the merge's version, and attests it there. The job that pushes builds nothing and checks out nothing: it holds the image's files to their `SHA256SUMS`, refuses a merge's version that the registry holds already as another image, pushes the files byte for byte, and is refused unless the registry holds the index of those bytes. The run's summary names the digest; a chart or a cluster pins that, and not the tag. Started by hand, from any ref, it is a dry run, which builds the image, packs [the charts](#the-charts-of-each-merge) and pushes nothing:

```sh
gh workflow run image.yml --ref <branch>   # a dry run
```

**The merge's version.** It is the workspace's version, a dot, and the count of commits on `main`'s first-parent line since the first commit that set that version: `0.1.0-alpha.1.17` is the seventeenth merge after the commit that moved the version to `0.1.0-alpha.1`. The order is among versions, as the registries order them, and not among the development builds `dev-<commit>`, each of which carries the workspace's version whatever its commit. A version goes to PyPI from the commit that moves it ([one version, one upload](#on-pypi)), so a merge's version sorts after the version that it counts from, after every merge's version before it, and before the version that the line moves to next: `0.1.0-alpha.1 < 0.1.0-alpha.1.17 < 0.1.0-alpha.2`. The order holds only while the workspace's version moves forward and stays an alpha, a beta or a release candidate: `package.py merge-version` is refused on a stable version, whose merge's version would sort before the release itself. Where a move of the version is reverted, the count goes on from the first commit that set the version that comes back, so no merge's version is given twice; such a merge's version sorts before the version that was reverted. It needs the whole history, and is refused on a shallow one.

**Checking an image.** An image and a chart carry the attestation that `image.yml` makes with the run's own identity, and no signature of the maintainer's, which stands before [an upload to PyPI](#the-maintainers-signature) alone. The attestation names `image.yml`, `refs/heads/main` and the commit, and only a merge's run signs one; a check names all three:

```sh
gh attestation verify oci://ghcr.io/multistable/firstorder@<digest> --repo multistable/firstorder \
  --signer-workflow multistable/firstorder/.github/workflows/image.yml \
  --source-ref refs/heads/main --source-digest <commit>
```

### The charts of each merge

After the image, the same run of `image.yml` pushes the Helm charts, each to a package of its own under `ghcr.io/multistable/charts/`: [`firstorder`](../charts/firstorder/README.md#the-published-chart), the chart of a cell, and [`firstorder-pool`](../charts/firstorder-pool/README.md#the-published-chart), the chart of a pool. Each has the merge's version, and names the image that the run pushed by its digest, so that one version names one build whole. Each chart's page says how a deployer finds its digest and checks its attestation.

- **Which charts are pushed.** Each that stands in [`charts/`](../charts/): `package.py chart-matrix` reads the folder, and the job that packs and the jobs that push both take the list that it prints. The check `placeholders` refuses a chart whose page this page does not link.
- **What is written into a chart.** In the tree a chart is version 0.0.0, and names its image by 64 zeros. `package.py charts` writes the merge's version and the image's digest over the two in a copy, and leaves the tree as it was. The copy takes the repository's `LICENSE` and `NOTICE` too, and each link of its page that leads to the tree becomes a whole address, at the merge's commit; a link that leads to nothing is refused, and so is a picture, which such an address would not show. It refuses a chart whose name the push would refuse; one that does not hold each placeholder once, where it is expected, or that names another repository of images; and one that gives its version or its image a second time, in other words than the placeholder's, since helm takes the last of the two. The check `placeholders` of the charts, in [`members.toml`](../members.toml), refuses such a chart in its own change, before a merge. The pinned helm packs the copy. helm writes each file's time into the package, so every file of the copy has one fixed time, and the same chart at the same commit is the same bytes each time that it is packed.
- **What each job holds.** The job that packs runs the repository's code and holds no right. It takes the image's digest from the index that the build hands on, without waiting for the image's push, and hands the packages on with their `SHA256SUMS`. The jobs that push, one for each chart, wait for the image's push, check out nothing and run no code of the repository's. Each holds the packages to their sums, and refuses a chart whose name is not lower-case letters, digits and single hyphens, and one that does not state the merge's version and the image that was pushed, or whose values open more than one line with `image:`.
- **A version is never pushed over.** One that the registry holds already as the same bytes is passed over, and one that it holds as others is refused. After a push the registry is read back, and refused unless it holds those bytes.
- **A run that fails half-way takes nothing back.** The image may then stand with no chart, or with some of them, and what was pushed last may lack its attestation, so that a check of it fails. No chart stands without its image. The run's failed jobs, run again within the day that its artifacts are kept, push and attest what is missing. They push no chart that the registry holds as the same bytes; the image, where its own job is among them, is copied again. Where they are not run again, the next merge pushes the image and each chart under a version of its own.
- **A dry run** packs each chart, and its summary names what a merge would push. The packing runs only in the repository whose image the charts name: in a fork, whose image has another name, it refuses the charts.

## A development build

A development build is the three wheels of one commit of `main`, kept on GitHub as the pre-release `dev-<commit>`, with their sums and the attestation of their build. PyPI receives the same wheels when the maintainer approves their upload ([below](#on-pypi)). [`dev-build.yml`](../.github/workflows/dev-build.yml) makes it, started by hand:

```sh
gh workflow run dev-build.yml --ref main -f publish=nothing       # a dry run
gh workflow run dev-build.yml --ref main -f publish=pre-release   # the pre-release
```

- **A development build is of the commit that `main` stands at when the run starts.** No other commit can be chosen: the attestation names the commit that the workflow ran at, and `pre-release` is refused on any other ref.
- **A dry run** runs the producer's cases, writes the notices, builds the program on a runner of each platform, packs each wheel, installs it by `uv` and by `pip` and compares what the installed command says with what the program says, and sums the wheels. It builds the image too, and runs `describe` in it ([above](#the-image)). The wheels, `SHA256SUMS` and the image with its own sums are the run's artifacts for a day. It makes no tag, no release and no attestation. It may start from another ref (`--ref <branch>`): it then builds that ref's head, which tries a change to the build on every platform before it merges.
- **A pre-release** adds the attestation and the release. The repository's releases are immutable, so a published one cannot be changed and a commit is built once: a run that would publish a commit whose tag stands is refused before it builds anything. The attestation is checked against each wheel before the release is made.
  - **One release under the tag.** The run reads the list of the repository's releases, drafts among them. With none under its tag it makes a draft. With more than one it stops, and names each. A call to GitHub that fails stops the run: nothing but GitHub's own answer says that there is none.
  - **The draft that it holds.** One draft that the run finds is used only if it is a draft, marked a pre-release, of the run's commit, and holds no file that the run does not make. Any other draft is refused, and the run says to delete it and start again. From there the run speaks to that release by its number, and never finds it anew by its tag.
  - **Published last.** Every file is attached anew, read back, and compared byte for byte with the one that the run made. The draft is looked at once more, and then published. The run then reads back that the tag stands at the commit, that the release under the tag is the one that it published, and that it is an immutable pre-release.

The pre-release `dev-<commit>` holds five files:

| File | What it is |
|---|---|
| `firstorder_cli-<version>-py3-none-<tags>.whl`, three | The wheel of each platform. The version is the workspace's, as PyPI spells it. Two builds of one version differ by their address and their bytes, and PyPI takes one of them alone. |
| `SHA256SUMS` | The SHA-256 of each wheel. |
| `provenance.sigstore.json` | The attestation of the wheels' build, as a bundle, for a check with no network. |

### On PyPI

PyPI holds a development build as its pre-release holds it, byte for byte: the three wheels of `firstorder-cli`, at the version that the commit states, in PyPI's spelling (`0.1.0-alpha.0` is `0.1.0a0`). [`release.yml`](../.github/workflows/release.yml) uploads them, started by hand from `main` with the maintainer's signature ([below](#the-maintainers-signature)), and approved by the maintainer in the environment `release`:

```sh
gh workflow run release.yml --ref main -f publish=nothing -f commit=<commit>     # a dry run
gh workflow run release.yml --ref main -f publish=pypi/development-build -f commit=<commit> \
  -f signature=<the signature>                                                     # the upload
```

- **One version, one upload.** Move `version` of `[workspace.package]` in the root `Cargo.toml` in a pull request, make the development build of its commit, then upload that commit.
- **Nothing is built again.** The run fetches the pre-release's files, holds the wheels to `SHA256SUMS`, checks the attestation against `dev-build.yml`, `main` and the commit, writes the notices at the commit and checks each wheel against the commit's list of what it may hold.
- **What PyPI holds.** The run then reads what PyPI holds of the version. A version held with any file that this build did not make is refused, with the move above. One held with every wheel of this build says so and uploads nothing. Otherwise the upload passes over each wheel that PyPI holds, so a run cut short is run again and uploads the rest.
- **What each job holds.** The job that fetches the files reads the repository and runs no code of the commit's. The job that checks them runs the commit's code and a compiler, and the run's token gives it no permission. The job that uploads checks out nothing and runs no code of the repository's: it holds the wheels to `SHA256SUMS` and to the attestation again, checks the maintainer's signature, then uploads them in the environment `release`, by trusted publishing. No job holds a stored secret or restores a cache.
- **A dry run** (`publish=nothing`) does all of that and lists what it would upload, in a run in which no job can publish. It may start from another ref, to try a change to the workflow.
- **Two attestations.** The one that PyPI shows names `release.yml`, the workflow that uploaded the wheels; the one on the pre-release names `dev-build.yml`, the workflow that built them.

### The maintainer's signature

Nothing goes to PyPI until a key of the signers' file has signed what goes, a key of a security-key type (`sk-ssh-ed25519@openssh.com` or `sk-ecdsa-sha2-nistp256@openssh.com`): one held in a security key, as `ssh-keygen -t ed25519-sk` makes, or, on a Mac, in the Secure Enclave. The signature is an OpenSSH one, under the namespace `firstorder-release`, over this text, each line ending in a line feed:

```text
firstorder release v1
repository multistable/firstorder
commit <the commit, in full>
sha256sums <the SHA-256 of the pre-release's SHA256SUMS>
```

The upload rebuilds the text from its own run, and takes only the signature from the run's inputs, so a signature lets out the bytes that the signed sums name and no others. The version is not in the text: each wheel's name in the sums states it. It checks the signature against [`.github/allowed_signers`](../.github/allowed_signers) as `main` holds it, never as the run's own ref holds it. Every line of that file, the last one too, must be of the one form that the file's comment gives: one login, the namespace alone, and a key of a security-key (`sk-`) type. The signature must also carry the flag that says a person touched the key. Where any of this fails, or the file holds no key, the run stops and says what is missing, and nothing is uploaded. The type and the flag are what a key states of itself, and software can make a key that states both: the check proves that a key of `main`'s file signed these bytes, and not that the key is held in hardware, which rests on who may change the file. By [`GOVERNANCE.md`](../GOVERNANCE.md) the maintainer approves each change to the signers' file. It is a held path, but GitHub waits for that approval only where someone else opened the change, and no check yet refuses a change to it that no key of `main`'s file signed.

To sign the development build of `<commit>`, with the key's file or its handle in `<key>`, at a terminal (for a key in a Mac's Secure Enclave, with `SSH_SK_PROVIDER=/usr/lib/ssh-keychain.dylib` set, the system's own library by which `ssh-keygen` reaches it):

```sh
commit=<commit>
gh release download "dev-$commit" --repo multistable/firstorder --dir "dev-$commit"
(cd "dev-$commit" && sha256sum --check SHA256SUMS)
for wheel in "dev-$commit"/*.whl; do
  gh attestation verify "$wheel" --repo multistable/firstorder \
    --signer-workflow multistable/firstorder/.github/workflows/dev-build.yml \
    --source-ref refs/heads/main --source-digest "$commit"
done
printf 'firstorder release v1\nrepository multistable/firstorder\ncommit %s\nsha256sums %s\n' \
  "$commit" "$(sha256sum "dev-$commit/SHA256SUMS" | cut -d' ' -f1)" > approval
ssh-keygen -Y sign -f <key> -n firstorder-release approval     # writes approval.sig; touch the key
ssh-keygen -Y verify -f .github/allowed_signers -I <login> -n firstorder-release -s approval.sig < approval
base64 < approval.sig | tr -d '\n'                                # the signature, on one line
```

The last line prints what the upload takes as `-f signature=…`. A signature is good for that commit and those bytes alone. Given again, after a run cut short, it uploads only the wheels that PyPI does not hold yet, and never other bytes.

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

`uv lock` writes one entry for each address, with its hash and its marker, and `uv sync` refuses a file of other bytes. Every line carries a marker and none names the package alone: a bare `firstorder-cli` is asked of the registry, which resolves it to the placeholder: a pre-release version is not taken unless it is named.

A development build that PyPI holds is taken by its exact version instead, `"firstorder-cli==<version>"`, in PyPI's spelling: `uv lock` writes each wheel's hash, and an exact pre-release version is taken where a bare name would resolve to the placeholder.

## On a laptop

```sh
uv run --no-project packaging/package.py check            # the producer's own cases; a line for each
uv run --no-project packaging/package.py check --charts   # whether a merge can pack each chart of `charts/`, and this page links it
```

`cargo xtask verify` runs both, with the `uv` that [`tools/xtask/tools.toml`](../tools/xtask/tools.toml) pins: the cases on the Python that [`release.toml`](release.toml) names, and the check of the charts, which `--fast` runs too, on the one that the tools of [`python/`](../python/AGENTS.md) run on. The first is fetched inside `verify`, through `uv`, on a machine's first run, and `uv` holds the download to its sum. `cargo xtask doctor` reads the tools and not the Python: it says `0 out of place` on a machine that has not fetched it yet, and a first run with no network ends with `uv`'s own message.

To pack the wheel of a Mac on Apple silicon, as the workflow does:

```sh
cargo xtask doctor --install   # the pinned tools, cargo-about among them
export PATH="$PWD/target/tools/bin:$PATH"   # the pinned Node and pnpm, which build the app's pages
pnpm --dir ui install --frozen-lockfile
pnpm --dir ui --recursive run build
cargo build --locked --release --package firstorder --target aarch64-apple-darwin
uv run --no-project packaging/package.py notices --out target/notices
uv venv --python "$(uv run --no-project packaging/package.py runtime python)" target/wheel-env
uv pip install --python target/wheel-env --require-hashes --only-binary :all: -r packaging/wheel/build.txt
target/wheel-env/bin/python -I packaging/package.py platform --target aarch64-apple-darwin \
  --binary target/aarch64-apple-darwin/release/firstorder --notices target/notices --out target/wheels
```

`package.py notices` writes the notices, each platform's crates, and the sums of what they were written from, into `target/notices`: it is how the notices reach a wheel that is packed here. Run it again after `Cargo.lock` or a file of `notices/` changes, after the pages are built again, and after a manifest changes what the program links: the last command refuses notices written from another, and asks cargo for the target's crates again, so it runs where `cargo` does. It prints the wheel that it wrote. `uv run --no-project packaging/package.py check-wheel --notices target/notices <wheel>` checks one again, against the notices of that folder, which it holds to this checkout by their sums.
