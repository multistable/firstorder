# An identity token is checked by `ring`, behind a reader of our own

Status: accepted

## Context

- A person signs in through an issuer that speaks OpenID Connect, which gives the program an identity token: three parts, the last a signature by a key that the issuer publishes. Something has to read that token and that key, and check the one against the other, before any claim is read.
- The build speaks TLS and checks signatures by one library of cryptography, `ring`, and each manifest that could bring a second one leaves it out: two would be two to follow for advisories, and the one that most crates take instead compiles C.
- A signature that is checked by the method that the token itself names has been the best known fault of this kind of reader: a token that names no method, or a symmetric one with the published key for its secret, is then believed. RFC 8725, <https://www.rfc-editor.org/rfc/rfc8725>, sections 2.1 and 3.1, says so, and has the caller say which methods it takes.
- What the domain judges is already ours, and pure: whether the claims are of the issuer that is trusted, for this program, within their time, and in answer to this request, by a time that its caller hands in. A library that judges these too would judge them a second time, by the process's clock.

## Decision

- **The signature is checked by `ring`, and the token and the keys are read by a reader of our own,** in access's adapter of the issuer and nowhere else.
- **The reader is as thin as it can be, and closed.** It takes two methods, `RS256` and `ES256`. The method is the key's, which its type says, and the token's word is compared with it and never chooses. `none` and every other method are refused before a key is looked for. A token that asks by `crit` that an extension be understood is refused, and so is one that is not three parts of base64url with no padding, or that writes a member twice in its header or in its claims.
- **A key counts only where it is published for signatures,** is an RSA key of 2,048 bits or more or a point of P-256, and names no other method than its own. Two keys under one id, and a token that names no key where more than one could serve, are refused.
- **The reader proves nothing of the person.** It answers what the token says, and the domain alone judges it.
- **It is held to the standard's own example:** a whole token and its key, as OpenID Connect Core 1.0 publishes them in its appendix A, beside one case for each refusal above.

## Alternatives

The crates that each adds to the lock are counted from the rows of dependencies that each release publishes, against the lock of 30 December 2026, and not from a build of each.

- **`openidconnect`, the whole flow in one library.** 4.1.0, of 31 October 2026, adds at least 12 crates, and takes `rsa` 0.9, which RUSTSEC-2023-0071, <https://rustsec.org/advisories/RUSTSEC-2023-0071.html>, names for a key that its timing can give away, and which has its repair from 0.10.0. The advisory is of a private key, and checking a signature uses none, but the check of advisories would refuse the crate, or carry an exception for it. 4.1.1, of 29 December 2026, leaves that release of `rsa` behind, and was one day old when this was decided, where a dependency waits 14. Either is a second library of cryptography beside `ring`.
- **`jsonwebtoken`, the token alone.** 12.0.0, of 13 November 2026, asks for one of its backends. With `rust_crypto` it adds at least 7 crates and a second library of cryptography; with `aws_lc_rs`, a second one whose build compiles C. With neither it adds 3, and is to be given a backend for the whole process, without which it panics. It reads the process's clock, and has no way to be handed a time.
- **`jsonwebtoken` 9.3.1, the last release of it that checks by `ring`.** It adds one crate and no second library of cryptography. Its line was left in February 2025: a fault in how it checks a token's times, CVE-2026-25537, <https://github.com/advisories/GHSA-h395-gr6q-cpjc>, is repaired from 10.3.0 alone. That check would be switched off here, since the domain judges the times, but the next fault of that line would be mended by nobody.
- **`ring`, behind a reader of our own.** It adds nothing to the lock. What is against it is that the reader is ours: a fault in it is ours to find, no one else reads it, and a third method is ours to add.

## Consequences

- The lock gains no crate and no second TLS.
- The reader takes no token that is encrypted, no key by the address of its certificate, and no method but the two: an issuer that signs by another is not taken until the reader is.
- A member that is written twice inside another member of a token is not seen. The program reads none such.
- `ring` checks no RSA key above 8,192 bits, and calls for a key's bytes as the standard writes them, with no zero before them.
- What would change this: a library that checks by `ring`, or by no backend of its own, that is handed its time, and that sets nothing for the whole process; a second library of cryptography that the build takes for another reason, after which `openidconnect` is the one to take; a third method that an issuer in use signs by; or an advisory against `ring` that nobody mends. The reader stands behind the port, so that each is a change of one folder.
- Its home is access's page, [`docs/spec/access.md`](../spec/access.md), laws 42 and 43, which name what holds them.
