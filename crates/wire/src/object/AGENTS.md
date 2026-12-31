The configured objects of the published language: the shape that every object has, whatever its collection, and a client's write of one.

The module `object/` of the crate `wire/`, whose [hub](../../AGENTS.md) its rules join.

## Rules

- **A field of a spec says what it is for, in its doc comment, and where its default comes from, as `x-default-from`,** so that a client knows what a field that it leaves out becomes; a field that a client must give is required and has no default, while one with a default owes its source though it is always written, and so required. Held by OUT-004: `cargo xtask gen` writes no contract until each does.
- **No field of an object or of its spec takes a name that Terraform reserves in a resource,** so that a Terraform provider names each field as the contract does. Held by OUT-005, whose list is in [`fields.rs`](fields.rs).

## Language

Owns:

- **object**: a thing that is configured, of one shape in any **collection**, which its address names: an `id`, a slug its maker chooses; an opaque `etag`, which a write sends back beside its body, in the header `If-Match`, and which is dropped in silence inside it; a `generation`, which a write to the `spec` raises; `managed_by`; the `spec`, what a client wrote; the **defaults (of an object)**, each value in force that the spec leaves out, with its source; and the **status (of an object)**, the server's alone: the generation it `observed` and its conditions. Its contract marks a field **read-only**, as `readOnly`: the server's own, which a write may carry and which is dropped; or **fixed**, as `x-fixed`: set when the object is made, and carried by a write only as it stands. The `id` is fixed, and a write whose `id` is not its address's is refused `invalid`, as is one that changes a fixed field of the spec. A client may write a field with no mark at any time. A **write** of one holds its `spec`, and may hold what a read answered but who manages the object, which no write names, since no request says yet which manager it comes from. It **expects (of a write)** the object at an etag, as a command (to the board) does a revision, or absent, where it makes one, which its request says in the header `If-None-Match`, as `*`. One that does not hold is refused once, with each problem of it, in no file, but a changed fixed field, which is told only once the rest of it holds and its etag is the object's. Its answer is the object as it then stands and, beside it, the token of one that it made with a token.
- **settings (of an organisation)**: what an organisation sets for all its boards, one object with the id `settings`: its name, its **working days**, the days of a week on which it works; its **zone**, the time zone in which its days begin and end, by a name of the time zone database, which the board judges with the policy, and never its reading; and after how many hours an **unseen ask**, one that nobody was shown, passes to its card's engineer. No program obeys them yet.
- **board (as an object)**: a board as it is configured, under its own id in the collection `boards`: its spec is what its entry of the policy says of it, its name among the rest, and nothing that the entry leaves out. Its cards are no part of it.
- **tag (as an object)**: a tag that the policy declares, whose spec is the policy's own `Tag`, under its own id in the collection `tags`.
- **repository (as an object)**: a repository that a change may touch, as its entry of the policy says it, under its id in the collection `repositories`: the entry's own, or the second part of its name. What the forge alone knows of it, its number there and what it requires, comes from `forge` where the entry says nothing, and has no value until the program has read it there: it is then not known, and never none.
- **pool (as an object)**: an organisation's pool under the id that its maker chose: its spec holds its slots, one of each kind of session where it states none. Its token stands beside it in the answer that made it, and never in it.
- **manager**: who manages an object, from a set that may grow, with its own id: absent while managed by hand; only it writes the object or hands it over, and neither is said by a body.
- **condition**: what an object waits on or fails at: its `type` and its `reason`, a word each; whether it `holds`, true, false or unknown; its `message`; `since` when.

Never says: lane; ledger.
