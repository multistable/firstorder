# A person's machine runs one maker's builds of Postgres, each pinned by its digest in the program's source

Status: accepted

## Context

[`2026-12-23-postgres-is-the-one-store-on-every-machine.md`](2026-12-23-postgres-is-the-one-store-on-every-machine.md) decides that the command which runs the whole program on one machine starts Postgres as a child process, fetched once and checked against a digest that the program carries. It does not say whose build that is.

- **Postgres's own project publishes its source.** The ready-made programs that its download pages offer are each system's own packages, or one vendor's installers for macOS and Windows with a zip archive of the programs beside them. None of them is an archive for Linux, and no one source there gives all six platforms an archive that stands in any folder.
- **One project packs Postgres for this use:** `theseus-rs/postgresql-binaries`, an open-source project, publishes for each release of Postgres one archive for each platform, as a folder that can stand anywhere. Its release 17.11.0 has the six that the program pins: macOS, Linux with glibc and Linux with musl, each on Arm and on Intel processors.
- **The program that a person installs on Linux is linked to its C library whole,** and so runs beside either. Postgres's own programs are not, and load the one that they were made for.
- **What is fetched is run** as the person's own user, with all that this user may do.

## Decision

- **The program takes its Postgres from that one maker,** at the address of a release, and from nowhere else.
- **Each build is pinned in the program's source by its name, its size and its SHA-256.** An archive is checked against both before anything in it is read. One that does not fit is refused and not kept. No setting and no answer from the network changes a pin.
- **A new release of Postgres is a change to the program's source,** which replaces the six pins together and is read as any other change. The program never looks for a newer one.
- **The build is chosen by what the program was built for and where it runs:** by the operating system and the processor that the program was built for and, on Linux, by the C library whose loader stands on the machine.
- **The code that fetches, checks and unpacks is the program's own,** over published libraries for HTTP, for the digest and for the archive's format. The request carries no credential, and goes by the proxy that the person's environment names, where it names one.
- **A machine that has no build is told so,** and runs Postgres in a container, or uses the address of a server that it is given.

## Alternatives

- **`postgresql_embedded` 0.22.0, a library from outside that wraps the same maker's archives through `postgresql_archive` 0.22.0.** Refused. It checks an archive against a digest that it fetches from the same place, and takes one unchecked where the release holds none (`postgresql_archive`, `src/repository/github/repository.rs`). It sends a forge's token from the environment with its requests (the same file). It chooses the build, its C library included, by what the program was compiled for (`src/matcher.rs`, `src/configuration/theseus/matcher.rs`), which is wrong for a program that runs beside either C library.
- **Builds of our own.** Refused for now. Six builds, each with its security releases, are a second product to maintain. The pins allow the change later: it would replace addresses and digests, and nothing else.
- **The operating system's packages,** or whatever Postgres the machine has. Refused already by the record above: its version and its sorting are the machine's.
- **The archive inside the program itself.** Refused. It would add eleven to twenty-seven megabytes to a program that a deployment runs with no use for them.
- **A digest that is fetched beside the archive.** Refused. Whoever can replace the one can replace the other.

## Consequences

- The program trusts this maker for what stands in the six archives at the moment that they were pinned, and for nothing later. A release that is changed in place, or an account that is taken over, gives an archive that is refused.
- The pin says that the bytes are the ones that were read. It does not say that they were built from Postgres's source: nobody here has built them again to compare.
- A security release of Postgres reaches a person's machine only with a release of the program, once the maker has published its builds.
- Where the maker's release goes away, a machine that keeps the archive goes on, and a new one takes a container or the address of a server.
- Held by the tests of [`crates/utils/postgres-server/`](../../crates/utils/postgres-server/AGENTS.md), which write the maker's listing out again; by review, for a second maker, or a setting that would name one.
