# A database is reached over TLS only where its server is checked, and the system's roots count until the driver can leave them out

Status: accepted

## Context

- The record of 20 December left TLS out until its first user. The chart is that user: it passes `sslmode=verify-full` and the path of an authority's certificate.
- `require` encrypts and checks nothing. `verify-ca` checks who signed the certificate and not whom it names. The driver's default, `prefer`, encrypts where the server offers it and checks nothing (outside this repository: `sqlx-postgres` 0.9.1, `src/options/ssl_mode.rs` and `src/connection/tls.rs`).
- Outside this repository, `sqlx-core` 0.9.1, `src/net/tls/tls_rustls.rs`: the roots that a connection believes start from the system's, and a named authority is added to them. No setting of the driver leaves the system's out.
- The driver finds the system's roots by `rustls-native-certs` (outside this repository: 0.8.5, `src/lib.rs`). Where the environment sets `SSL_CERT_FILE` or `SSL_CERT_DIR`, that library reads the certificates that they name in place of the system's. This was seen by running it: an authority that the variable named was believed beside the address's own, and with a file that held none, the address's own alone was believed.
- The driver's main branch, outside this repository, commit c9fdac42, leaves the system's roots out where an authority is named. No release holds it.

## Decision

- An address asks for TLS by `verify-full` with an authority's certificate named, or for none. Every other ask is refused as it is read, and says what is missing. So is a file that holds no certificate that the TLS library takes.
- An address that asks for nothing, or for `allow` or `prefer`, connects plain, and is set to `disable`; where it names no mode, the environment's `PGSSLMODE` is read as its ask.
- TLS is rustls over `ring`, the one crypto library of the build.
- The system's roots count beside the authority's, or those that the environment names in their place. The program sets neither variable.
- A server whose certificate is refused is told as that; one that speaks no TLS, where the address asks for it, is told as a failure of the driver's; one that declines this program, by an alert that a new try meets again, is told as that; and a connection over TLS that breaks in any other way is a connection that was lost.
- The release of the driver that leaves the system's roots out is taken with a test that a certificate of another root is refused.

## Alternatives

- Wait for that release. Refused: a cell would have no TLS to its database until then.
- Take the driver from its repository, or a patched copy. Refused: a dependency that no release names.
- Set `SSL_CERT_FILE` in the program or the chart, to a file that holds no root. It would close the gap for the database. Refused: the variable holds for the whole process, so every other client in it that finds its roots by the same library would believe no root of the system's.
- A proxy of our own that checks the server. Refused: another program to run, for one check.
- The driver's list of roots built into the program. Refused: its roots would count beside the authority's in place of the system's, so a public authority's would still be believed, and its licence is not on the list of `deny.toml`.

## Consequences

- Someone who holds a certificate for the database's exact host name from any root that the system believes, a public authority's or one that was added to it, and stands between the program and the database, passes as the database.
- Whoever sets the environment of the program can add a root that is believed, or leave the system's out.
- An address that asked for `require` or `verify-ca` is still refused, with another sentence.
- A laptop's database needs no TLS and no change.
- Held by the tests of [`crates/utils/pg/tests/pg/tls.rs`](../../crates/utils/pg/tests/pg/tls.rs); for the environment's `PGSSLMODE`, by the program's, in [`crates/hosts/firstorder/tests/firstorder/database.rs`](../../crates/hosts/firstorder/tests/firstorder/database.rs); and by review, for the system's roots that count, and those that the environment names in their place, the one crypto library, the two variables that the program does not set, and the test that comes with the driver's release.
