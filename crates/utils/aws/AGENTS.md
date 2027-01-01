What the program asks of AWS, through its SDK: a database's login token, signed for a login with the credentials and at the time that its caller gives; a key's signature of a digest by the key service, as the service gives it and, for one of ECDSA, in the fixed form that a JSON web token signed with ES256 carries, and the key's public key; and the chain that finds a workload's credentials.

The crate `aws/`, the package `firstorder-aws`, of the row `utils`, whose [hub](../AGENTS.md) its rules join.

## Rules

- **No other crate of the workspace names the SDK's crates that reach AWS or sign for it,** so that no second way to the cloud enters unseen: [`deny.toml`](../../../deny.toml) gives a line, which lists the crates that may name it, to six of them: where a workload finds its credentials (`aws-config`), the SDK's runtime (`aws-runtime`), the key service (`aws-sdk-kms`), the service of temporary credentials that the chain asks (`aws-sdk-sts`), the signer of requests (`aws-sigv4`) and the SDK's client of HTTP (`aws-smithy-http-client`); every service crate of the SDK names the runtime, so one with no line of its own is refused at the runtime's line, and one that names the signer itself as well, as `aws-sdk-rds` does, is refused at the signer's line too; each line stands for its own, since the runtime's admits the two service crates that it lists, the key service's, which this crate alone may name, and the temporary credentials', which the chain alone may name, each kept so by a line of its own, and the signer's refuses every crate that would sign for itself. One cloud stands behind ports named for what the program needs ([the record](../../../docs/decisions/2026-12-23-one-forge-and-one-cloud-behind-ports.md)). Held by MAP-006.
- **Each of the SDK's crates is taken with its default features off, and each feature that the build takes is named in [the manifest](Cargo.toml) with its reason,** so that no default brings a second crypto library, whose build compiles C, or a second TLS: the SDK's calls go through the one client of HTTPS that `Https` builds, rustls over `ring`. Held by review, and by `cargo tree`, which the change that takes a crate of the SDK reads.
- **A token is signed by the SDK's signer of requests in the steps of the database service's own generator, and never by that service's crate of the SDK,** which would bring the service's whole client, its runtime and a client of HTTP for one link that is never sent. Held by [`token.rs`](tests/aws/token.rs), which holds each token to the one that the generator publishes for the same values.
- **A call to the key service is made once, and never again by the crate,** since each signature is paid for: the SDK's retries are off, and whether to ask again is its caller's, as `Failure` says. Held by [`keys.rs`](tests/aws/keys.rs).
- **A token, the credentials that sign it, and what holds credentials (a chain, the client of HTTPS and the key service) are secrets, which no form of the crate writes: none has a `Display`, each `Debug` writes nothing of them, a failure keeps nothing of what it was given, `Token::reveal` alone gives a token's text, and a token is signed with no logger, since the SDK's signer writes what it signs at `trace`,** so that neither a line that logs a value of the crate nor one of a token's signing gives anything away. Held by [`secrets.rs`](tests/aws/secrets.rs).
- **The crate re-exports no name of the SDK, and names one in a single call, `Https::answered_by`, which takes the SDK's client of HTTP so that a test gives its replay client in AWS's place; it takes the time of a token as a value,** so that what reaches the cloud past it is its own calls, and a test signs at a time of its own. A call to the key service is signed at the SDK's clock, as the service checks it. Held by review, and by `disallowed_methods` for the clock.
- **A test reaches AWS only through the SDK's replay client, in memory, and a workload's chain only through the chains that stand in for it, `Chain::given` and `Chain::empty`,** since the workload's reads the machine's environment and files, and may find a person's credentials there. Held by TEST-002, and by review.

## Map

<!-- begin generated map -->
<!-- end generated map -->

