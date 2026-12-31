# A call to an outside system goes through one crate, over the client of HTTP that the program holds already

Status: accepted

## Context

- Each adapter that called an outside system had a client of its own, with bounds of its own. Landing's gave each part of an answer 30 seconds, and the whole none, so an answer that came a byte at a time never ended it; and nothing bounded how many bytes it read into memory.
- `octocrab`, the library by which landing asked GitHub, bounds each connection, read and write, and neither the whole of a call nor its bytes (outside this repository: 0.55.6, `src/lib.rs`, `set_read_timeout`). Landing asked one question by it, a bare `GET`.
- The program holds a client of HTTP and of TLS already, `hyper-util`'s over `hyper-rustls`, which `octocrab`, the client of AWS and access's adapter build on. It follows no redirect, keeps no cookie and reads no proxy's address, and it sends a question again by itself only on a connection that it kept, which one setting turns off (outside this repository: `hyper-util` 0.1.22, `src/client/legacy/client.rs`).

## Decision

- **One crate of `utils`, [`crates/utils/outward`](../../crates/utils/outward/AGENTS.md), makes a call to an outside system over HTTP,** and the adapter keeps what the call means. A question has no default, so that one with no longest wait, or no greatest answer, does not compile.
- **It is built on `hyper-util`'s client over `hyper-rustls`,** with a bound of ours around the whole and a count of ours of the bytes. No connection is kept, and no question is sent twice.
- **Landing asks GitHub through it,** and keeps `octocrab` for the check of a delivery's signature.
- **`hyper-rustls` has a line in [`deny.toml`](../../deny.toml),** so that a check refuses the next client that is written beside this one.

## Alternatives

- **`reqwest`.** Refused: it bounds the whole of a call, and not the bytes of its answer, so the count would be ours all the same. By default it follows ten redirects, to any server, and takes the machine's proxies (outside this repository: 0.13.5, `src/redirect.rs` and `src/async_impl/client.rs`), and each such default is one to know of and turn off, in every release. It would be one more client in the program, over the same two libraries.
- **Handing `octocrab` our client, as the service that it asks through.** Refused while landing asks one bare question: it takes an adapter of about 40 lines, and why a question had no answer would come back inside an error of the library's, to be cast out of it. It is what to write once landing needs a call that the library models.
- **Bounds in each adapter, held by review.** Refused: that is how one came to have none.
- **The calls to addresses that strangers register, through the same crate.** Refused: those are checked for where they lead before anything is sent, as [the record of public events](2026-12-23-public-events-are-a-projection-of-the-log.md) decided. This crate goes where a name leads.

## Consequences

- Each question opens a connection of its own, and pays for its handshake.
- `octocrab` with no client of its own takes 22 packages out of `Cargo.lock`, `reqwest` and a second crypto library among them.
- An answer that is later or longer than its caller's bound is a failure, where before it was read.
- The program reaches an outside system directly: whoever runs it where the only way out is a proxy cannot, until an option says so.
- Held by the crate's tests, [`crates/utils/outward/tests/outward/`](../../crates/utils/outward/tests/outward/main.rs), by landing's, [`failures.rs`](../../crates/contexts/landing/infrastructure/tests/infrastructure/failures.rs), and by MAP-006, through the line of `deny.toml`.
