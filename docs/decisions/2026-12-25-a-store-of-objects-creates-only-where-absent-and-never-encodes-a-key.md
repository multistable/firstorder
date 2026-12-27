# A store of objects is reached through object_store, creates only where a key is absent, never encodes a key, and lists in the order of the keys

Status: accepted

## Context

- **That a store of objects answers five calls is decided already.** Objects go through one interface of five calls, put, get, head, list and delete, named for what the program needs, behind which stand a bucket, a folder and memory: [`2026-12-23-one-forge-and-one-cloud-behind-ports.md`](2026-12-23-one-forge-and-one-cloud-behind-ports.md). This record decides through which library the five calls are answered, and what each answers on every store.
- **Where the crate stands.** [`crates/map.toml`](../../crates/map.toml) lets the layer `infrastructure` import `utils/objects`, a single crate of the row `utils`: [`2026-12-23-the-map-names-its-row-of-providers-desks-and-gains-the-context-lake.md`](2026-12-23-the-map-names-its-row-of-providers-desks-and-gains-the-context-lake.md). A driver is named only by the crates that its line of [`deny.toml`](../../deny.toml) lists: [`2026-12-20-a-driver-is-named-by-the-crates-that-its-line-lists.md`](2026-12-20-a-driver-is-named-by-the-crates-that-its-line-lists.md).
- **The library,** outside this repository: `object_store` 0.14.2, under the MIT and Apache-2.0 licences.
  - `src/lib.rs`, `PutMode`: a put overwrites; or creates, and fails where an object is at the path already; or updates, and writes only where the object is still at the version that its caller names.
  - `src/memory.rs`: its store in memory writes in all three modes, and answers a delete of a path that holds nothing with no failure.
  - `src/local.rs`: its store of a folder refuses an update as not implemented (`put_opts`), and writes a create by a hard link, which the file system refuses where the name is taken. It answers a delete of a path that holds nothing with `NotFound` (`delete_location`). It names the file of a write in flight for its path with `#` and a number, and leaves such names out of a listing. It follows symbolic links, those that lead out of its folder too. It says that some file systems take two names that differ only in case for one.
  - `src/lib.rs`, `ObjectStore::list`: a listing goes by whole segments of a path, and the order of what it answers is not guaranteed. `ObjectStore::delete_stream`: a delete of what does not exist fails on some of the library's stores, the folder's among them, and succeeds on others, memory's among them.
  - `src/list.rs`: its listing by a prefix of text, `PaginatedListStore`, is implemented by its stores of the clouds, and not by its folder or its memory. It too promises no order.
  - `src/path/parts.rs`: a segment of its path is percent-encoded where it holds a character that the library does not allow as it is, among them `%`, `#` and every control, and `.` and `..` are encoded whole. A capital is left as it is.

## Decision

- **The library is `object_store` 0.14.2, with no default feature and `fs` alone,** in [`Cargo.toml`](../../Cargo.toml). A store in memory needs no feature. The library's stores of the clouds and `http`, with the client, TLS and bases that they bring, stay out until a store of theirs has its first user, and so does `integration`, the library's own suite, since a store of objects here is held to clauses of its own.
- **One crate names the library:** [`crates/utils/objects`](../../crates/utils/objects/), the package `firstorder-objects`, which the library's line of `deny.toml` lists. It hands on no name of the library, so that what reaches a store past it is the five calls. Another crate that names the library is listed on that line in the change that adds it.
- **A put overwrites, or creates only where its key holds no object, and no call replaces an object only where it is unchanged,** so that whatever is built on a store runs on every store alike: a folder can create where absent and do no more.
  - **A lost race is an answer, never a failure:** a create that finds its key holding an object answers `Present` and changes nothing. Of two creates of one key at once, one writes.
- **What a key does not hold is an answer, never a failure.** A get and a head answer none. A delete leaves its key holding no object, and a delete of a key that held none is no failure and says nothing more, on every store, since the library's stores answer it in two ways, and a store whose delete succeeds either way could say more only by a read before it.
  - Every other failure is one case, `Failure`, which keeps what the store said.
