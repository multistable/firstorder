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
| effect | the commands, in [`crates/cli/AGENTS.md`](../../crates/cli/AGENTS.md) | what a command does to what it reaches: it reads, it writes or it destroys; stated as **effect (of a command)** |
| check | the context board | a condition of the program's own on a card or on its change |
| check | the repository's tools, in [`tools/AGENTS.md`](../../tools/AGENTS.md) | a command that a change to a member owes |
| status | the context landing | a result that the forge, the service that holds the repositories, reports on a pull or on a commit: what the forge calls a check, a conflict or a review. One that has a name is a **named status** |
| hold | the context flow | a tag's effect that stops turns, writes or landing |
| hold | the context board | of a card: to be its **holder**, the one who may act on it; a person's **take** is the act of holding it |
| hold | the context board | of a stage: a check, or a tag's requirement, holds up a stage until the check passes; landing reads it of `merge` |
| hold | the repository's tools, in [`tools/AGENTS.md`](../../tools/AGENTS.md) | of a path: a file or a folder that `xtask/door.toml` lists, stated as **held path** |
| mark | the context landing | what keeps a merged change from production, as `prod-hold`, where another might say hold |
| session | the context flow | an agent's conversation |
| sign-in | the context access | a person signed in to the web pages, where another might say session |
| kind | the context access | what a session may read and do, building or investigating, stated as **kind (of session)** |
| kind | the context access | whom a token is given to, which says how long it lasts, stated as **kind (of a token)** |
| kind | the context board | which sort an entry, an ask or a link is, where it only names a field, stated as **kind (of an entry, an ask or a link)** |
| type | the context board | what a tag gives a card, where another might say kind |
| rule | the repository's tools, in [`tools/AGENTS.md`](../../tools/AGENTS.md) | what must hold of the tree, with its reason and what holds it |
| rule | the commands, in [`crates/cli/AGENTS.md`](../../crates/cli/AGENTS.md) | a named decision of the program that a recorded case asks, and that the host's table of rules answers |
| driver | the context flow | what wakes flow for a card that is due, stated as **driver (of the engine)**; the engine is flow at work, what takes a card from one step to the next |
| driver | the workspace, in [`crates/AGENTS.md`](../../crates/AGENTS.md) | a library that speaks to an outside system, stated as **driver (of an outside system)** |
| record | the repository, in [`AGENTS.md`](../../AGENTS.md) | the comment by which a reader accepts a change at one commit, stated as **record (of a review)** |
| record | the public prose, in [`docs/AGENTS.md`](../AGENTS.md) | one file of `decisions/`, which says why a decision was made |
| command | the commands, in [`crates/cli/AGENTS.md`](../../crates/cli/AGENTS.md) | one entry of `COMMANDS`, what a caller types after the program's name, stated as **command (of the command line)** |
| command | the context board | what a caller asks of the board, which the board's rules judge, stated as **command (to the board)** |
| reporter | the context access | a role whose holder may only create cards, comment, and answer what is asked of them, stated as **reporter (a role)** |
| reporter | the context board | the person who asked for a card, whatever their role, stated as **reporter (of a card)** |
| reason | the published language, in [`crates/wire/AGENTS.md`](../../crates/wire/AGENTS.md) | a finer cause, in a refusal, where its code groups several, stated as **reason (of a refusal)** |
| reason | the context board | why, given in words, as a decline's or a withdrawal's, stated as **reason (in words)** |
| line | the context flow | the cards that wait for a slot, in their order |
| line | the context board | one record of the log, about one card or about the install, stated as **line (of the log)** |
| store | the context board | what keeps the log, the cards, the policies and the receipts of the commands' keys |
| store | the context access | what keeps the actors and the tokens; on access's page, store alone means this one |
| store | the context flow | what keeps the lease, the engine's place in the feed and each card's due time, stated as **store (of the flow)** |
| failure | the context board | why the store did not do what it was asked: busy, lost, raced, called out of order or corrupt, stated as **failure (of the store)** |
| failure | the context access | why its own store did not: busy, lost, misused or corrupt, none of them a race, stated as **failure (of the store)** too |
| failure | the context flow | why the store (of the flow) did not: each of board's cases but the race, or superseded, where the lease is another engine's |
| failure | the context landing | why the forge left one pull unread, stated as **failure (of the forge)** |
| failure | the helpers, in [`crates/utils/AGENTS.md`](../../crates/utils/AGENTS.md) | why Postgres did not do what it was asked, or why a transaction refused a step out of order, stated as **failure (of Postgres)** |
| state | the context board | where a check stands, stated as **state (of a check)** |
| state | the context landing | whether a pull is open, merged or closed without merging, stated as **state (of a pull)** |
| state | the context landing | where a run of a named status stands, stated as **state (of a status)** |
| state | the context flow | where a card's turn stands, as the rows of the table of law 1 give it |
| number | the context board | a card's number on its board, from 1, stated as **number (of a card)** |
| number | the context flow | a whole number from 1 that names a turn, an attempt, a session or a lease without an id, stated as **number (of a turn, an attempt, a session or a lease)** |
| key | the context board | a text that names one thing among its like, stated as **key (of a command)**, **key (of a card)** and **key (of an option)** |
| key | the helpers, in [`crates/utils/AGENTS.md`](../../crates/utils/AGENTS.md) | what a caller takes in a transaction beside a rank: half of a **step (of a transaction)** |
| step | the context flow | the one thing decided next for a card, from a closed set |
| step | the helpers, in [`crates/utils/AGENTS.md`](../../crates/utils/AGENTS.md) | a rank and a key that a caller takes in a transaction, as it takes a lock, stated as **step (of a transaction)** |
| step | the context board | one thing that an agent does in a turn, of which a note tells one; a tag's runner says how many a turn may take, published as `steps` |
| commit | the context landing | one state of a repository's files, named by its id |
| commit | the context board | of a command: kept by the store, as its receipt says, stated as **committed (of a command)** |
| close | the context board | of a card: to end it, saying how, which puts it in done or in dropped |
| close | the context landing | of a pull: closed without merging, a case of its state (of a pull) |
| follow | the context flow | of a move: the platform's move that a line (of the log) calls for **follows** that line |
| follow | the context board | of a reader of the feed: to read the log in order from its place, as a **follower** does |
| place | the context board | of a reader of the feed: where it stands, which a follower keeps; flow states its engine's as **place (of the engine)** |
| place | the workspace, in [`crates/AGENTS.md`](../../crates/AGENTS.md) | a crate's folder, which says what its code may import |
| place | the context access | an outside place: where, outside the program, an actor has a name by which a connector knows them |
| address | the context access | a person's email address as access keeps it, its case folded, stated as **address (of a person)** |
| address | the helpers, in [`crates/utils/AGENTS.md`](../../crates/utils/AGENTS.md) | the URL that says which database to connect to, stated as **address (of a database)** |
| address | the commands, in [`crates/cli/AGENTS.md`](../../crates/cli/AGENTS.md) | the host and the port where `serve` takes connections, stated as **address to listen on (of `serve`)** |
| address | the context board | where a thing outside the board is, which the locator of a target (of a link) holds |
| credentials | the published language, in [`crates/wire/AGENTS.md`](../../crates/wire/AGENTS.md) | what `serve --first-token` writes, a URL and a token, stated as **credentials (file)** |
| credentials | the context landing | what the program shows the forge, so that the forge knows who asks |
| page | the public prose, in [`docs/AGENTS.md`](../AGENTS.md) | one file of `spec/`, on one context or on one area |
| page | the context access | the web page, one of the program's two surfaces, where a person sends a command from |
| act | the context access | what an actor did: a person, an agent or the platform |
| act | the context board | a command decided in a unit that a context above opened, with no key, stated as **act (on a card)** |
| review | the context landing | an account's word on a pull as a whole, as the forge holds it: approved, changes asked, or dismissed |
| review | the repository, in [`REVIEW.md`](../../REVIEW.md) | what a change is given before it lands: its reads, as that file states them |
| read | the context landing | what the forge says of one pull at one moment, stated as **read (of a pull)** |
| read | the repository, in [`AGENTS.md`](../../AGENTS.md) | one reading of a change by someone who wrote none of it, which leaves a record (of a review) |
| engine | the context flow | flow at work, what takes a card from one step to the next: an install may run several, and the one that has the lease (of the engine) acts |
| engine | the published language, in [`crates/wire/AGENTS.md`](../../crates/wire/AGENTS.md) | the via `engine`: the door of an act that the program did itself, on its own account |
| door | the published language, in [`crates/wire/AGENTS.md`](../../crates/wire/AGENTS.md) | the way that an act came in, stated as **via** |
| door | the repository's tools, in [`tools/xtask/rules.toml`](../../tools/xtask/rules.toml) | `cargo xtask verify`, the one command that judges a change |
| busy | the contexts board, access and flow | a case of a store's failure: a lock or a connection was not given in time |
| busy | the published language, in [`crates/wire/AGENTS.md`](../../crates/wire/AGENTS.md) | the code `busy` of a refusal: the store could not answer this time, since a lock or a connection was not given in time, or the connection went. Wider than the case |
| keep | the contexts board, access and flow | to write so that it lasts: what a unit (of the store) wrote is kept or lost together |
| keep | the context landing | to hold a change back from merging: a verdict waits on each thing that keeps it, from a closed set, `Kept` |
| run | the context flow | what the program keeps of one card's progress, worked out from what the log holds of the card |
| run | the context landing | one report of a named status on a commit, with its state (of a status), stated as **run (of a named status)** |
| open | the contexts board and landing | of a card or of a pull: not closed |
| open | the published language, in [`crates/wire/AGENTS.md`](../../crates/wire/AGENTS.md) | of a set or a sum of values: one that may grow, published so that a reader keeps a value that a newer program wrote, stated as **open value**; one that may not is closed |
| token | the context access | what a caller shows in order to act as an actor, until it ends |
| token | the repository, in [`AGENTS.md`](../../AGENTS.md) | a measure of a hub's size, counted as four characters, which a model's own count is not |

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
