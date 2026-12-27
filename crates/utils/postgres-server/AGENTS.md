A Postgres server on a person's own machine, which decides nothing and knows no part of the program.

The crate `postgres-server/`, the package `firstorder-postgres-server`, of the row `utils`, whose [hub](../AGENTS.md) its rules join. It is no client of Postgres: that is [`pg/`](../pg/AGENTS.md). `Server::start` starts a server in the folders that its caller gives, fetching, checking and unpacking the build where the cache folder holds none, and the server ends as its value drops. Why one maker's builds, each pinned in this source, and what was refused: [the record](../../../docs/decisions/2026-12-27-one-makers-builds-of-postgres-pinned-by-digest.md).

## Rules

- **A server is a child of its caller, on a socket that this user alone can open, with no port, no password and nothing of the caller's environment,** so that nobody else reaches it and no setting there changes it. What each program is given and says stands in [`programs.rs`](src/server/programs.rs), and is known by memory: no run of a build has proven it. Held by [`server.rs`](tests/postgres-server/server.rs), over stand-ins.
- **Two locks in the data folder say who uses it, and no process id does,** since the system frees a lock however its holders ended. A held `caller.lock` is another caller's: `InUse`. A held `server.lock` is then held by what a killed caller left: a server, which is asked to end and waited for, and never taken over, since it may be of an older build; or a cluster's making, or a server that is not known to be the cluster's, and then it is `InUse`. Held by [`server.rs`](tests/postgres-server/server.rs) and [`leftover.rs`](tests/postgres-server/leftover.rs); that a server has ended before `caller.lock` is let go, by review; that Postgres keeps its standard input, and the lock with it, by nothing yet.
- **A server is asked to end by SIGINT, and never killed,** so that it has nothing to recover, as is known by memory. The signal goes to a child that was not waited for yet, or, while `server.lock` is held, to the process that the cluster's `postmaster.pid` names, if the words that it was started with name this cluster; to nothing else. Held by the same two; that the child was not waited for yet, by review.
- **A data folder of another major version is refused before anything is written in it.** Moving the data is the caller's to say. Held by [`not_started.rs`](tests/postgres-server/not_started.rs).
- **A cluster takes its name in one move, once it is whole and flushed,** so that a making that was cut off is made again. Held by [`server.rs`](tests/postgres-server/server.rs), but for the flush, by review.
- **An archive is checked by its size and then its SHA-256, both pinned in [`builds.rs`](src/builds.rs), before anything in it is listed or unpacked, whether it was fetched now or kept,** so that no byte that the maker did not publish is read as an archive. One that does not fit is refused and not kept. Held by [`fetch.rs`](tests/postgres-server/fetch.rs), [`cache.rs`](tests/postgres-server/cache.rs) and [`entries.rs`](tests/postgres-server/entries.rs).
- **Every build is one maker's, taken at the address of one release and from nowhere else, and the six are pinned together, one for each value of [`Platform`](src/platform.rs),** so that no machine is given another's, and no setting and no answer from the network names another. A new release is six names, six sizes and six digests, read from the maker's listing in one change. Held by [`builds.rs`](tests/postgres-server/builds.rs), which writes the listing out again; by review, for a second maker, or a setting that would name one.
- **On Linux the build is chosen by the C library whose loader stands on the machine, never by the one that this program was compiled for,** since a program linked to its C library whole runs beside either. Where both loaders stand it is glibc's build, for the reason in [`platform.rs`](src/platform.rs). Not tried: a musl system with a layer for glibc's programs, which has a loader at glibc's path, and may be given a build that does not start: `NotRun`. Such a machine needs a server's address in the build's place, which is the caller's to offer; no caller stands today. Held by [`platform.rs`](tests/postgres-server/platform.rs); what `Platform::here` reads is held by review.
- **A kept archive and a build's folder each take their name in one move, once they are whole,** so that a fetch or an unpacking that was cut off is never taken for either, and two calls at once need no lock. That is of a call that ends or is killed. A machine that stops is another case: nothing is flushed to its disk before the move, so a build's folder may stand there not whole, and is then taken for one; a kept archive is checked again. A start answers `NotRun`, which names the folder, where a build does not run. What a killed call leaves is its scratch folder, which no call reads or removes. Held by [`fetch.rs`](tests/postgres-server/fetch.rs) and [`cache.rs`](tests/postgres-server/cache.rs).
- **A build's folder that stands is answered as it is, with nothing asked of a host and nothing checked again.** A person who doubts it removes it, and the kept archive is unpacked again. Held by [`cache.rs`](tests/postgres-server/cache.rs).
- **An archive with one entry that could leave its own folder, or that is no file, folder or link, is refused whole:** a path or a symbolic link that holds `..` or begins at the root, a hard link to a file outside, and a folder of its own that is no folder. The library that unpacks leaves some of these out without a word and writes others, so [`unpack.rs`](src/unpack.rs) judges each entry first. Held by [`entries.rs`](tests/postgres-server/entries.rs).
- **An archive is asked for over HTTPS alone, wherever its host leads, with no credential, and by the proxy that the environment names, where its address reads as one,** since a person behind one has no other way out. A host that `NO_PROXY` or `no_proxy` lists is asked directly. Held by [`fetch.rs`](tests/postgres-server/fetch.rs) for the first address, and by [`proxy.rs`](tests/postgres-server/proxy.rs) for a proxy of HTTP or of SOCKS that the test hands over; for where a host leads, for what the environment names and for the bounds on a silent host, by review.
- **A failed fetch is said in this crate's own words, and with none of the HTTP library's,** since a proxy's address may hold a name and a password, and an error of the library's may hold a part of that address. The crate logs one span for each fetch, at `debug`, which names the archive's host and nothing of a proxy. Held by [`spans.rs`](tests/postgres-server/spans.rs) for the span, and by [`proxy.rs`](tests/postgres-server/proxy.rs) for the ways of failing that it lists and what the library logs in them; for the others, by review.
- **No test here runs a program of a build, or asks a host past the loopback address:** each serves a small archive that it makes, or starts the [stand-ins](src/test_folders/stand-in/bin/postgres). Held by review.

