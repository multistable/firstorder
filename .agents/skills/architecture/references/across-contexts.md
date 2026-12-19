# Across contexts

How one context asks another, in which words, and what never crosses. Open this before you make one context call another, and before you use a word or a shape in two of them.

[`docs/spec/contexts.md`](../../../../docs/spec/contexts.md) states the order and the rule, in its section 3, and lists the words that change meaning, in its section 4. This file says what to do about them.

## Downward, and by one way

**A context asks the contexts below it, and never one above or beside it.** The order is the list `contexts` of [`crates/map.toml`](../../../../crates/map.toml), from the top down.

**It asks from its own `application`, and through the other's `application` alone.** No other layer imports anything of another context: a `domain`, a `ports`, an `infrastructure`, an `api` and a `processes` each know their own context only.

So a rule of `domain` that needs a fact of a lower context does not fetch it. The use case of `application` asks the lower context, and hands the answer to the domain as a value.

Held by MAP-001: the list `may_import` of each context, and the list `reaches` of each layer.

## What a lower context never does

A lower context never imports an upper one, and never calls it. Where an upper context must learn what happened below, it asks the lower one, or reads what that one publishes.

Where a rule seems to need a call upward, one of three things is true:

1. The rule belongs to the upper context, which already may ask the lower one.
2. What both need is a shape, and a shape that crosses is the published language's.
3. The two share every word that the rule uses, and the boundary between them is in the wrong place: that is a change to the map, never an import.

Held by MAP-001.

## In which words

**Two contexts speak in the types of the published language,** the crate `wire`. A type of one context's `domain` does not appear in what another context is handed.

**A word keeps one meaning inside a context.** Before you use a word of another context:

1. Read the word on the page of the context that states it, in that context's sense. What the asking context reads from below is listed on its own page, under Reads from below.
2. Where the word is listed in section 4 of [`docs/spec/contexts.md`](../../../../docs/spec/contexts.md), read there which sense is whose, and the other word that a context says in its place; a qualifier in brackets is written only where one part names both senses.
3. A word that the page lists under Never says is not used in that context: not in a name, a comment or a message.

A context that begins to read a word of a lower one gains the word under Reads from below on its page, in the same change.

Held by review.

## What never crosses

- **Stored rows.** A context's stored rows are its own. No other context reads them or writes them: it asks.
- **Ports and adapters.** A context's `ports` and `infrastructure` serve its own `application`.
- **A copy of a type.** Where two contexts may not import each other and both need a shape, the shape is published, in `wire`. It is never written twice and kept in step.

Held by MAP-001, for the imports; by review, for the rest.

## The rows that reach no context

`connectors`, `pages` and `cli` import no context: the map lists `contexts` for none of the three. What they know of the program is the published language. So a web page can do nothing that the command line cannot, and a connector nothing that a program outside could not. The host joins them: at run time a command reaches a context through that context's `api`, in the types of the published language.

Held by MAP-001.
