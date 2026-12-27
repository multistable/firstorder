A Postgres server on a person's own machine, which decides nothing and knows no part of the program.

The crate `postgres-server/`, the package `firstorder-postgres-server`, of the row `utils`, whose [hub](../AGENTS.md) its rules join. It is no client of Postgres: that is [`pg/`](../pg/AGENTS.md). It gets the server's programs, and starts none: `Archive::of` names the archive of the build for a machine, and `Archive::unpacked` answers the build's folder in the cache folder that its caller gives, fetching, checking and unpacking the archive where that folder does not stand. Why one maker's builds, each pinned in this source, and what was refused: [the record](../../../docs/decisions/2026-12-27-one-makers-builds-of-postgres-pinned-by-digest.md).

## Rules

- **An archive is checked by its size and then its SHA-256, both pinned in [`builds.rs`](src/builds.rs), before anything in it is listed or unpacked, whether it was fetched now or kept,** so that no byte that the maker did not publish is read as an archive. One that does not fit is refused and not kept. Held by [`fetch.rs`](tests/postgres-server/fetch.rs), [`cache.rs`](tests/postgres-server/cache.rs) and [`entries.rs`](tests/postgres-server/entries.rs).
- **Every build is one maker's, taken at the address of one release and from nowhere else, and the six are pinned together, one for each value of [`Platform`](src/platform.rs),** so that no machine is given another's, and no setting and no answer from the network names another. A new release is six names, six sizes and six digests, read from the maker's listing in one change. Held by [`builds.rs`](tests/postgres-server/builds.rs), which writes the listing out again; by review, for a second maker, or a setting that would name one.
- **On Linux the build is chosen by the C library whose loader stands on the machine, never by the one that this program was compiled for,** since a program linked to its C library whole runs beside either. `Platform::here` takes the operating system and the processor that the program was compiled for, and looks on the machine for the loader alone; so a program that an emulator runs is given the build for the processor that it was compiled for. Where both loaders stand it is glibc's build: a machine that runs glibc and holds musl's loader to build for it is the common case, and glibc's programs do not start under musl's. Not tried: a musl system with a layer for glibc's programs, which has a loader at glibc's path, and may be given a build that does not start. Such a machine needs the address of a server in the build's place, which is the caller's to offer; no caller stands today. Held by [`platform.rs`](tests/postgres-server/platform.rs); what `Platform::here` reads is held by review.
- **A kept archive and a build's folder each take their name in one move, once they are whole,** so that a fetch or an unpacking that was cut off is never taken for either, and two calls at once need no lock. That is of a call that ends or is killed. A machine that stops is another case: nothing is flushed to its disk before the move, so a build's folder may stand there not whole, and is then taken for one; a kept archive is checked again. What a killed call leaves is its scratch folder, which no call reads or removes. Held by [`fetch.rs`](tests/postgres-server/fetch.rs) and [`cache.rs`](tests/postgres-server/cache.rs).
- **A build's folder that stands is answered as it is, with nothing asked of a host and nothing checked again.** A person who doubts it removes it, and the kept archive is unpacked again. Held by [`cache.rs`](tests/postgres-server/cache.rs).
- **An archive with one entry that could leave its own folder, or that is no file, folder or link, is refused whole:** a path or a symbolic link that holds `..` or begins at the root, a hard link to a file outside, and a folder of its own that is no folder. The library that unpacks leaves out a path that holds `..` without a word, writes one that begins at the root as if it did not, and writes a symbolic link wherever it leads, so [`unpack.rs`](src/unpack.rs) judges each entry first. Held by [`entries.rs`](tests/postgres-server/entries.rs).
- **An archive is asked for over HTTPS alone, wherever its host leads, with no credential, and by the proxy that the environment names, where its address reads as one,** since a person behind one has no other way out. Held by [`fetch.rs`](tests/postgres-server/fetch.rs) for the first address, and by [`proxy.rs`](tests/postgres-server/proxy.rs) for a proxy of HTTP or of SOCKS that the test hands over; for where a host leads, for the environment's proxy and for the bounds on a silent host, by review.
- **A failed fetch is said in this crate's own words, and with none of the HTTP library's,** since a proxy's address may hold a name and a password, and an error of the library's may hold a part of that address. The crate logs nothing. Held by [`proxy.rs`](tests/postgres-server/proxy.rs), for the ways of failing that its scenario lists, and for the lines that the library logs in them; for the others, as a silent host, a name that is not found, a proxy that is itself asked over HTTPS and a host that leads to plain HTTP, by review.
- **No test runs a program of an archive, or asks a host past the loopback address:** each serves a small archive that it makes. Held by review.

## Map

<!-- begin generated map -->
<!-- end generated map -->
- [`src/archive.rs`](src/archive.rs): `Archive`, and the way from its address to its folder. [`src/builds.rs`](src/builds.rs): the six pinned builds.
- [`src/platform.rs`](src/platform.rs): `Platform`, a `System` and a `Processor`; `NoBuild`, why a machine has none.
- [`src/fetch.rs`](src/fetch.rs): the one request, and why it failed. [`src/unpack.rs`](src/unpack.rs): each entry judged, then the unpacking. [`src/scratch.rs`](src/scratch.rs): a call's own folder.
- [`src/failure.rs`](src/failure.rs): `NotUnpacked`, why an archive was not unpacked.
- Under the feature `testing`: [`src/test_cache.rs`](src/test_cache.rs), `TestCache`; [`src/test_archive.rs`](src/test_archive.rs), `packed` and its `TestEntry`; [`src/test_host.rs`](src/test_host.rs), `TestHost` and its `Answer`.

## Language

Owns:

- **build (of Postgres)**: Postgres's programs and what they read, compiled by one maker for one platform.
- **maker**: who compiles and packs the builds, and publishes them as releases: the project whose address [`builds.rs`](src/builds.rs) names.
- **platform**: what a build is made for: an operating system, with its C library on Linux, and a processor (`Platform`).
- **archive (of a build)**: the one file, `.tar.gz`, in which the maker packs a build, as one folder of the archive's own name without that ending (`Archive`). It *fits* where its size and its digest are those pinned here.
- **digest (of an archive)**: its SHA-256, as 64 lower-case hexadecimal digits (`Archive::digest`).
- **loader**: on Linux, the file that starts a program and loads the C library that it was made for, at the one path that such programs name (`NoBuild::Loader`).
- **cache folder**: the folder that the caller gives, in which archives are kept as they were fetched, and builds stand unpacked, the programs of each in `<cache folder>/<the archive's name without its ending>/bin/`.
- **scratch folder**: a folder of one call's own inside the cache folder, in which what is not whole yet stands.
- **stray (entry)**: an entry for which an archive is refused (`NotUnpacked::Stray`).
- **test cache**: an empty cache folder of its own for one test, removed when it drops (`TestCache`); so a test names nothing of the machine, as TEST-002 asks.
- **test host**: a host of one test's own on the loopback address, which serves one archive as the test says, or is the proxy on the way to it (`TestHost`).

Reads from Postgres: server, in Postgres's own sense. Reads from tar: entry, link and hard link.

Never says: lane; ledger.

## Commands

```sh
cargo test --package firstorder-postgres-server  # the crate's tests: the platform, the six pinned builds, the fetch, a proxy, the cache and an archive's entries
```
