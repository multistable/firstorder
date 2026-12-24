# What the types say

How a fact is put into a type, so that the compiler holds what would otherwise rest on care. Open this before you write an `enum` or a `match`, model a state, add an id or an amount, take a `bool`, publish a set of values, or read data from outside.

A fact that is written twice is kept in step by care alone. Each rule here takes the second copy away, by putting the fact in a type.

## A closed set is matched in full

**Alternatives are an enum, and every `match` on it names every case,** so that a case added later stops the build wherever it is not handled. An arm for "anything else" hides the next case from the compiler.

In Rust:

- A `match` on an enum of ours has no `_` arm, and no arm that binds whatever is left.
- A pattern of a case names each field, or `_` in its place: never `..`, which would take a new field unseen.
- `if let … else`, `let … else` and `matches!` on an enum of ours are a `match` with a hidden "anything else": write the `match`.
- The sets of the standard library that the rule lists, such as `Option` and `Result`, are read as usual. A foreign enum that asks for `..` gets it.
- A set of another crate is named by its full path, as `std::io::ErrorKind::NotFound`, since a bare name is taken for one of ours.

Exemplar: `Code::exit` and `Envelope::exit`, in [`crates/wire/src/refusal.rs`](../../../../crates/wire/src/refusal.rs) and [`crates/wire/src/envelope.rs`](../../../../crates/wire/src/envelope.rs). The faults that the rule refuses are in [`tools/xtask/planted/rust/SUM-001/`](../../../../tools/xtask/planted/rust/SUM-001/main.rs).

Held by SUM-001, which reads the code alone. In an `if let … else` and in a `let … else` it takes a set of ours for another crate's, where the code names the set through the name that a crate imports ours by, as `wire::Code::Usage`: there review holds the rule. `cargo xtask explain SUM-001` says all that it does not see.

## A choice between two is a set too

**A function takes no `bool` parameter: an enum names the choice,** so that a call says what it chooses. `install(true)` says nothing, and a third choice has nowhere to go.

Exemplar: `Doctor`, in [`tools/xtask/src/asked.rs`](../../../../tools/xtask/src/asked.rs), is `Judge` or `Install`.

Held by NAME-005.

## A machine is one value

**A thing that moves through states is one enum, and each state is a case that carries what holds in it,** so that a state which means nothing cannot be written. Flags and optional fields that are kept in step by care are several copies of one fact.

```rust
// Kept in step by care: `sent` with no `at`, or `sent` and `failed` together, mean nothing.
struct Message { sent: bool, failed: bool, at: Option<Time>, why: Option<Reason> }

// One value: each state carries what holds in it, and nothing else.
enum Message {
    Waiting,
    Sent { at: Time },
    Failed { why: Reason },
}
```

- One change of state is a function from the state and what happened to the next state, or to a refusal. It decides, and does nothing else: [`decide-apart-from-apply.md`](../../../patterns/decide-apart-from-apply.md).
- Match the state first, and what happened inside each arm. A `match` on the pair `(state, event)` invites a `_` arm, and the lints do not look inside a pair.
- A change of state builds the next value whole. No field is set from outside one by one.

Exemplar: `Envelope`, in [`crates/wire/src/envelope.rs`](../../../../crates/wire/src/envelope.rs), is `Answered` or `Refused`, two types, so that no answer holds both a result and an error, or neither.

Held by review, and by SUM-001 for each `match` on it.

## An id is a type, and so is a unit

**An id has a type of its own, and so has an amount,** so that one cannot be passed for another, and each is parsed in one place.

```rust
/// An invoice's id. A text becomes one by `parse` alone.
pub struct InvoiceId(u64);

/// Money, in whole cents. No float becomes one.
pub struct Cents(i64);
```

- The field is private, and the type gives only what makes sense for it: an id is compared and printed, and never added.
- One function reads it from text, and refuses what is malformed. Nothing else builds one.
- A type that leaves the program is defined in `wire`, since that is all that every part may speak.
- Money is a whole number of one fixed unit, and never a float. Time is a type that says whether it is an instant or a length.

Held by review.

## A set that may grow says so

**A set is closed unless it says that it may grow,** and where it leaves the program it says so in its schema, so that an older reader takes a value that a newer program wrote.

- Inside the program a set that may grow is still an enum, matched in full.
- Its schema says no more than that the value is a text, and lists the known values, each with its sentence. `open`, in [`crates/wire/src/open.rs`](../../../../crates/wire/src/open.rs), writes it so, and `Code` in [`crates/wire/src/refusal.rs`](../../../../crates/wire/src/refusal.rs) takes it.
- A reader that meets a value which it does not know keeps it as it came, in a type with a case for that, and passes it on. It never drops it, and never maps it to a default.
- "A published shape only grows" holds of every change that names the file in no [`Shape-Change` trailer](../../../../docs/decisions/2026-12-24-a-published-shape-loses-something-only-where-a-trailer-names-its-file-and-why.md): a field, a type or a value is never taken away or retyped, and a new field is never required of a writer that exists. `cargo xtask gen` writes the schema of what the program writes, so it leaves a field out of `required` where the field says when it is not written, by `#[serde(skip_serializing_if = "…")]`, as `layers` does in [`crates/wire/src/description.rs`](../../../../crates/wire/src/description.rs). A field with no attribute is written as required, and so is one with `#[serde(default)]`, which speaks of reading and only adds a `default` to the schema.

Held by the test `the_schema_admits_what_a_newer_program_may_say`, for a refusal's code, a row, a context and a layer, and for a field that a reader does not know; by OUT-003, for what a change takes away from a schema of [`contracts/`](../../../../contracts/describe.json) or retypes there, and for a field that a published type comes to require.

## Data from outside is read once, at the edge

**What comes from outside is read into a type where it comes in, and nothing further in handles the raw form:** not a text, not a JSON value, not a map of strings.

- A file of settings that the program itself owns is read strictly: an unknown key is refused, never passed over. `Map`, in [`tools/xtask/src/checks/map.rs`](../../../../tools/xtask/src/checks/map.rs), refuses a key that it does not name.
- An answer in the published language is read the other way: a field that the reader does not know is no fault, as the text of [`crates/wire/src/envelope.rs`](../../../../crates/wire/src/envelope.rs) says.
- A state that an outside system reports is read into an enum of ours once, in the adapter. Nothing compares its words anywhere else.

Held by review.

## An older stored shape stops where it is read

**What was stored by an older version is lifted to today's shape by whatever reads it,** so that nothing above the reader knows that the old shape existed. A shape that a newer version wrote, and this one does not know, is left alone: it is never guessed at, and never written back.

A lift stays for as long as anything stored may still hold its version.

Held by review.

## No answer depends on order

**Two runs give the same bytes.** A hash container is never iterated: keep a `Vec` in a stated order, or a `BTreeMap` or a `BTreeSet`, and sort what is printed.

Held by `iter_over_hash_type`, for a `for` over a hash container. A chain of calls over one, as `.keys().copied().collect()` is, passes the lint, and is held by review.
