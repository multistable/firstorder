A store of objects, each by its key, which decides nothing and knows no part of the program: put, which overwrites or creates only where the key is absent; get; head; list, in the order of the keys; and delete; in memory and in a folder of the machine's, with an empty folder for each test.

The crate `objects/`, the package `firstorder-objects`, of the row `utils`, whose [hub](../AGENTS.md) its rules join. One trait, `Objects`, and its stores, each held to one suite. Why every store of objects stands behind this one interface, named for what the program needs: [the record](../../../docs/decisions/2026-12-23-one-forge-and-one-cloud-behind-ports.md). How each store answers the five calls, and why: [the record](../../../docs/decisions/2026-12-25-a-store-of-objects-creates-only-where-absent-and-never-encodes-a-key.md).

## Rules

- **A put overwrites, or creates only where the key holds no object, and no call replaces an object only where it is unchanged,** so that whatever is built on a store runs on every store alike: a folder can create where absent and do no more. Held by the trait, which has no such call, and by review.
- **What a key does not hold, and a create that finds its key taken, are answers, never a [`Failure`](src/failure.rs); a delete of a key that holds nothing is no failure, and says nothing more,** since a bucket answers a delete the same either way. Held by the suite's clauses in [`puts.rs`](tests/objects/suite/puts.rs) and [`reads.rs`](tests/objects/suite/reads.rs).
- **No caller holds an object at a key and another under it, as at `log/a` and `log/a/b`, and what a store does there is its own,** since a store on an object service holds both and could refuse them only by listing before every write. Held by review, of whatever makes keys; a folder's answers there are [`Folder`](src/folder.rs)'s, and its tests'.
- **A listing takes a prefix of text, which may end inside a segment, and answers in the order of the keys' bytes, on every store,** since a reader takes the first key that a listing gives, and the library promises no order. Held by the clauses of [`lists.rs`](tests/objects/suite/lists.rs).
- **A key is read once from its text, never encoded,** so that it is the same text and sorts alike on every store, and no key's text climbs out of where a store keeps its objects. Held by [`key.rs`](tests/objects/key.rs).
- **A folder's get, head and put fail where a key's name is neither a file nor a folder, as a link is, and its listing leaves that key out,** so that no call follows a link that another program put at a key's name. A link in a folder above a key's name, and one put there between the store's look and its read or write, is followed and not held: the folder is its machine's own, and the store defends it against no other program that writes there. Held by [`Folder`](src/folder.rs)'s tests in [`folder.rs`](tests/objects/folder.rs).
- **A folder's write that dies leaves its file of a write in flight, named for the key with `#` and a number, which no call lists, reads or removes, and which keeps the folder that holds it from being an object's name,** since only a person knows that no write is still in flight: a person removes such a file while nothing writes to the folder. Held by review: no store sweeps them.
- **Every store is held to one suite: a function for each clause, under [`tests/objects/suite/`](tests/objects/suite.rs), which each store's tests call, a test for each clause,** as each of a context's stores is held to the suite of the trait that it implements. Held by review, for a clause that a store's tests do not call.
- **The crate re-exports no name of the object-store library,** so that what reaches a store past it is the five calls. Which crates may name the library: MAP-006. Held by review, for a name handed on.

## Map

<!-- begin generated map -->
<!-- end generated map -->
- [`src/objects.rs`](src/objects.rs): `Objects`, the five calls; `Mode`, how a put writes; `Put`, what it did; `Size`.
- [`src/key.rs`](src/key.rs): `Key`, and `NoKey`, why a text is none. [`src/failure.rs`](src/failure.rs): `Failure`.
- [`src/memory.rs`](src/memory.rs): `Memory`, a store in memory. [`src/folder.rs`](src/folder.rs): `Folder`, a store in a folder of the machine's. [`src/through.rs`](src/through.rs): the five calls through any store of the library, written once for every store.
- [`src/test_folder.rs`](src/test_folder.rs): `TestFolder`, an empty folder for each test.

## Language

Owns:

- **store (of objects)**: what keeps objects, each under its key, and answers the five calls of `Objects`: `Memory` keeps them in memory, and `Folder` in a folder of the machine's, each object a file whose path from the folder is its key. Another sense than a context's store, which keeps its records in a database.
- **object (of a store)**: the bytes that a store keeps under one key, written whole and read whole. Another sense than a configured object of the published language, which a store of objects never names.
- **key (of an object)**: the name under which a store keeps one object, `Key`: segments joined by `/`, 1024 bytes in all; `NoKey` says that a text is none. Another sense than the key (of a database) that [`pg/`](../pg/AGENTS.md) owns.
- **segment (of a key)**: one part of a key between its `/`s: lower-case letters, digits, `-`, `_` and `.`, never `.` or `..` alone, and 240 bytes at most (`Key::LONGEST_SEGMENT`).
- **put (of an object)**: the call that writes an object whole under its key, as an overwrite or a create (`Mode`), and answers whether it wrote it (`Put`): written, or present.
- **overwrite**: a put that replaces the object that its key holds, if it holds one (`Mode::Overwrite`).
- **create (of an object)**: a put that writes only where its key holds no object, so that of two creates of one key at once one writes (`Mode::Create`). Another sense than the create that [the board's page](../../../docs/spec/board.md) owns.
- **present**: what a create answers where its key held an object already and it changed nothing (`Put::Present`): a lost race, and no failure.
- **head (of an object)**: the call that answers the size of the object that a key holds (`Size`), or none. Another sense than the board's head (of the log).
- **prefix (of a listing)**: the text that every key a listing answers begins with, which may end inside a segment. Another sense than the board's prefix (of a board).
- **failure (of a store of objects)**: why a store did not do what it was asked (`Failure`): one case, which keeps what the store, or the object-store library under it, said; a key that holds no object, and a create that finds its key taken, are never one. Another sense than the failure (of Postgres) that [`pg/`](../pg/AGENTS.md) owns.
- **test folder**: an empty folder of its own for one test, `TestFolder`, under the machine's folder for temporary files, which the test reaches as a store, or gives a file or a link as another program would, and which is removed with all that it holds when it drops; so a test of a folder names nothing of the machine, as TEST-002 asks.

Reads from the machine: folder, file and link, in its own sense.

Never says: lane; ledger; port, which is a trait of a context's layer `ports`, and adapter, which implements a port: say store (of objects).

## Commands

```sh
cargo test --package firstorder-objects  # the crate's tests
```
