---
name: architecture
description: "Where code goes in this repository: the row, the context and the layer of a crate, what may import what, how one context reaches another, what a row, a context, a layer or a crate shows before it exists, and how a crate is added and laid out. Use when you plan a change that adds a crate, a module or a file, moves code, adds a dependency, or makes one context call another, and when `cargo xtask verify` prints a finding of MAP-001, MAP-002 or MAP-006."
---

# Architecture

Where code goes. **Code is placed by what it knows and by what it may import, never by what kind of code it is.** This file is an index: what to do before you place anything, which reference to open, and each rule in one line with what holds it.

Two files state the facts, and this skill repeats neither. [`crates/map.toml`](../../../crates/map.toml) lists the rows, the contexts and the layers from the top down, each with a sentence for what it holds and a list of what it may import. [`docs/spec/contexts.md`](../../../docs/spec/contexts.md) says what a context is, and each context's page says which words are its own.

## Before you place anything

1. **Read the map,** whole. It is short, and its comments say how it is read.
2. **Name the change.** List its concepts as nouns, and find for each the page that owns its word: [`placing.md`](references/placing.md).
3. **Place each concept.** Go down the questions of the same reference, and stop at the first yes: the row, then the context, then the layer.
4. **Ask whether the place exists.** A row, a context, a layer and a crate each show something before they exist. What shows nothing is a module of a crate that exists.
5. **Add what is new** as [`the-map.md`](references/the-map.md) says, and lay it out as [`inside-a-crate.md`](references/inside-a-crate.md) says.
6. **Run `cargo xtask verify --fast`.** The check `map` judges each crate by its folder and by what its manifest imports, and the check `dependencies` judges each crate that comes from outside the workspace.

## Which reference to open

| You are about to | Open |
|---|---|
| decide where a behaviour goes; propose a crate, a layer, a context or a row | [`placing.md`](references/placing.md) |
| add a crate, or an import of one crate by another; take a crate from outside the workspace; read a finding of MAP-001, MAP-002 or MAP-006 | [`the-map.md`](references/the-map.md) |
| make one context ask another; use a word or a shape in two contexts | [`across-contexts.md`](references/across-contexts.md) |
| add a module, a folder or a file to a crate; part a file | [`inside-a-crate.md`](references/inside-a-crate.md) |

## The rules, each in one line

[`placing.md`](references/placing.md):

| Rule | Held by |
|---|---|
| Name the change before you place it: each concept, the part that states it, its word | review |
| Place a concept at the first yes | review |
| `api` adapts and never decides, and a host puts the parts together and decides nothing | review |
| A row, a context, a layer and a crate each show something before they exist | review; MAP-002 refuses a crate in a folder that the map does not give |
| A crate that is made ahead of its code says there that it is empty | review |
| No crate draws a person's screens; a front end is a client outside `crates/` that reaches the program in the published language alone | review |
| When no place fits, the map changes, in a pull request of its own, and never by an exception | review |

[`the-map.md`](references/the-map.md):

| Rule | Held by |
|---|---|
| A crate stands in the folder that the map gives it, and its package is named for that folder | MAP-002 |
| Imports run downward only: by row, by layer and by context | MAP-001 |
| A crate of the program imports no tool, and no crate that is outside the workspace's members | MAP-001 |
| A driver is named only by the crates that its line of `deny.toml` lists | MAP-006 |
| Every crate takes the workspace's lints, and sets none of its own | LINTS-001 |
| A crate from outside comes from crates.io, under a licence that `deny.toml` allows | the check `dependencies` |
| A crate from outside is taken with the fewest features, and each feature's reason stands above it | review |
| A finding of the map is never answered by a change to the map in the pull request that it would let through | review |

[`across-contexts.md`](references/across-contexts.md):

| Rule | Held by |
|---|---|
| A context reaches the contexts below it, and never one above or beside it | MAP-001 |
| It reaches one from its own `application`, through that one's `application` alone, or through that of a context between them | MAP-001 |
| A context reaches of a lower one only what that one's `application` publishes from its root | MAP-001; the compiler |
| An application hands up its use cases' values, the `domain` types that a caller reads, its store's port where two stores share a unit, and what its own layers above, or a context above, take from below | review |
| Two contexts speak in those names and in the types of the published language | review |
| A context's stored rows are its own: no other context reads or writes them | review |
| `desks` and `cli` import no context | MAP-001 |
| A word keeps one meaning inside a context, and each context keeps its own sense of a shared word | review |

[`inside-a-crate.md`](references/inside-a-crate.md):

| Rule | Held by |
|---|---|
| From its second file on, a crate's root is its text, its `mod` lines and what it publishes | review |
| A file is named for the one thing that it holds, and none gathers a kind of code | review |
| Nothing is `pub` that its crate does not publish | `unreachable_pub` |
| The modules of a crate import one another in one direction | review |
| A file and a folder each stay inside their size, and a file near it is parted by concept | STRUCT-001, STRUCT-006; review, for how it is parted |

## Pointers

- [`crates/map.toml`](../../../crates/map.toml), the map
- [`crates/AGENTS.md`](../../../crates/AGENTS.md), the hub of the workspace: the words row, layer, crate, host and driver (of an outside system), and when a part gains a hub or a rule card
- [`deny.toml`](../../../deny.toml), the crates from outside: the licences, the sources, and the crates that name each driver
- [`tools/xtask/src/checks/map.rs`](../../../tools/xtask/src/checks/map.rs), what the check `map` reads, and each sentence that it says
- [`docs/spec/contexts.md`](../../../docs/spec/contexts.md), the five contexts, their order, and the words that change meaning
- [`coding-style`](../coding-style/SKILL.md), how the code inside the place is written
- [`decide-apart-from-apply.md`](../../patterns/decide-apart-from-apply.md), why `api` never decides and a host only puts the parts together
- [`ports-as-one-value.md`](../../patterns/ports-as-one-value.md), when a port is earned, and how it arrives
- [`REVIEW.md`](../../../REVIEW.md), what a review reports of a change
