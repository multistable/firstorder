# The contexts

The page of the program's contexts: what a context is, which four there are, the order in which one may use another, and the words whose meaning changes from one to the next. Each context has a page of its own, which states its words.

## 1. What a context is

1. A **context** is a part of the program that decides, with its own words and its own code.
2. A context is a language. Its boundary stands where a word changes meaning: a part earns a context by that test, and is never made one by splitting code.
3. No longer held: statement 1.4 says how a word that two contexts use is treated.
4. A word has one meaning inside a context. Each context keeps its own sense of a word that another also uses, and no part holds a word for the whole program; where one part must speak of two senses side by side, it writes each with a qualifier in brackets. The same holds between a context and the parts that are no context. Section 4 lists words whose meaning changes from one context to the next.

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

| Word | Its meanings | What is said |
|---|---|---|
| role | what a column means to the program; what a person may do | board owns **role (of a column)**, and access **role (of a person)** |
| effect | what a tag makes the program do; an act that the program owes the outside | board owns **effect (of a tag)**, and flow **effect (an act owed outside)** |
| check | a condition of the program's own on a card or on its change; a result that the forge, the service that holds the repositories, reports on a pull | **check** is board's. landing says **status** for the forge's |
| hold | a tag's effect that stops turns, writes or landing; what keeps a merged change from production | **hold** is flow's. The second is a **mark**, `prod-hold`, and landing's |
| session | an agent's conversation; a person signed in to the web pages | **session** is flow's. access says **sign-in** for the second |
| kind | of a session, where it carries rules; of an event, a link, an ask or a comment, where it only names a field | **kind** alone means a session's, and is access's. A tag gives a card its **type**, which is board's |
| driver | what wakes flow for a card that is due; a library that speaks to an outside system | flow owns **driver (of the engine)**, where the engine is flow at work: what takes a card from one step to the next. **driver (of an outside system)** is the map's |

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
