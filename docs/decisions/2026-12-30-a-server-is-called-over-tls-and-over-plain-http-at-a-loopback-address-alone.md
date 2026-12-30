# A server is called over TLS, by a certificate that the machine's own authorities vouch for, and over plain HTTP at a loopback address alone

Status: accepted

## Context

- Every call to a server carries a token, and whoever holds the token acts as its owner. Over plain HTTP it can be read by whoever is on the way between two machines.
- A certificate says which server answered only where an authority that the caller trusts signed it, for the name that was called, and it is within its days.
- The program's own server speaks plain HTTP alone. Its chart puts an Ingress before it that takes TLS ([`charts/firstorder`](../../charts/firstorder/README.md)), and the chart of a pool gives its runner an address of TLS ([`charts/firstorder-pool`](../../charts/firstorder-pool/README.md)).
- The client finds the machine's authorities by `rustls-native-certs` (outside this repository: 0.8.5, `src/lib.rs`). Where the environment sets `SSL_CERT_FILE` or `SSL_CERT_DIR`, that library reads the certificates that they name in place of the machine's.

## Decision

- A server is called over TLS, and is sent nothing until its certificate is checked: an authority that the machine trusts vouches for it, for the name that is called, on this day.
- Plain HTTP goes to a loopback address, written as an address, and nowhere else. Any other address of plain HTTP is refused as it is read, before anything is sent.
- No option turns either off.
- A server that is not believed ends a pool's runner. The same call would meet the same certificate until a person mends it, so a runner that went on calling would look like one that waits for a server, and nobody would come. One that is away does not end it: a server that restarts, or a connection that is lost, mends by itself, and the next call may find it.
- A call that breaks once the handshake is done leaves the server away: it was believed, and may have heard the call, so a write is sent again under the same key. One answer is told apart: that the server asks its callers for a certificate of their own. It took no call, and the next would fare no better, so that ends the call, and a runner.

## Alternatives

- Plain HTTP to a private address, or to a name inside a cluster. Refused: others are on that network too, and the program cannot tell which networks are safe.
- An option that lets plain HTTP through, or a certificate unchecked. Refused: it is set once, to get past a refusal, and then it stays.
- Plain HTTP to `localhost`. Refused: it is a name, and a resolver may answer it with another machine's address. `127.0.0.1` says the same and asks nobody.
- Authorities built into the program. Refused: a company's own authority could not be added to them, and they age with the program, which would go on believing one that the machine no longer does.

## Consequences

- Whoever serves for others puts something before the server that ends TLS: a proxy, or a cluster's way in.
- A pool's runner in the server's own cluster calls it by that way in too, and not by the name of its Service.
- A company whose own authority signs its servers adds it to each machine and image that calls them, or names a file of it in `SSL_CERT_FILE`, which then stands in the place of the machine's authorities.
- Whoever sets the environment of the program can have it believe an authority of theirs.
- A certificate that ends stops every runner that calls its server, until it is renewed and whatever runs them starts them again.
- An image with no authorities calls no server over TLS, and is told so.
- Held by the client's tests of an address, [`crates/cli/client/tests/client/credentials.rs`](../../crates/cli/client/tests/client/credentials.rs), and of what is not believed, [`crates/cli/client/src/tls/tests.rs`](../../crates/cli/client/src/tls/tests.rs); over a socket, by the program's, [`crates/hosts/firstorder/tests/firstorder/cards/tls.rs`](../../crates/hosts/firstorder/tests/firstorder/cards/tls.rs) and [`tls/after.rs`](../../crates/hosts/firstorder/tests/firstorder/cards/tls/after.rs) beside it; and by review, that no option is added.