- [`src/token.rs`](src/token.rs): `Token`, a database's login token, signed at a time; `Unsigned`, why one was not.
- [`src/login.rs`](src/login.rs): `Login`, what a token is signed for, and `NoHost`, why a text is no host of one. [`src/region.rs`](src/region.rs): `Region`, and `NoRegion`, why a text is none.
- [`src/credentials.rs`](src/credentials.rs): `Credentials`, what a token and a call are signed with. [`src/chain.rs`](src/chain.rs): `Chain`, where they come from, and `NoCredentials`, why it gave none.
- [`src/keys.rs`](src/keys.rs): `Keys`, the key service, with `Key` and `NoKey`, and `Digest`. [`src/failure.rs`](src/failure.rs): `Failure`, why it gave no answer.
- [`src/signature.rs`](src/signature.rs): `Signature`, its turn to r then s, and `NoSignature`. [`src/public_key.rs`](src/public_key.rs): `PublicKey` and `NoPublicKey`.
- [`src/https.rs`](src/https.rs): `Https`, the client of HTTPS.

## Language

Owns:

- **token (of a database's login)**: a link of the database's login, signed by the SDK's signer for a login, at a time and with credentials that its caller gives, which the database takes as the password until it ends, fifteen minutes later (`Token`, `Token::LIFE`); `Unsigned` says why one was not signed. Another sense than access's token, which a caller shows to act as an actor, and which this crate never names.
- **login (to a database)**: what a token is signed for: a database's host, its port, the user who logs in and the region that it stands in (`Login`); `NoHost` says why a text is no host of one.
- **region (of AWS)**: where a service of AWS stands, as `eu-west-2`, read once into `Region`, one part of what a signature is scoped to; `NoRegion` says why a text is none.
- **credentials (of AWS)**: an access key's id and its secret, and the session token of temporary ones, with which a token and a call are signed (`Credentials`). AWS's *session token* is no session of the program's, and is always said whole.
- **chain (of credentials)**: where a call's credentials come from, asked again each time that its credentials are asked for: the SDK's, as a workload finds its own where it runs, in its environment, its profiles' files, a web identity, its pod's or its container's identity, or its instance's; or, standing in for it, credentials given, or none (`Chain`). The key service's client keeps what it found between calls, in the SDK's own cache, until shortly before the credentials end. `NoCredentials` says whether it found none, or what it asked did not give them.
- **key service**: AWS's service that holds keys, which never leave it, and signs with them, asked in one region (`Keys`).
- **key (of the key service)**: a key that the key service holds, named by its id, its ARN or an alias (`Key`); `NoKey` says why a text names none. Another sense than the key (of a database) that [`pg/`](../pg/AGENTS.md) owns and the key (of an object) that [`objects/`](../objects/AGENTS.md) owns.
- **digest**: the SHA-256 of a message, 32 bytes, which a key signs in place of the message (`Digest`).
- **signature (of a digest)**: what a key makes of a digest with ECDSA, as the key service gives it, in DER, and in its fixed form, r then s, each 32 bytes, as a JSON web token signed with ES256 carries it where the key is of P-256 (`Signature`). The service's answer does not name the key's curve, and a key of secp256k1 signs too: only the key's public key, which `Keys::public_key` refuses for any other curve, tells them apart, so a caller that signs JSON web tokens with ES256 asks for it first. `NoSignature` says why bytes are none. A key of RSA makes another of the same digest, with RSASSA-PKCS1-v1_5, which is given as bytes, since a JSON web token signed with RS256 carries them as they are (`Keys::sign_rsa`).
- **public key**: what checks a key's signatures, its point's x and y, read from the form in which the key service gives it (`PublicKey`); `NoPublicKey` says why bytes are none.
- **failure (of the key service)**: why it gave no signature or public key, told apart by what its caller does next: no credentials, denied, unusable, unavailable or unreadable (`Failure`). Another sense than the failure (of Postgres) and the failure (of a store of objects).
- **client of HTTPS**: what the crate's calls reach AWS through, or a stand-in answers them in its place (`Https`).

Never says: lane; ledger; key alone, for an access key, which is said whole.

## Commands

```sh
cargo test --package firstorder-aws  # the crate's tests
```
