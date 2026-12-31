# A pool's runner asks a cluster through `kube`, whose calls it bounds, sends once, and hands on in values of its own

Status: accepted

## Context

- In a cluster, the runner of a pool makes a Job and a Secret for each attempt, reads one Job, lists the Jobs and the pods of one namespace, and removes a Job. [Its Role](../../charts/firstorder-pool/README.md#what-the-pools-runner-may-do) lets it do no more: it may not watch, nor change what is there.
- What it makes runs an organisation's code, and holds the token of its attempt. A field that is misspelt, or an answer that is misread, starts a second session of one turn, or gives a session more than it may have.
- `kube` is the library for Kubernetes in Rust, with the objects of a cluster as types in `k8s-openapi` (outside this repository: 5.2.0 and 0.29.0). It types every field that is written and read, reads the token's file and the authority's again about each minute, and reads a refusal as a value (outside this repository: `kube-client` 5.2.0, `src/client/auth/mod.rs`, `src/client/tls.rs` and `src/client/mod.rs`).
- Four things that it does by itself are not what such a runner needs (outside this repository: `kube-client` 5.2.0):
  - a call that is answered 429, 503 or 504 is sent again, up to 15 times, one that makes an object among them (`src/client/retry.rs`), unless one setting turns that off (`src/client/builder.rs`). Where the first call did make the Job, the second is told that the name is taken;
  - it gives up a connection that does not open in 30 seconds and a write that takes 295, and nothing bounds the wait for an answer (`src/config/mod.rs`), nor counts its bytes;
  - it writes an answer that does not read as what was asked for to a log line, whole, at `warn` (`src/client/mod.rs`), and the answer to a Secret that was made is that Secret;
  - a list that has a limit comes in part, and says so in one field that nothing makes its caller read.
- [What an adapter asks of an outside system goes through one crate](2026-12-31-what-an-adapter-asks-goes-through-one-crate.md). That is about a context's adapter, and a pool's runner is none: it runs beside a pool, on its own, and asks the cluster that it runs in.

## Decision

- **The runner's crate asks a cluster through `kube`, and it alone may name it,** by a line of [`deny.toml`](../../deny.toml).
- **No type of `kube`'s, or of `k8s-openapi`'s, leaves the one module that makes the calls.** What a call comes to is a value of the runner's own: made, or the name taken; there, leaving, not there, or somebody else's; refused; or away, where it is not known whether the call took effect.
- **No call is sent twice but where the runner's own code says so:** the library's own sending again is turned off.
- **One longest wait stands around each call,** from its connection to the last byte of its answer.
- **A list is asked for by the pool's labels and with a limit, and one that comes in part is a failure,** never the part.
- **A Secret is asked for as text,** so that the library writes none to a log line.
- **The features are the fewest that these calls need:** the client, and TLS by `rustls` over `ring`, the one crypto library of the build. Nothing that watches a cluster is built.

## Alternatives

- **The calls written by hand, over the crate that adapters ask through.** Refused. It would add no package to the lock. But each name of a field would be ours to spell, on the way out and on the way in, as would be how a cluster's token and authority are read again as they are renewed, and how it writes a refusal; and a name that is misspelt where it is read fails no test but one whose answer is a cluster's own. What makes objects that run somebody's code is better made by a library that is maintained and whose objects are typed. The two reasons that weighed most against it, that it sends a call again and that it has no longest wait, are a setting and a line.
- **The types of `k8s-openapi` alone, over that crate.** Refused: it spells the fields, and leaves the token, the authority, the addresses and the refusals to us, for calls that `kube` makes over the same types.

## Consequences

- `Cargo.lock` gains 29 packages, and a second version of 7 more: `granit-parser`, `jiff`, `jiff-core`, `jiff-static`, `serde-saphyr`, `tower-http` and `windows-link`. Seven of the 29 are for systems that nothing here is built for: six for Android, and one for WebAssembly.
- Two licences come with it that the lock did not have, both permissive, and `deny.toml` allows each for its one crate: `Apache-2.0 WITH LLVM-exception`, of `ar_archive_writer`, and `CDLA-Permissive-2.0`, of `webpki-root-certs`. No program that is released holds either crate: the first is a part of the script that builds `psm`, and the second is the one for WebAssembly.
- `kube-client` is one more crate that names `hyper-rustls`, so the line of that library names it.
- The build runs a C compiler on a file of assembly, for `psm`, which comes with `jsonpath-rust`, by which the library reads how a person's own login to a cluster is set up, and which nothing here calls (outside this repository: `kube-client` 5.2.0, `src/client/auth/mod.rs`).
- Nothing counts the bytes of an answer: what bounds one is the longest wait and the limit of a list, and what answers is the cluster that the runner itself runs in.
- The client under the library sends a call again by itself in one case, which no setting of the library's turns off: where a connection that was kept closed before any of the call was sent on it (outside this repository: `hyper-util` 0.1.22, `src/client/legacy/client.rs`). A cluster never saw the first.
- A refusal's text can reach a log line of the library's at `debug`, which is not a level that a runner should be run at.
- That a real cluster answers as the one in the tests does is shown by a trial, and by no test.
- Held by the tests of the runner's crate, [`cluster.rs`](../../crates/cli/runner/tests/runner/cluster.rs) and the files beside it, for the objects, the values, the longest wait, a list in part and an answer in part; by the host's, [`clustered.rs`](../../crates/hosts/firstorder/tests/firstorder/launched/clustered.rs), that a call which a busy cluster turns away is sent once; by MAP-006, through the line of `deny.toml`; and by review, that no type of the library's leaves the module, and that a Secret is asked for as text.
