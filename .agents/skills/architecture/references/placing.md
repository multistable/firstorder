# Placing

Where a behaviour goes, and what a row, a context, a layer or a crate shows before it exists. Open this when a change brings a concept that has no place.

## Name the change first

**Before you choose a folder, list the concepts of the change, each with its owner and its word,** so that a concept is placed by what it knows, and never by what kind of code it is.

1. Write each concept as a noun: a card, a turn, a pull, a token.
2. Find the owner that lists the word under Owns: a context's page of [`docs/spec/`](../../../../docs/spec/contexts.md), or the hub, the `AGENTS.md`, of a part that is no context: [`a-word.md`](../../writing-the-specification/references/a-word.md#its-home-first) says which hubs own words. The owner is where the concept is decided.
3. Use the word as its owner spells it, with its qualifier where it has one. A word that an owner lists under Never says is not used there.
4. A concept that nobody owns gains its word with its owner in the same change. A word of a context enters its page first, as [`docs/AGENTS.md`](../../../../docs/AGENTS.md) says.

A name such as `manager`, `handler` or `service` names a kind of code and no concept. Where one is all that fits, the concept has not been found.

Held by review.

## Stop at the first yes

**Go down the questions in order, and place the concept at the first yes,** so that two people place one concept alike. Each question is the sentence of a row or of a layer in [`crates/map.toml`](../../../../crates/map.toml).

The row:

1. Is it a program that somebody runs, and not a pool's runner, a turn's host or a pool's egress? `hosts`.
2. Does it hear and tell one outside system where a board's people are met, or is it code that only such crates share? `desks`.
3. Is it a command, the typed client, a pool's runner, a turn's host or a pool's egress? `cli`.
4. Does it decide, in the words of one context? `contexts`: then the context and the layer, below.
5. Is it a closed language and its reader, which knows no word of the program? `mechanisms`. Its code and its tests use no context's word in that context's sense: a word it shares with a context is in the sense of the language it reads, and its hub tells the two apart.
6. Is it how a request over HTTP is read or its answer written, the same whichever endpoint it reaches? `http`. What one context alone does to a request, such as the fix of a code of its own, is that context's `api`.
7. Is it a shape that leaves the program? `wire`.
8. Is it a helper that decides nothing and knows no part of the program? `utils`.

Two of the questions are easily answered too soon:

- **A provider is a system outside where a board's people are met.** A system outside that one context needs for its own work is that context's `infrastructure`: landing reads the forge, the service that holds the repositories, there, as [`docs/spec/landing.md`](../../../../docs/spec/landing.md) says.
- **A crate of `utils` that a layer of a context is to import enters that layer's list in the map first.** No layer lists the row whole: a layer's list names a single crate of it by its path, as the list of `infrastructure` does. The line is a change to the map, in a pull request of its own, ahead of the code.

The repository's own tool is none of these: it stands in `tools/`, outside the rows. No crate draws a person's screens; a front end is a client outside `crates/` that reaches the program in the published language alone, as any client does.

The context is the one whose page owns the concept's word. A behaviour that needs the words of two contexts stands in the upper of the two, and asks the lower one for what is the lower one's to decide: [`across-contexts.md`](across-contexts.md).

The layer, inside the context:

1. Does it take a caller's request off a transport, and hand back the answer? `api`.
2. Is it long coordination that keeps state? `processes`.
3. Does it speak to a driver or to an outside system? `infrastructure`. The outside system's own names stay there, where they are translated, and enter no other module of the context.
4. Is it a trait that the layers above call and `infrastructure` implements? `ports`.
5. Does it decide, from values alone, with no clock, no network, no file and no randomness? `domain`.
6. Does it apply what the domain decided, and talk to ports? `application`.

Held by review. Once the crate exists, MAP-001 holds what it imports, which is what its place lets it know.

## What each place may not do

- **A host puts the parts together, and decides nothing.** It reads the process's words and settings, makes each real value, hands them down, and exits with the status that it is given.
- **`api` adapts a transport, and never decides.** It reads a request into the published language's types, calls one use case, and writes the answer. A rule that is found there belongs to `domain`.
- **`domain` reaches nothing.** What it needs of the outside arrives as a value, and so does the time.

[`decide-apart-from-apply.md`](../../../patterns/decide-apart-from-apply.md) is the pattern under all three. Held by review, but for what MAP-001 and the lints of that pattern refuse.

## Placed on main

| Behaviour | Decided in | What else takes part |
|---|---|---|
| A line that is no command is refused, with what to run in its place. | [`crates/cli/cli/src/answers.rs`](../../../../crates/cli/cli/src/answers.rs): how a caller's words are read is the command line's | the code and the shape of a refusal are published, so the one is in [`crates/wire/src/refusal/code.rs`](../../../../crates/wire/src/refusal/code.rs) and the other in [`crates/wire/src/refusal.rs`](../../../../crates/wire/src/refusal.rs); [`crates/hosts/firstorder/src/main.rs`](../../../../crates/hosts/firstorder/src/main.rs) opens the output and exits |
| `describe` names the contexts. | [`crates/wire/src/map/context.rs`](../../../../crates/wire/src/map/context.rs): the list leaves the program | the test `the_answer_and_the_map_agree` holds the list to the map |
| A value of a set that may grow is read by an older reader. | [`crates/wire/src/open.rs`](../../../../crates/wire/src/open.rs): how a set is published is the published language's | |

## A command touches three places

A new command is a type in `wire`, its entry, a `Command` with its `Effect`, which stands with its leaf in the leaf's own file and is listed in `COMMANDS`, in [`crates/cli/cli/src/commands.rs`](../../../../crates/cli/cli/src/commands.rs), and, where it decides anything, a rule in one `domain`. `describe` decides nothing, and has the first two. A context's first command also brings the layers that it needs: the count is of what a command adds once they stand. A change that needs a fourth place for one command says why in its pull request: it is the sign that some place takes commands one by one where it should take them as a list.

Held by the test `each_command_answers_as_every_command_must`, for a command that is listed; by review, for the count.

## What a place shows before it exists

**A row, a context, a layer and a crate each exist for a reason that a module cannot give,** so that the tree grows only where a boundary needs holding. What shows none is a module of a crate that exists.

| It is | It shows |
|---|---|
| a row | a rule of import that no row has |
| a context | a word that means one thing in it, and another in a context that exists |
| a layer, in a context | code that the layer's sentence describes. A context has only the layers that it has code for |
| a second crate in a layer | a second adapter, which is the code that implements a port for one outside system: a layer is one crate until then |
| a crate elsewhere | a boundary that a module cannot hold: a second program, one outside place, the code that names a driver, one closed language |
| a crate of `utils` | besides: two crates that use it, and no decision in it. Where a layer of a context is to import it, its line in that layer's list of the map comes first, in a pull request of its own |

A context is never made by splitting code. Two parts that mean the same by every word are one context, however large.

**Whoever makes a crate ahead of its code says there that it is empty,** so that nobody looks in it for what is not built. The first line of its root, which its hub repeats, ends with "Today the crate is empty."; its manifest says so too; and its hub's command says that it builds the crate, which holds no test yet. The change that brings its first code takes these words out.

Held by review. MAP-002 refuses a crate in a folder that names no row, or no context and layer, of the map.

## When no place fits

**When no place fits, the map is wrong, and the map changes: never by an exception.**

Stop that part of the work, and say which concept it is, which questions it failed, and what it would need to import. A change to the map is a pull request of its own, which the maintainer approves, as [`docs/AGENTS.md`](../../../../docs/AGENTS.md) says of the contexts and their words.

Held by review.