- **A key is read once from its text, and never encoded:** segments joined by `/`, each of lower-case ASCII letters, digits, `-`, `_` and `.`, never `.` or `..` alone, and 240 bytes at most, with 1024 bytes in all.
  - So a key is the same text on every store and sorts alike on each, and no key climbs out of where a store keeps its objects.
  - It holds no character that a store would read in a way of its own: no capital, which a file system that ignores case takes for its lower case; no `#`, which marks a folder's write in flight; no space, `%` or control.
  - A segment's 240 bytes are a file name's 255, less what a folder adds to a file's name while it writes it, before it moves it into place. The 1024 bytes in all are a bucket's longest key.
- **A listing takes a prefix of text, which may end inside a segment, and answers its keys in the order of their bytes, the least first, on every store,** since a reader takes the first key that a listing gives, and the library promises no order. Each store lists under the deepest whole segment of the prefix, keeps the keys that begin with all of it, and sorts them. What a store holds under a name that is no key is left out.
- **One suite holds every store:** a function for each clause, under [`crates/utils/objects/tests/objects/suite/`](../../crates/utils/objects/tests/objects/suite.rs), which each store's tests call with an empty store of their own, a test for each clause, as each of a context's stores is held to the suite of the trait that it implements.
- **Out until its first user:** a store of a cloud, a write in parts, a read of a range, a listing in pages or after a key, the tags and attributes of an object, a copy and a rename.

## Alternatives

- **A put that replaces an object only where it is unchanged.** Refused: the library's folder refuses it, so code that used it would not run on a folder, and a test on a folder would prove nothing of it.
- **The library's own trait, `ObjectStore`, handed to every caller.** Refused: its surface is much wider than the five calls, it offers the update that a folder refuses, its stores answer a delete of nothing in two ways, and it promises no order of a listing.
- **The library's listing by a prefix of text, `PaginatedListStore`.** Refused: its folder and its memory do not implement it, and it promises no order either.
- **A key encoded as the library encodes a path.** Refused: where a key holds a character that the library encodes, as `#` or `%`, the text that a store keeps differs from the key's own, so two keys can sort in another order than their text. And a capital, which the library leaves as it is, would still be taken for its lower case by a folder on a file system that ignores case.
- **A delete that answers whether its key held an object.** Refused: a store whose delete succeeds either way could say so only by a read before the delete, which another writer can race.
- **Every store refusing an object at a key beside another under it, as at `log/a` and `log/a/b`.** Refused: a store on an object service holds both, and could refuse them only by listing before every write, so the promise would be one that such a store cannot keep.

## Consequences

- No caller can replace an object only where it is unchanged: a create where its key is absent is the one write that depends on what a store holds.
- No caller holds an object at a key and another under it, and what a store does there is its own. A folder holds one name as a file or as a folder, so there a put fails and never answers that its key holds an object, a get and a head answer none, and a delete is no failure.
- A folder's get, head and put fail where a key's name is a symbolic link, and its listing leaves that key out. A link in a folder above a key's name, and one put there between the store's look and its read or write, is followed: the folder is its machine's own, and the store defends it against no other program that writes there.
- A folder's write that dies leaves its file of a write in flight, named for the key with `#` and a number, which no call lists, reads or removes, and which keeps the folder that holds it from being an object's name. A person removes such a file while nothing writes to the folder.
- The machine's own limit on a path counts a folder's own path as well as the key, so a put of a long key in a deep folder can fail.
- A listing is read whole, so its cost grows with the keys under its prefix.
- Held by MAP-006, through the line of `deny.toml`; by the crate's tests, in [`crates/utils/objects/tests/objects/`](../../crates/utils/objects/tests/objects/main.rs), each store through the one suite; by the rules of the crate's hub, [`crates/utils/objects/AGENTS.md`](../../crates/utils/objects/AGENTS.md); and by review, for what the crate hands on and what stays out.