## Map

<!-- begin generated map -->
<!-- end generated map -->
- [`src/server.rs`](src/server.rs): `Server`, its start in order. Its parts, the one signal and `NotStarted` among them: [`src/server/`](src/server). [`src/folders.rs`](src/folders.rs): `Folders`, and `cache_folder`, where a machine keeps every caller's builds.
- [`src/archive.rs`](src/archive.rs): `Archive`, and the way from its address to its folder. [`src/builds.rs`](src/builds.rs): the six pinned builds.
- [`src/platform.rs`](src/platform.rs): `Platform`, a `System` and a `Processor`; `NoBuild`, why a machine has none.
- [`src/fetch.rs`](src/fetch.rs): the one request, and why it failed. [`src/unpack.rs`](src/unpack.rs): each entry judged, then the unpacking. [`src/scratch.rs`](src/scratch.rs): a call's own folder.
- [`src/failure.rs`](src/failure.rs): `NotUnpacked`, why an archive was not unpacked.
- Under the feature `testing`: [`src/test_cache.rs`](src/test_cache.rs), `TestCache`; [`src/test_archive.rs`](src/test_archive.rs), `packed` and its `TestEntry`; [`src/test_host.rs`](src/test_host.rs), `TestHost` and its `Answer`; [`src/test_folders.rs`](src/test_folders.rs), `TestFolders` and its `Leftover`.

## Language

Owns:

- **build (of Postgres)**: Postgres's programs and what they read, compiled by one maker for one platform.
- **maker**: who compiles, packs and publishes the builds: the project whose address [`builds.rs`](src/builds.rs) names.
- **platform**: the operating system, with its C library on Linux, and the processor that a build is made for (`Platform`).
- **archive (of a build)**: the one file, `.tar.gz`, in which the maker packs a build, as one folder of the archive's own name without that ending (`Archive`). It *fits* where its size and its digest are those pinned here.
- **digest (of an archive)**: its SHA-256, as 64 lower-case hexadecimal digits (`Archive::digest`).
- **loader**: on Linux, the file that starts a program and loads its C library, at the one path that such programs name (`NoBuild::Loader`).
- **cache folder**: the folder that the caller gives, in which archives are kept as they were fetched, and builds stand unpacked, each under its archive's name without the ending, its programs in `bin/`.
- **data folder**: the caller's folder for one cluster and the two files of the locks (`Folders::data`).
- **socket folder**: the caller's folder for a running server's socket (`Folders::socket`).
- **leftover**: a server that outlived its caller.
- **stand-in**: a small program of this repository that a test starts in the place of one of a build.
- **scratch folder**: one call's own folder in the cache folder, for what is not whole yet.
- **stray (entry)**: an entry for which an archive is refused (`NotUnpacked::Stray`).
- **test cache**: an empty cache folder of its own for one test, removed when it drops (`TestCache`), as TEST-002 asks.
- **test host**: a test's own host on the loopback address, which serves an archive or is the proxy on the way to it (`TestHost`).

Reads from Postgres: server, cluster and major version. Reads from tar: entry, link and hard link.

Never says: lane; ledger.

## Commands

```sh
cargo test --package firstorder-postgres-server  # the crate's tests
cargo run --locked --package firstorder-postgres-server --example build  # fetches this machine's build
```
