# A word

How a word of the program gets its meaning, its owner and its place. Open this before you name a type, a field, a command or a concept that no owner states, before you use a word of another context, and when one word turns out to mean two things.

## Its owner first

**A word is stated by its owner before the code says it: a word that a context owns, on that context's page, and a word of a part that is no context, in that part's hub, its `AGENTS.md`,** so that a word has one definition, and a reader finds it where its owner is. The code and the other hubs that use it follow in the same change.

The parts that are no context each state their words in a hub: the workspace in [`crates/AGENTS.md`](../../../../crates/AGENTS.md), as row, layer and crate; the command line in [`crates/cli/AGENTS.md`](../../../../crates/cli/AGENTS.md), as a command's name; the published shapes in [`crates/wire/AGENTS.md`](../../../../crates/wire/AGENTS.md), as a field of an answer; the repository's tools in [`tools/AGENTS.md`](../../../../tools/AGENTS.md), as a word of a rule; the specification in [`docs/AGENTS.md`](../../../../docs/AGENTS.md); and the repository as a whole in the root [`AGENTS.md`](../../../../AGENTS.md). A further word enters with the change that first makes it a type, a field of the published language or a command: its owner states it first, and the code is named from it.

1. **Search before you coin.** Read the `## Language` of the four contexts' pages and of the hubs, and section 4 of [`docs/spec/contexts.md`](../../../../docs/spec/contexts.md). A word that has an owner is not coined again: use it in its owner's sense, or choose another.
2. **Find the owner:** the context that decides the thing, or the part that is no context and holds it. A word that is said of the workspace and not of the program, as row, layer and crate are, is no context's: the hub of the workspace owns those, and [`crates/map.toml`](../../../../crates/map.toml) lists what each one names.
3. **Define it where its owner states its words,** under Owns, in one sentence.
4. **Spell it the same everywhere:** in a type's name, in a message, in a test's three parts and in a hub.

Held by review.

## The four parts of `## Language`

**A `## Language` has up to four parts, in this order,** on a context's page and in a hub alike. A hub leaves out a part that has nothing to say; a context's page keeps the part, and says so in it. A context's hub repeats its page's words: the page is their home, and holds where the two differ.

| Part | What it holds | Its form |
|---|---|---|
| Owns | each word that the context decides, with its meaning | a list: the word in bold, a colon, one sentence |
| Reads from | each word of another owner that this one uses: on a context's page it is headed Reads from below, since a context reads only the contexts below it | one sentence that names the words by their owner, and says that each keeps its owner's sense |
| Translates at | where a word of an outside system becomes one of ours, and which becomes which | one sentence that names the place, most often the context's infrastructure layer, and the words on both sides, or that says that the context has no such place |
| Never says | each word that the context refuses, and what it says in its place | one sentence, the words parted by semicolons |

- **Owns: one sentence to a word, in the context's own sense.** A word inside the sentence that is no word of this context, and that a reader may not know, is explained where it stands: "The forge is the service that holds the repositories and their pull requests."
- **Reads from below lists only what stands below,** in the order of the contexts. A context that is the lowest says that it reads nothing.
- **A word that is read keeps its owner's sense.** On a page, a word that another context owns is used only as its owner defines it. Where this context means something else by it, the word is not read: see the next section.
- **Never says names the word and what is said in its place.** Two words are said by no context, lane and ledger, and each page lists both.

Exemplar: [`docs/spec/landing.md`](../../../../docs/spec/landing.md).

Held by review.

## One word, two meanings

**A word has one meaning inside a context. Where two contexts mean two things by one word, each owns its sense under a qualifier, or one of the two takes another word,** so that a sentence never has to be read twice to learn which is meant.

| The case | What is done | As |
|---|---|---|
| both senses are needed, and each is at home in its context | each owns the word with a qualifier in brackets | **role (of a column)**, board's, and **role (of a person)**, access's |
| one sense has a plain word of its own | that context takes the other word, and lists the first under Never says | landing says **status** for what the forge calls a check |
| the word reads two ways to any reader | no context says it | lane |

Then the word gains its row in section 4 of [`docs/spec/contexts.md`](../../../../docs/spec/contexts.md): the word, its meanings, and what is said. The same holds between a context and the map of the workspace.

That table, the contexts and their order change only in a pull request of their own: [`a-change.md`](a-change.md#the-contexts-their-order-and-the-word-table).

Held by review.

## A word in the code

A word of a page is the name of its type. The page of the contexts says **context**, and the type is `Context`, in [`crates/wire/src/context.rs`](../../../../crates/wire/src/context.rs). No second name stands for the same thing in a field, a function or a message.

- **An outside system's word stops at the place that the page names under Translates at.** Past it, the code says ours.
- **A word that the page lists under Never says is in no name:** not in a type, a field, a command or a message.

Held by review.
