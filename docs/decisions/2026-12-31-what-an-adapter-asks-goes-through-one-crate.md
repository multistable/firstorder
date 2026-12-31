# What an adapter asks of an outside system goes through one crate, over the client of HTTP that the program holds already

Status: accepted

## Context

- Each adapter that asked an outside system over HTTP had a client of its own, with bounds of its own. Landing's gave each part of an answer 30 seconds, and the whole none, so an answer that came a byte at a time never met the bound; and nothing bounded how many bytes it read into memory.
- `octocrab`, the library by which landing asked GitHub, bounds each connection, read and write, and neither the whole of a call nor its bytes (outside this repository: 0.55.6, `src/lib.rs`, `set_read_timeout`). Landing asked one question by it, a bare `GET`.
- The program holds a client of HTTP and of TLS already, `hyper-util`'s over `hyper-rustls`, which `octocrab`'s client, the AWS SDK's and access's adapter's build on. It follows no redirect, keeps no cookie and reads no proxy's address, and it sends a question again by itself only on a connection that it kept, which one setting turns off (outside this repository: `hyper-util` 0.1.22, `src/client/legacy/client.rs`).

## Decision

- **One crate of `utils`, [`crates/utils/outward`](../../crates/utils/outward/AGENTS.md), asks what a context's adapter has to ask of an outside system over HTTP,** and the adapter keeps what the call means. A question has no default, so that one that leaves out its longest wait, or its greatest answer, does not compile; how great each is is the caller's word.
- **What stays outside it, each for a reason of its own:** the AWS SDK asks by its own client; the fetch of a build of Postgres is a long download, bounded at each part, which goes by a proxy where the environment names one, as [its record](2026-12-27-one-makers-builds-of-postgres-pinned-by-digest.md) decided; the command line's client asks a server of firstorder's own; and access's adapter, which asks an issuer by a client of its own, moves in a change of its own.
- **It is built on `hyper-util`'s client over `hyper-rustls`,** with a bound of ours around the whole and a count of ours of the bytes. No connection is kept, and no question is sent again by itself. A redirect is followed once, on the server that was asked, for a `GET`, and only where the caller says so.
- **Landing asks GitHub through it,** and keeps `octocrab` for the check of a delivery's signature.
- **`hyper-rustls` has a line in [`deny.toml`](../../deny.toml), and so has `ureq`,** the client of HTTP that the command line's client and the fetch of a build of Postgres name, so that a check refuses the next crate that names either. A client over another library is held by review.

## Alternatives

- **`reqwest`.** Refused: it can bound the whole of a call, and by default does not, and it has no bound for the bytes of an answer, so the count would be ours all the same. By default it follows ten redirects, to any server, and takes the machine's proxies (outside this repository: 0.13.5, `src/redirect.rs` and `src/async_impl/client.rs`), and each such default is one to know of and to change, in every release. It would be one more client in the program, over the same two libraries.
- **Handing `octocrab` our client, as the service that it asks through.** Refused while landing asks one bare question: it takes an adapter, of about 40 lines by estimate, and why a question had no answer would come back inside an error of the library's, to be cast out of it. It is what to write once landing needs a call that the library models.
- **Bounds in each adapter, held by review.** Refused: that is how one came to have none around the whole of a call, and none on its bytes.
- **The calls to addresses that strangers register, through the same crate.** Refused: those are checked for where they lead before anything is sent, as [the record of public events](2026-12-23-public-events-are-a-projection-of-the-log.md) decided. This crate goes where a name leads.

## Consequences

- Each question opens a connection of its own, and pays for its handshake.
- `octocrab` with no client of its own takes 22 packages out of `Cargo.lock`, `reqwest` and a second crypto library among them.
- An answer that is later or longer than its caller's bound is a failure, where before it was read.
- A redirect to another server, or a second one, is the answer, which landing cannot read as a pull. Before, landing followed up to 20, to any server (outside this repository: `octocrab` 0.55.6, `src/lib.rs`, and `tower-http` 0.6.11, `src/follow_redirect/policy/limited.rs`).
- What is asked through this crate goes to the outside system directly: where the only way out is a proxy it reaches none, until an option says so.
- Held by the crate's tests, [`crates/utils/outward/tests/outward/`](../../crates/utils/outward/tests/outward/main.rs), for its two bounds, the connection of each question's own and the redirect; by landing's, [`failures.rs`](../../crates/contexts/landing/infrastructure/tests/infrastructure/failures.rs), for the two bounds that landing gives; by MAP-006, through the two lines of `deny.toml`; and by review, that no adapter asks by a client over another library, and that this crate goes by no proxy.
