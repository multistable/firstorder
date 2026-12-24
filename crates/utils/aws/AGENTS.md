What the program asks of AWS, through its SDK, which decides nothing and knows no part of the program: a database's login token, signed for a login with the credentials and at the time that its caller gives.

The crate `aws/`, the package `firstorder-aws`, of the row `utils`, whose [hub](../AGENTS.md) its rules join.

## Rules

- **No other crate of the workspace names the SDK's crates that reach AWS or sign for it,** so that no second way to the cloud enters unseen: [`deny.toml`](../../../deny.toml) gives a line, which lists the crates that may name it, to five of them: where a workload finds its credentials (`aws-config`), the SDK's runtime (`aws-runtime`), the key service (`aws-sdk-kms`), the signer of requests (`aws-sigv4`) and the SDK's client of HTTP (`aws-smithy-http-client`); every service crate of the SDK names the runtime, so one with no line of its own is refused at the runtime's line, and one that names the signer itself as well, as `aws-sdk-rds` does, is refused at the signer's line too; each line stands for its own, since the runtime's refuses every service crate and the signer's every crate that would sign for itself. One cloud stands behind ports named for what the program needs ([the record](../../../docs/decisions/2026-12-23-one-forge-and-one-cloud-behind-ports.md)). Held by MAP-006.
- **Each of the SDK's crates is taken with its default features off, and each feature that the build takes is named in [the manifest](Cargo.toml) with its reason,** so that no default brings a second crypto library, whose build compiles C, or a second TLS. Held by review, and by `cargo tree`, which the change that takes a crate of the SDK reads.
- **A token is signed by the SDK's signer of requests in the steps of the database service's own generator, and never by that service's crate of the SDK,** which would bring the service's whole client, its runtime and a client of HTTP for one link that is never sent. Held by [`token.rs`](tests/aws/token.rs), which holds each token to the one that the generator publishes for the same values.
- **A token and the credentials that sign it are secrets, which no form of the crate writes: neither has a `Display`, each `Debug` writes nothing of them, a failure keeps nothing of what it was given, and `Token::reveal` alone gives a token's text,** so that a line that logs a value of the crate gives nothing away. Held by [`secrets.rs`](tests/aws/secrets.rs).
- **The crate re-exports no name of the SDK, and takes the time as a value,** so that what reaches the cloud past it is its own calls, and a test signs at a time of its own. Held by review, and by `disallowed_methods` for the clock.

## Map

<!-- begin generated map -->
<!-- end generated map -->

- [`src/token.rs`](src/token.rs): `Token`, a database's login token, signed at a time; `Unsigned`, why one was not.
- [`src/login.rs`](src/login.rs): `Login`, what a token is signed for, and `NoHost`, why a text is no host of one. [`src/region.rs`](src/region.rs): `Region`, and `NoRegion`, why a text is none.
- [`src/credentials.rs`](src/credentials.rs): `Credentials`, what a token is signed with.

## Language

Owns:

- **token (of a database's login)**: a link of the database's login, signed by the SDK's signer for a login, at a time and with credentials that its caller gives, which the database takes as the password until it ends, fifteen minutes later (`Token`, `Token::LIFE`); `Unsigned` says why one was not signed. Another sense than access's token, which a caller shows to act as an actor, and which this crate never names.
- **login (to a database)**: what a token is signed for: a database's host, its port, the user who logs in and the region that it stands in (`Login`); `NoHost` says why a text is no host of one.
- **region (of AWS)**: where a service of AWS stands, as `eu-west-2`, read once into `Region`, one part of what a signature is scoped to; `NoRegion` says why a text is none.
- **credentials (of AWS)**: an access key's id and its secret, and the session token of temporary ones, with which a token is signed (`Credentials`). AWS's *session token* is no session of the program's, and is always said whole.

Never says: lane; ledger; key alone, for an access key, which is said whole, since a key of a database is `pg/`'s and a key of an object is `objects/`'s.

## Commands

```sh
cargo test --package firstorder-aws  # the crate's tests
```
