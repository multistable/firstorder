# The map

How [`crates/map.toml`](../../../../crates/map.toml) is read, what the check `map` holds every crate to, how a crate is added, and what to do about a finding. Open this before you add a crate or an import, and when a finding names MAP-001, MAP-002 or MAP-006.

## How the map is read

The map opens with three lists, each from the top down: the rows, the contexts, and the layers of a context. A name is listed there before it has code, and only what has code has a folder.

| Key | Of | What it says |
|---|---|---|
| `says` | a row, a context, a layer | what it holds, in one sentence. A crate that the sentence does not describe is in the wrong place |
| `holds` | a row | `crates`, a folder for each crate; `itself`, the row is one crate; `contexts`, a folder for each context, which holds the layers |
| `may_import` | a row | the rows that its crates may import. A row names itself where its crates may import one another |
| `may_import` | a context | the contexts that it may reach |
| `may_import` | a layer | layers of its own context, rows, and a single crate of a row by its path |
| `tests_may_import` | a layer | layers of its own context that its tests alone may import besides, under `[dev-dependencies]`. A crate that a manifest names for its code as well is the code's import |
| `reaches` | a layer | the layers that it may import of a context that its own may reach |

Where the row `contexts` allows more than a layer does, the layer's list holds.

A map that names what it does not list, or lets a row or a context import one above it, is refused before any crate is judged. Such a finding is named `map`.

## A crate's folder is its place

**A crate stands in the folder that the map gives it, and its package is named for that folder,** so that a path says what a crate may do.

The first comment of the map says which folder a crate stands in, for each place. The package is `firstorder-` and the words of the folder below its row, joined by `-`; a row that is one crate carries the row's name, the program is `firstorder`, and a tool of `tools/` carries its folder's name. A finding of MAP-002 names the package that the folder asks for.

Exemplar: [`crates/cli/cli/Cargo.toml`](../../../../crates/cli/cli/Cargo.toml) names `firstorder-cli`, and [`crates/wire/Cargo.toml`](../../../../crates/wire/Cargo.toml) names `firstorder-wire`.

Held by MAP-002, whose finding stands at the manifest's `name`, or at its first line where the folder is no place of the map. MAP-002 also refuses a crate below `crates/` that is no member of the workspace, at its manifest's first line, since no check would build it, test it or hold it to the map.

## What a crate may import

**Imports run downward only.** The check reads every dependency that a manifest names by a path: for the crate's code, for its build and for its tests. So a test may not import what its crate may not, but for the layers that the map's `tests_may_import` names for its layer. The tests of an `application` may import the `infrastructure` of their own context, under `[dev-dependencies]`, so that a use case is run against the adapter that it will meet: [the record](../../../../docs/decisions/2026-12-20-the-tests-of-an-application-may-import-its-own-infrastructure.md) says why, and the comment above the layers in the map says what cargo counts as a crate's tests there.

| From | To | It is allowed where |
|---|---|---|
| a crate of a row | a crate of a row | the importer's row lists the other row |
| a crate of a row | a layer of a context | the importer's row lists `contexts`: `hosts` alone does |
| a layer | a crate of a row | the layer lists the row, or that crate by its path, and the row `contexts` lists the row |
| a layer | a layer of its own context | the layer lists it; or, for its tests alone, its `tests_may_import` does |
| a layer | a layer of another context | its context lists the other, and its own `reaches` lists that layer: [`across-contexts.md`](across-contexts.md) |

Three things are refused wherever they stand: an import of a tool of `tools/`, which is no part of the program; an import of a crate that is no member of the workspace, which no check judges; and a `[patch]` or a `[replace]` in the root manifest, which puts another crate in the place of one. A tool is held to its name alone, and may import any crate.

Held by MAP-001, whose finding stands at the line of the manifest that names the import.

## The crates that name a driver

**A driver is named only by the crates that its line lists,** so that no second way to an outside system comes in unseen. [`deny.toml`](../../../../deny.toml) lists each driver under `[bans]`, and a driver whose line lists no crate is refused everywhere. A driver may have several, by design, and its line's reason says which: a database's are its `infrastructure` crates and the one crate of `utils` that they share, since a crate that uses a driver's macros needs a dependency under the driver's name. [The record](../../../../docs/decisions/2026-12-20-a-driver-is-named-by-the-crates-that-its-line-lists.md) says why, and what was refused. A crate is added to `wrappers` of its driver's line, in the form that the comment above the list gives, in the change that adds the crate.

