# How a request is read and answered is one crate, in the row `http` of the map

Status: accepted

## Context

- **What was written twice.** On the day of this record, two contexts had an `api`, the board's and flow's, and each read a request and wrote its answer by code of its own: the token that the request shows, the limit of its body, the refusal with its fix, the envelope and its status. A third copy of the envelope stood in the host.
- **The copies had come to differ.** A path that is no text was refused before the token by the one and after it by the other; a body that states a length past the limit was refused unread by the one and read up to the limit by the other; and a fault of the program's own was told in two wordings. No caller could learn one order and find it at every endpoint.
- **Each new `api` would write the next copy.** One context's `api` reaches no other's, as [`crates/map.toml`](../../crates/map.toml) says, so an `api` that came after could only copy.

## Decision

- **One crate holds how a request over HTTP is read and how its answer is written,** the same for every endpoint. It is a row of the map, `http`, that holds itself, between `mechanisms` and `wire`. The map states its sentence.
- **It holds the form alone.** It names no context, asks no store and judges no permission. What differs from one context to the next, such as the fix of a code of its own or the part of an address that it alone reads, the context's `api` hands to it.
- **It may import `wire`, and nothing else of the workspace.** The row `hosts` and the layer `api` may import it; no other layer may, nor `desks` or `cli`.
- **Its package is `firstorder-http`, and code names it so, `firstorder_http`,** since a crate from outside the workspace is named `http`.

## Alternatives

- **Leave each `api` its copy.** Refused: the copies had come to differ with two, and nothing would hold a third to them.
- **In `wire`.** Refused: whoever reads the published language, the typed client among them, would carry the library of a server.
- **In `utils`.** Refused: a crate of `utils` imports nothing of the workspace and knows no part of the program, and this one writes the envelope and the refusals of the published language.
- **In `mechanisms`.** Refused: a mechanism is a closed language and its reader, which knows no word of the program, and it may not import `wire`.
- **In one context's `api`, which the others would import.** Refused: every other `api` would then depend on that context, and no context's `api` may reach another's.
- **The word `endpoints` for the row.** Refused: an endpoint is the board's word, the published language already names its table of them `endpoints`, and the endpoints themselves stay each in its context's `api`.

## Consequences

- `describe` answers eight rows, and its schema knows `http` for good: a published value is never taken away.
- An `api` that needs a step which another's lacks hands that step to the crate, or keeps it. A step that two of them take is the crate's.
- An import of a context, its store or its use cases among them, or of a crate of `utils` or `mechanisms`, is refused by MAP-001, as the cases of [`tools/xtask/tests/xtask/map.rs`](../../tools/xtask/tests/xtask/map.rs) plant them.
- The map cannot refuse that the crate judges a permission, since the published language, which it may import, holds the permissions' names. That it judges none is held by review.
