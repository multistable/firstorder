# The contexts

The page of the program's contexts: what a context is, which four there are, the order in which one may use another, and the words whose meaning changes from one to the next. Each context has a page of its own, which states its words.

## 1. What a context is

1. A **context** is a part of the program that decides, with its own words and its own code.
2. A context is a language. Its boundary stands where a word changes meaning: a part earns a context by that test, and is never made one by splitting code.
3. No longer held: statement 1.4 says how a word that two contexts use is treated.
4. A word has one meaning inside a context. Where two contexts mean two things by one word, each keeps its own sense, and a text that speaks of both senses tells them apart, as [`a-word.md`](../../.agents/skills/writing-the-specification/references/a-word.md#one-word-two-meanings) says. The same holds between a context and the map of the workspace. Section 4 lists every such word.

## 2. The four

| Context | Grade | What it is about | Its page |
|---|---|---|---|
| flow | core | What happens next to a piece of work. | [`flow.md`](flow.md) |
| landing | core | Whether a change may merge, and merging it. | [`landing.md`](landing.md) |
| board | core | What the work is, and what people decided about it. | [`board.md`](board.md) |
| access | generic | Who is asking, and what they may do. | [`access.md`](access.md) |

A core context is what the program is for. A generic one answers a question that any such program has to answer.

## 3. The order

1. The contexts stand in one order, from the top down: flow, landing, board, access.
2. A context may use the contexts below it, and never one above it.
3. A context reaches a lower one through that one's application layer alone, and the two speak in the types of the published language. No context reads another's tables, ports or adapters.
4. access stands at the bottom, because every context asks it and none builds a model of its own on it.
5. board stands above access, because neither needs the other's rules, and whatever takes a command for the board first asks who is calling.

## 4. Where a word changes meaning

Each sense of a word whose meaning changes from one part to the next has a row, and so has the word one part says in place of another's. A word with one sense everywhere is stated in its part's `## Language` alone.

| Word | Part | What it means there |
|---|---|---|
| role | the context board | what a column means to the program, stated as **role (of a column)** |
| role | the context access | what a person may do, stated as **role (of a person)** |
| effect | the context board | what a tag makes the program do, stated as **effect (of a tag)** |
| effect | the context flow | an act that the program owes the outside, stated as **effect (an act owed outside)** |
| effect | the commands, in [`crates/cli/cli/AGENTS.md`](../../crates/cli/cli/AGENTS.md) | what a command does to what it reaches: it reads, it writes or it destroys; stated as **effect (of a command)** |
| check | the context board | a condition of the program's own on a card or on its change |
| check | the repository's tools, in [`tools/AGENTS.md`](../../tools/AGENTS.md) | a command that a change to a member owes |
| status | the context landing | a result that the forge, the service that holds the repositories, reports on a pull: what the forge itself calls a check |
| hold | the context flow | a tag's effect that stops turns, writes or landing |
| mark | the context landing | what keeps a merged change from production, as `prod-hold`, where another might say hold |
| session | the context flow | an agent's conversation |
| sign-in | the context access | a person signed in to the web pages, where another might say session |
| kind | the context access | what a session may read and do, building or investigating, stated as **kind (of session)**; kind alone means this one |
| kind | the context board | which sort an entry, an ask or a link is, where it only names a field, stated as **kind (of an entry, an ask or a link)** |
| type | the context board | what a tag gives a card, where another might say kind |
| rule | the repository's tools, in [`tools/AGENTS.md`](../../tools/AGENTS.md) | what must hold of the tree, with its reason and what holds it |
| rule | the commands, in [`crates/cli/cli/AGENTS.md`](../../crates/cli/cli/AGENTS.md) | a named decision of the program that a recorded case asks, and that the host's table of rules answers |
| driver | the context flow | what wakes flow for a card that is due, stated as **driver (of the engine)**; the engine is flow at work, what takes a card from one step to the next |
| driver | the workspace, in [`crates/AGENTS.md`](../../crates/AGENTS.md) | a library that speaks to an outside system, stated as **driver (of an outside system)** |
| record | the repository, in [`AGENTS.md`](../../AGENTS.md) | the comment by which a reader accepts a change at one commit, stated as **record (of a review)** |
| record | the public prose, in [`docs/AGENTS.md`](../AGENTS.md) | one file of `decisions/`, which says why a decision was made |
| command | the commands, in [`crates/cli/cli/AGENTS.md`](../../crates/cli/cli/AGENTS.md) | one entry of `COMMANDS`, what a caller types after the program's name, stated as **command (of the command line)** |
| command | the context board | what a caller asks of the board, which the board's rules judge, stated as **command (to the board)** |
| reporter | the context access | a role whose holder may only create cards, comment, and answer what is asked of them, stated as **reporter (a role)** |
| reporter | the context board | the person who asked for a card, whatever their role, stated as **reporter (of a card)** |
| reason | the published language, in [`crates/wire/AGENTS.md`](../../crates/wire/AGENTS.md) | a finer cause, in a refusal, where its code groups several, stated as **reason (of a refusal)** |
| reason | the context board | why, given in words, as a decline's or a withdrawal's, stated as **reason (in words)** |
| line | the context flow | the cards that wait for a slot, in their order |
| line | the context board | one record of the log, about one card or about the install, stated as **line (of the log)** |

Two words are said by no context. **lane** reads as a group of cards to one reader and as a branch of development to the next; the cards that wait for a slot are flow's line. **ledger** is not said for the record of what happened, which is the log, and board's.

## 5. What this page does not state

- The layers inside a context, and what each may import: [`crates/map.toml`](../../crates/map.toml) states them.
- A context's words: each context's page states its own, and a hub reads them from it and never restates them.
- A context's laws: a law stands on its context's page, with the test that holds it.

## 6. What holds this page

| Statement | Held by |
|---|---|
| The four contexts of section 2, each with its sentence, and their order, 3.1 | `crates/map.toml`, which lists them; the test `the_answer_and_the_map_agree` holds the program's own list to the map. That this page says what the map says is held by review |
| 3.2, and of 3.3 that only an application layer reaches another context, and reaches that one's application layer alone | MAP-001 |
| Every other statement | review |
