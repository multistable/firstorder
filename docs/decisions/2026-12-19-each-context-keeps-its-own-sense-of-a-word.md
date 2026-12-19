# Each context keeps its own sense of a word, and its words have one home

Status: accepted

## Context

Software is mostly a choice of vocabulary that expresses the meaning of a domain, and that holds whatever the programming language. The program is cut into contexts where a word changes meaning ([`docs/spec/contexts.md`](../spec/contexts.md), statement 1.2), so two contexts often use one word in two senses.

Until this record, the guides said that a word has one owner across the repository, and the word check refused a word that two `## Language` sections both listed under Owns. A second context had to write a qualifier in brackets or take another word, even where it never speaks of the first context's sense.

## Decision

Each context keeps its own sense of a word that another context also uses, and within one part a word has one definition, stated in that part's `## Language` before the code says it. What a word means is judged by a reader, never by a list of words. A qualifier in brackets is allowed where one part speaks of two senses side by side, and never required. The rule's home is [`a-word.md`](../../.agents/skills/writing-the-specification/references/a-word.md).

### One home for a context's words

A context's words are stated once, on its page of `docs/spec/`, because the specification is the project's published language and what an outside reader reads. A hub reads them from the page and never restates a definition. The guides had asked a context's hub to repeat its page's words; a second home, meaning any copy of a definition, is refused, since two copies drift and a reader does not know which one holds.

## Alternatives

- **An owner for each word,** checked by machine. Refused: it forces a context that never meets another's sense to rename its own word, and it makes one context's vocabulary depend on every other's. A context is a language, and a language decides its own words.
- **A word list or a glossary check.** Refused: a list judges spelling, not meaning. It grows with every word, needs an exception for every honest second sense, and still cannot tell whether a sentence uses a word as its part defines it.

## Consequences

- The rule WORD-003 holds only the form of a `## Language`: the four parts in their order, and the list after `Owns:`. WORD-002 still holds a code name under `## Language` to the code. Both are kept.
- The map ([`crates/map.toml`](../../crates/map.toml)) holds where a word may travel between contexts. The form check holds where a part's words are found. Review holds what each word means.
- A word that two contexts own passes the check. A reader must therefore read a part's own `## Language`, and not assume another part's sense.