Held by MAP-006, in the check `dependencies`. That each crate listed is one that its line's reason allows is held by the two reads.

## Adding a crate

1. **See that it passes.** [`placing.md`](placing.md) says what a crate shows before it exists, and gives its place.
2. **See that the map lists the place, and lets its importers import it.** A row, a context or a layer that the map lacks is a change to the map, in a pull request of its own. So is the line that lets a layer of a context import a crate of `utils`: a layer's list names such a crate by its path, as the list of `infrastructure` does, and no layer lists the row whole. That line lands ahead of the code.
3. **Write the manifest** in the form of [`crates/cli/cli/Cargo.toml`](../../../../crates/cli/cli/Cargo.toml): the licence line, the `name` that the folder gives, a `description` in one sentence, every other key of `[package]` from the workspace, and `[lints]` with `workspace = true` and nothing else.
4. **Write the root,** the crate's `lib.rs`: the licence line, then `//!` whose first sentence says what the crate is. [`inside-a-crate.md`](inside-a-crate.md) says what else a root holds.
5. **List it** in `members` of the root [`Cargo.toml`](../../../../Cargo.toml). Where another crate will import it, give it a line under `[workspace.dependencies]`, by the word of its folder, as `cli` and `wire` have. An importer then writes `<word>.workspace = true`. One goes by its package's name instead, `firstorder-http`, which code imports as `firstorder_http`: `http` is a crate from outside.
6. **Build once,** with `cargo build`, and commit `Cargo.lock` with the change. The checks run cargo with `--locked`, and fail until the lock file names the crate.
7. **Run `cargo xtask verify --fast`.**

LINTS-001 holds the `[lints]` of the manifest, and MAP-002 the name.

## A crate from outside the workspace

- **Ask first whether it is a driver:** a library that speaks to an outside system. A driver has a line in `deny.toml`, which lists the crates that name it, as above.
- **Take the fewest features.** Write `default-features = false`, and name each feature that the code needs. Where a feature, or the crate, needs a reason, the reason stands in a comment above it: read [`crates/wire/Cargo.toml`](../../../../crates/wire/Cargo.toml) and the comment on `serde_json` in the root manifest.
- **What only tests need goes under `[dev-dependencies]`,** with its reason, as `jsonschema` does in [`crates/hosts/firstorder/Cargo.toml`](../../../../crates/hosts/firstorder/Cargo.toml).
- **It comes from crates.io, under a licence that `[licenses]` of `deny.toml` allows.** No git dependency, and no other registry. A new licence is a change to `deny.toml`, with its reason beside it.

The check `dependencies` holds the source, the licence and the crates that name a driver. The features and the reasons are held by review.

## Reading a finding

`cargo xtask map` prints the findings of the map alone, and `cargo xtask explain MAP-001` says why the rule holds. A finding of MAP-001 says which import is refused, and names the list of the map that refuses it. What to do follows from that list:

- **A row's list.** A row imports the rows that its list names, and no other, whether they stand above it or below it: `cli` may not import a context. Write what the crate needs inside it, or move what both need to a row that both may import. What a list leaves out, the host joins.
- **A layer's list.** Where `application` or `domain` needs what only an adapter can do, turn the import round with a port: [`ports-as-one-value.md`](../../../patterns/ports-as-one-value.md). A crate of `utils` that the list lacks enters it first, as the second point of *Adding a crate* says.
- **A context's list, or a layer's `reaches`.** [`across-contexts.md`](across-contexts.md) says how one context asks another.
- **A tool, or a crate that is no member of the workspace.** Take the import of a tool out. List the other crate in `members`, where it stands at a place of the map.

A finding of MAP-002 says one of three things. The crate stands at no place of the map: move it to the folder of its row, or of its context and layer. Its package has another name than its folder gives it, which the finding names: name it so, or move it to the folder that its name is of. Or it is no member of the workspace: list its folder in `members` of the root `Cargo.toml`, or take the crate away.

**A finding of the map is never answered by a change to the map in the pull request that it would let through,** and never by moving a crate to a row or a layer whose sentence does not describe it. Where the map is what is wrong, it changes first, in a pull request of its own, ahead of the code.
