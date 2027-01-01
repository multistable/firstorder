# A word

How a word of the program gets its meaning and its home. Open this before you name a type, a field, a command or a concept that no part states, before you use a word of another context, and when one word turns out to mean two things.

## Its home first

**A word is stated in the `## Language` of the part that uses it, in that part's sense, before the code says it,** so that within one part a word has one definition. Each context keeps its own sense of a word that another context also uses, and no part holds a word for the whole repository. The code and the other guides that use a word follow in the same change. A change names each word it adds or gives a new sense, and the `## Language` that states it.

**A part's words have one home, the one place they are stated: a context's, its page of `docs/spec/`, since the specification is the published language an outside reader reads; any other part's, its hub, its `AGENTS.md`.** A hub that needs a context's words reads them from the page, with a link, and never restates a definition.

A part that is no context states its words in its hub, under Owns of the hub's `## Language`. A hub whose Owns lists a word is such a home; a hub that says there that it owns no word is none. Among them: the workspace in [`crates/AGENTS.md`](../../../../crates/AGENTS.md), as row, layer and crate; the command line in [`crates/cli/cli/AGENTS.md`](../../../../crates/cli/cli/AGENTS.md), as a flag, and in the hub of its `src/`, as a command's name; the published shapes in [`crates/wire/AGENTS.md`](../../../../crates/wire/AGENTS.md), as a field of an answer; the repository's tools in [`tools/AGENTS.md`](../../../../tools/AGENTS.md), as a word of a rule; the specification in [`docs/AGENTS.md`](../../../../docs/AGENTS.md); and the repository as a whole in the root [`AGENTS.md`](../../../../AGENTS.md). A further word enters with the change that first makes it a type, a field of the published language or a command: its owner states it first, and the code is named from it.

1. **Search before you coin.** Read the `## Language` of the contexts' pages and of the hubs, and section 4 of [`docs/spec/contexts.md`](../../../../docs/spec/contexts.md). A word already stated is not coined again for the same thing: read it in the sense its part states. Where this part means something else, it keeps its own sense in its own `## Language`.
2. **Find its home:** the context that decides the thing, or the part that is no context and holds it. A word that is said of the workspace and not of the program, as row, layer and crate are, is no context's: the hub of the workspace owns those, and [`crates/map.toml`](../../../../crates/map.toml) lists what each one names.
3. **Define it in its home's `## Language`,** under Owns, in one sentence.
4. **Spell it the same everywhere:** in a type's name, in a message, in a test's three parts and in a hub.

Held by review. WORD-004 asks a model, as advice, whether a file of a context says its concepts in its page's words.

## The four parts of `## Language`

**A `## Language` has up to four parts, in this order,** on a context's page and in a hub alike. A hub leaves out a part that has nothing to say; a context's page keeps the part, and says so in it. A hub reads a context's words from its page and never restates them.

| Part | What it holds | Its form |
|---|---|---|
| Owns | each word that the context decides, with its meaning | a list: the word in bold, a colon, one sentence |
| Reads from | each word of another owner that this one uses: on a context's page it is headed Reads from below, since a context reads only what stands below it | one sentence that names the words by their owner, and says that each keeps its owner's sense |
| Translates at | where a word of an outside system becomes one of ours, and which becomes which | one sentence that names the place, most often the context's infrastructure layer, and the words on both sides, or that says that the context has no such place |
| Never says | each word that the context refuses, and what it says in its place | one sentence, the words parted by semicolons |

- **Owns: one sentence to a word, in the context's own sense.** A word inside the sentence that is no word of this context, and that a reader may not know, is explained where it stands, as board's **column** explains an install: "An install is one running set-up of the program, which holds one organisation or several."
- **Reads from below lists only what stands below,** the contexts in their order, then a crate of a row below them, by its hub. A word whose owner is a hub that is no crate's, as [the charts' hub](../../../../charts/AGENTS.md) owns **cell**, is read from that hub, after those. A context that is the lowest says that it reads no context's word.
- **A word that is read keeps its owner's sense.** On a page, a word that another context owns is used only as its owner defines it. Where this context means something else by it, the word is not read: see the next section.
- **Never says names the word and what is said in its place.** Two words are said by no context, lane and ledger, and each page lists both.

Exemplar: [`docs/spec/landing.md`](../../../../docs/spec/landing.md).

Held by review.

## One word, two meanings

**A word has one meaning inside a part. Where two parts mean two things by one word, each keeps its own sense in its own `## Language`.** A text that must speak of both senses tells them apart: by a qualifier in brackets, by another word, or by naming the part whose sense it is, so that a sentence never has to be read twice to learn which is meant. A qualifier, where a part writes one, is part of the word.

| The case | What is done | As |
|---|---|---|
| both senses are needed, and each is at home in its context | each keeps the word in its own sense, and writes the qualifier where its text meets the other sense | board owns **role (of a column)** and reads **role (of a person)** from access, so both write the qualifier |
| one sense has a plain word of its own | that context takes the other word, and lists the first under Never says | landing says **status** for what the forge calls a check |
| the word reads two ways to any reader | no context says it | lane |

The same holds between a context and the map of the workspace.

Section 4 of [`docs/spec/contexts.md`](../../../../docs/spec/contexts.md) points at words that two parts state in two senses: a row names the word, the part, and the term as the part states it, and restates no meaning. The table lists no such word for the sake of being whole. A word gains a row there only once a reader has in fact taken one sense of it for another, in a pull request that says where, and never because it has two senses: each sense is stated once, in its part's `## Language`.

That table, the contexts and their order change only in a pull request of their own: [`a-change.md`](a-change.md#the-contexts-their-order-and-the-word-table).

Held by review.

## A word in the code

A word of a page is the name of its type. The page of the contexts says **context**, and the type is `Context`, in [`crates/wire/src/map/context.rs`](../../../../crates/wire/src/map/context.rs). No second name stands for the same thing in a field, a function or a message.

- **An outside system's word stops at the place that the page names under Translates at.** Past it, the code says ours.
- **A word that the page lists under Never says is in no name:** not in a type, a field, a command or a message.

Held by review.
