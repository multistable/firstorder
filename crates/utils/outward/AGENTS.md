A call to an outside system over HTTP: one question and its answer, within a longest wait and a greatest answer that every caller gives.

The crate `outward/`, the package `firstorder-outward`, of the row `utils`, whose [hub](../AGENTS.md) its rules join.

## Rules

- **A question has no default, and each of its fields is its caller's to give,** so that a call that leaves out its longest wait, or its greatest answer, does not compile. How great each is is the caller's word, and no limit of ours stands above it. Held by the examples of `Question` that must not compile, beside their twin.
- **The longest wait is one, around the whole of a call,** from the first look for the server to the last byte of the answer, with a redirect among it, since an answer that goes on coming a little at a time ends no wait that is of each part. Held by [`bounds.rs`](tests/outward/bounds.rs).
- **The bytes of an answer's body are counted as they come, and one past the greatest ends the call;** a head that says more ends it before any of the body is read. The answer's status and headers are kept, since a system that is not well may say so with a long page. Held by [`bounds.rs`](tests/outward/bounds.rs).
- **A question is asked once, on a connection of its own,** since whether to ask again is its caller's, who knows what a second one does, and the library asks again by itself only on a connection that it kept. Held by [`failures.rs`](tests/outward/failures.rs) and [`questions.rs`](tests/outward/questions.rs).
- **A redirect is followed only where the caller says so, once, to the server that was asked, for a question by `GET`,** so that a token never reaches another server. Held by [`redirects.rs`](tests/outward/redirects.rs).
- **A question goes over TLS, or in the clear to a loopback address that is written as an address,** as [the record](../../../docs/decisions/2026-12-30-a-server-is-called-over-tls-and-over-plain-http-at-a-loopback-address-alone.md) decided for the program's own client, and the machine's own roots of trust say who is believed. No option turns either off. An address that names a user is refused, as that client refuses it, and so is a question by `CONNECT`, since the library may write what either holds. Held by [`failures.rs`](tests/outward/failures.rs); that the roots are the machine's own, and that one with none asks nobody, by review.
- **Why a question has no answer is said in the crate's own words, and holds nothing that a library said,** which may write the address that was asked. No `Debug` writes a header, a body or an address, `Question` has none, and the span of a call records the method, the template of the path, the server's name and port, the status and the failure's type alone. That no connection was made is told apart from one that was made and broke, since only the second may have heard the question. Held by [`failures.rs`](tests/outward/failures.rs) and [`spans.rs`](tests/outward/spans.rs).
- **It goes where a name leads, for systems that whoever runs the program chose, and does not ask whether that is inside a network of theirs.** An address that a stranger registers is never asked by it: that waits for the webhooks' sender, which will check where a name leads before it connects, as [the record of public events](../../../docs/decisions/2026-12-23-public-events-are-a-projection-of-the-log.md) decided. Held by review.
- **What a context's adapter asks of an outside system over HTTP, it asks through this crate,** so that each of its calls has both bounds. `hyper-rustls`, which it is built on, and `ureq`, the client that the command line's client and the fetch of a build of Postgres name, have each a line in [`deny.toml`](../../../deny.toml), so that a check refuses the next crate that names either. What stays outside, and why it is this client and no other, is [the record](../../../docs/decisions/2026-12-31-what-an-adapter-asks-goes-through-one-crate.md)'s. Held by MAP-006; a client over another library, by review.

## Map

<!-- begin generated map -->
<!-- end generated map -->

- [`src/question.rs`](src/question.rs): `Question`, what is asked and its two bounds; `Redirects`, whether one is followed. [`src/called.rs`](src/called.rs): `Called` and `called!`, what a call is named by, and its span.
- [`src/client.rs`](src/client.rs): `Outward`, which asks, and `NoRoots`, why there is none.
- [`src/answer.rs`](src/answer.rs): `Answer`, and `Unanswered`, why there is none.
- [`src/address.rs`](src/address.rs): `may_be_asked`, which address a question may go to, and where a redirect leads.
- [`src/test_server.rs`](src/test_server.rs): `TestServer`, a stand-in in memory for every outside system, behind the feature `test-server`, which only tests turn on.

## Language

Owns:

- **call outward (over HTTP)**: one question to an outside system over HTTP and what became of it, with one span (`Outward::ask`).
- **question (to an outside system)**: a method, an address, headers and a body, with the call's longest wait and its greatest answer (`Question`).
- **longest wait**: how long the whole of a call may take (`Question::longest`).
- **greatest answer**: how many bytes of an answer's body are read at the most (`Question::greatest`).
- **answer (of an outside system)**: a status, headers and a whole body, whatever the status (`Answer`).
- **unanswered**: that a question has no answer, and why: its address may not be asked, or it was late, no connection was made, one broke before the whole answer came, who answered was not believed, or the answer was too long (`Unanswered`).

Never says: lane; ledger; route, for an address or its path.

## Commands

```sh
cargo test --package firstorder-outward  # the crate's tests
```
