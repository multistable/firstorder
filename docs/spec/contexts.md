# The contexts

The page of the program's contexts: what a context is, which five there are, the order in which one may use another, and the words whose meaning changes from one to the next. Each context has a page of its own, which states its words, from its first code on.

## 1. What a context is

1. A **context** is a part of the program that decides, with its own words and its own code.
2. A context is a language. Its boundary stands where a word changes meaning: a part earns a context by that test, and is never made one by splitting code.
3. No longer held: statement 1.4 says how a word that two contexts use is treated.
4. A word has one meaning inside a context. Where two contexts mean two things by one word, each keeps its own sense, and a text that speaks of both senses tells them apart, as [`a-word.md`](../../.agents/skills/writing-the-specification/references/a-word.md#one-word-two-meanings) says. The same holds between a context and the map of the workspace. Section 4 points at such words, without listing them all.

## 2. The five

| Context | Grade | What it is about | Its page |
|---|---|---|---|
| flow | core | What happens next to a piece of work. | [`flow.md`](flow.md) |
| landing | core | Whether a change may merge, and merging it. | [`landing.md`](landing.md) |
| board | core | What the work is, and what people decided about it. | [`board.md`](board.md) |
| access | generic | Who is asking, and what they may do. | [`access.md`](access.md) |
| lake | core | The analytical store of the work: its files, and the tables published from them. | none yet: it is written with its first code |

A core context is what the program is for. A generic one answers a question that any such program has to answer.

## 3. The order

1. The four contexts of the work stand in one order, from the top down: flow, landing, board, access.
2. A context may use the contexts below it, and never one above it.
3. A context reaches a lower one through that one's application layer alone, or through that of a context between them, and the two speak in the types of the published language. No context reads another's tables or adapters, and it reaches another's ports only where that context's application hands one up from its root, or where a context between them hands that one up from its own root.
4. access stands at the bottom, because every other context of the work asks it and none builds a model of its own on it.
5. board stands above access, because neither needs the other's rules, and whatever takes a command for the board first asks who is calling.
6. lake stands above the four, apart: it reaches none of them, and none of them reaches it. What it keeps of the work it reads as any client does, in the published language.

## 4. Where a word changes meaning

This table points at words that two parts state in two senses, and at the words that one part says in place of another's. A row names the part and the term as that part states it. What the term means is said there.

The table is an aid to a reader and claims no completeness. Each part states its own words in its `## Language`, and a word with no row is read there. A word gains a row only once a reader has in fact taken one sense of it for another, in a pull request of its own that says where.

| Word | Part | Stated there as |
|---|---|---|
| role | the context board, on [`board.md`](board.md) | **role (of a column)** |
| role | the context access, on [`access.md`](access.md) | **role (of a person)** |
| effect | the context board, on [`board.md`](board.md) | **effect (of a tag)** |
| effect | the context flow, on [`flow.md`](flow.md) | **effect (an act owed outside)** |
| effect | the commands, in [`crates/cli/cli/AGENTS.md`](../../crates/cli/cli/AGENTS.md) | **effect (of a command)** |
| check | the context board, on [`board.md`](board.md) | **check** |
| check | the repository's tools, in [`tools/AGENTS.md`](../../tools/AGENTS.md) | check, which it reads from [`members.toml`](../../members.toml) |
| status | the context landing, on [`landing.md`](landing.md) | **status**, said where the forge says check |
| hold | the context flow, on [`flow.md`](flow.md) | **hold** |
| mark | the context landing, on [`landing.md`](landing.md) | **mark**, said where another might say hold |
| session | the context flow, on [`flow.md`](flow.md) | **session** |
| sign-in | the context access, on [`access.md`](access.md) | **sign-in**, said where another might say session |
| kind | the context access, on [`access.md`](access.md) | **kind (of session)** |
| kind | the context board, on [`board.md`](board.md) | **kind (of an entry, an ask or a link)** |
| type | the context board, on [`board.md`](board.md) | **type (of a card)**, said where another might say kind |
| type | the context access, on [`access.md`](access.md) | **type (of a token)** |
| rule | the repository's tools, in [`tools/AGENTS.md`](../../tools/AGENTS.md) | **rule** |
| rule | the commands, in [`crates/cli/cli/AGENTS.md`](../../crates/cli/cli/AGENTS.md) | **rule** |
| driver | the context flow, on [`flow.md`](flow.md) | **driver (of the engine)** |
| driver | the workspace, in [`crates/AGENTS.md`](../../crates/AGENTS.md) | **driver (of an outside system)** |
| record | the repository, in [`AGENTS.md`](../../AGENTS.md) | **record (of a review)** |
| record | the public prose, in [`docs/AGENTS.md`](../AGENTS.md) | **record** |
| command | the commands, in [`crates/cli/cli/AGENTS.md`](../../crates/cli/cli/AGENTS.md) | **command (of the command line)** |
| command | the context board, on [`board.md`](board.md) | **command (to the board)** |
| reporter | the context access, on [`access.md`](access.md) | **reporter (a role)** |
| reporter | the context board, on [`board.md`](board.md) | **reporter (of a card)** |
| reason | the published language, in [`crates/wire/AGENTS.md`](../../crates/wire/AGENTS.md) | **reason (of a refusal)** |
| reason | the context board, on [`board.md`](board.md) | **reason (in words)** |
| queue | the context flow, on [`flow.md`](flow.md) | **queue (of offers)**, said where another might say line |
| line | the context board, on [`board.md`](board.md) | **line (of the log)** |

Two words are said by no context. **lane** reads as a group of cards to one reader and as a branch of development to the next; the offers that wait for a slot are flow's queue. **ledger** is not said for the record of what happened, which is the log, and board's.

## 5. What this page does not state

- The layers inside a context, and what each may import: [`crates/map.toml`](../../crates/map.toml) states them.
- A context's words: each context's page states its own, and a hub reads them from it and never restates them.
- A context's laws: a law stands on its context's page, with the test that holds it.

## 6. What holds this page

| Statement | Held by |
|---|---|
| The five contexts of section 2, each with its sentence, and their order, 3.1 and 3.6 | `crates/map.toml`, which lists them; the test `the_answer_and_the_map_agree` holds the program's own list to the map. That this page says what the map says is held by review |
| 3.2, and of 3.3 that only an application layer reaches another context, and reaches that one's application layer alone, or that of a context between them; of 3.6, that the lake reaches no context and none reaches it | MAP-001 |
| Every other statement | review |
