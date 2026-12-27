A Postgres server on a person's own machine, which decides nothing and knows no part of the program.

The crate `postgres-server/`, the package `firstorder-postgres-server`, of the row `utils`, whose [hub](../AGENTS.md) its rules join. It is no client of Postgres: that is [`pg/`](../pg/AGENTS.md). It holds which build of Postgres a machine takes, and what that build's archive must be: `Platform::here` reads the machine, and `Archive::of` names the archive. It fetches none yet, and starts none.

## Rules

- **The six builds are pinned together in [`builds.rs`](src/builds.rs), of one release of the maker's, each by its name, its size and its SHA-256, and each value of [`Platform`](src/platform.rs) has one,** so that no machine is given another's. A new release is six names, six sizes and six digests, read from the maker's listing in one change. Held by [`builds.rs`](tests/postgres-server/builds.rs), which writes the listing out again.
- **On Linux the build is chosen by the C library whose loader stands on the machine, never by the one that this program was compiled for,** since a program linked to its C library whole runs beside either. Held by [`platform.rs`](tests/postgres-server/platform.rs); that `Platform::here` asks the machine that it runs on is held by review.

## Map

<!-- begin generated map -->
<!-- end generated map -->
- [`src/platform.rs`](src/platform.rs): `Platform`, a `System` and a `Processor`; `NoBuild`, why a machine has none.
- [`src/archive.rs`](src/archive.rs): `Archive`. [`src/builds.rs`](src/builds.rs): the six pinned builds.

## Language

Owns:

- **build (of Postgres)**: Postgres's programs and what they read, compiled by one maker for one platform.
- **maker**: who compiles and packs the builds, and publishes them as releases: the project whose address [`builds.rs`](src/builds.rs) names.
- **platform**: what a build is made for: an operating system, with its C library on Linux, and a processor (`Platform`).
- **archive (of a build)**: the one file, `.tar.gz`, in which the maker packs a build, as one folder of the archive's own name without that ending (`Archive`).

Reads from Postgres: server, in Postgres's own sense.

Never says: lane; ledger.

## Commands

```sh
cargo test --package firstorder-postgres-server  # the crate's tests: the platform that a machine is, and the six pinned builds
```
