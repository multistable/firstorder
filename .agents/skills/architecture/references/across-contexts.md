# Across contexts

How one context asks another, in which words, and what never crosses. Open this before you make one context call another, and before you use a word or a shape in two of them.

[`docs/spec/contexts.md`](../../../../docs/spec/contexts.md) states the order and the rule, in its section 3, and points at words that two parts state in two senses, in its section 4. This file says what to do about them.

## Downward, and by one way

**A context asks the contexts below it, and never one above or beside it.** The order is the list `contexts` of [`crates/map.toml`](../../../../crates/map.toml), from the top down.

**It asks from its own `application`, and through the other's `application` alone, or through that of a context between them.** No other layer imports anything of another context: a `domain`, a `ports`, an `infrastructure`, an `api` and a `processes` each import their own context only. What one of them needs of a lower context, its own `application` hands it, as the last case of *What an application hands up* says.

So a rule of `domain` that needs a fact of a lower context does not fetch it. The use case of `application` asks the lower context, and hands the answer to the domain as a value.

Held by MAP-001: the list `may_import` of each context, and the list `reaches` of each layer.

## What a lower context never does

A lower context never imports an upper one, and never calls it. Where an upper context must learn what happened below, it asks the lower one, or reads what that one publishes.

Where a rule seems to need a call upward, one of three things is true:

1. The rule belongs to the upper context, which already may ask the lower one.
2. What both need is a shape: the lower context's `application` hands it up, or, where it leaves the program, it is the published language's, in `wire`.
3. The two share every word that the rule uses, and the boundary between them is in the wrong place: that is a change to the map, never an import.

Held by MAP-001.

## What an application hands up

**What a context's `application` publishes from its root, `lib.rs`, is all that a context above reaches of it, and nothing else of the context is reached.** Its `pub use` lines, and a `pub mod` where it has one, name each thing that it hands up. A context above imports that crate alone of the lower context, and the compiler lets it reach only what the root publishes.

An application may hand up four kinds of thing:

1. **Its use cases, and the values that they take and answer; and, under a `testing` feature, a stand-in for a port that they take,** which the tests of the context and of the parts above it build the use cases over. Landing hands up nothing else: `Landing`, `Asking` and `Failed`, and, under the feature, the module `testing`, its stand-in for the forge, in [`crates/contexts/landing/application/src/lib.rs`](../../../../crates/contexts/landing/application/src/lib.rs), and its hub names them.
2. **The types of its `domain` that a caller reads,** by their own names. Board's root hands up `Card`, `Decision` and `Gate`, among others, and flow's use cases read a card with them: [`crates/contexts/flow/application/src/advance.rs`](../../../../crates/contexts/flow/application/src/advance.rs).
3. **Its store's port, and the port's failure, where its store and a store of a context above write in one unit.** The upper use case takes the lower port, and binds the two stores' units to one type: flow's store writes in a unit of board's `Store`, and access's store in a unit that board's use case begins, in [`crates/contexts/board/application/src/first_token.rs`](../../../../crates/contexts/board/application/src/first_token.rs).
4. **What it takes from a lower context, for its own layers above it,** which reach no other context, **or for a context above it,** which reaches the lower one through it. Board's root holds a module `access`, through which board's `api` and flow's use cases take access's store, and flow's root hands up landing's `Landing`, `Asking` and `Failed`, of which flow's `processes` reads `Failed`, and, under `testing`, landing's stand-in, over which the tests of flow's `processes` read a card's pulls.

Hand up only what a caller above uses. Where a use case can answer in a value of its own, as landing's does, its callers hold no port and no `domain` type of it.

Held by MAP-001, for the crate that a context above imports; by the compiler, for what that crate publishes; by review, for what it hands up.

## In which words

**Two contexts speak in the names that the lower one's `application` publishes, and in the types of the published language,** the crate `wire`, which every context may import.

**A word keeps one meaning inside a context.** Before you use a word of another context:

1. Read the word on the page of the context that states it, in that context's sense. What the asking context reads from below is listed on its own page, under Reads from below.
2. Where the word has a row in section 4 of [`docs/spec/contexts.md`](../../../../docs/spec/contexts.md), read there which part states which term, and the other word that a context says in its place. What a term means is on its part's page.
3. A word that the page lists under Never says is not used in that context: not in a name, a comment or a message.

A context that begins to read a word of a lower one gains the word under Reads from below on its page, in the same change.

Held by review.

## What never crosses

- **Stored rows.** A context's stored rows are its own. No other context reads them or writes them: it asks.
- **Its other crates.** No context imports another's `domain`, `ports`, `infrastructure`, `api` or `processes`: what it reads of them, the lower `application` hands up. An adapter is reached by no context but its own: the host makes it once, and hands it to the use cases as the value of its port, as [`ports-as-one-value.md`](../../../patterns/ports-as-one-value.md) says.
- **A copy of a type.** A context that needs a shape of a lower one takes the name that the lower `application` hands up, and a shape that leaves the program is `wire`'s. It is never written twice and kept in step.

Held by MAP-001, for the imports; by review, for the rest.

## The rows that reach no context

`desks` and `cli` import no context: the map lists `contexts` for neither. What they know of the program is the published language. So a provider's crate can do nothing that a program outside could not. The host joins them: at run time a command reaches a context through that context's `api`, in the types of the published language.

Held by MAP-001.
