---
name: writing-clis
description: "How a command of the program is written for its first reader, an agent that runs it and parses what it prints: one envelope of JSON on the last line, standard output as what a command answers and nothing else, a refusal that is whole, the exit status from the refusal's code, what to run next, one list of commands that each declare what they do, a stream as lines, and the census that holds every command. Use when you add or change a command, its answer or a refusal that a caller reads, or when the census fails."
---

# Writing commands

How a command of `firstorder` is written, so that every command answers in one way. This file is an index: what to do before you add or change a command, which reference to open, and each rule in one line with what holds it.

The program's first reader is another program: an agent that runs a command in a subprocess, parses what it prints, and decides from that what to run next. A person at a terminal is served by the same line.

## Before you add or change a command

1. **Run the program, and read what it answers:** with no word, a command, and a line that is no command. The first lists the groups and commands, and the last shows a refusal.
2. **Say what the command answers, and each way in which it refuses,** before you write it, in words that their owner states: [`a-command.md`](references/a-command.md#adding-a-command). Its result is a type of `crates/wire`, the published language: [`the-answer.md`](references/the-answer.md).
3. **List it,** with its words, a sentence that says what it does, and what it declares: its effect, whether it can be undone, whether it reaches outside, its level and its examples. Its words open with its group's word, or are one word, and its level keeps its group's lowest within `Listing::MOST` entries: [`a-command.md`](references/a-command.md).
4. **Refuse whole:** a code, a message, a fix, and a command to run next. Add no code where one of the published language says what happened: [`refusals-and-exits.md`](references/refusals-and-exits.md).
5. **Print nothing, and choose no exit status.** The command returns its answer, the program's `main` writes it, and the code gives the status.
6. **Write the tests of what the command alone does,** as [`writing-tests`](../writing-tests/SKILL.md) says. The census, a test that reads the list of commands, holds what every command owes.
7. **Run `cargo xtask gen`, then `pnpm --dir typescript/firstorder run generate` where a contract changed, and then `cargo xtask verify`.**

```sh
cargo run --quiet --package firstorder -- describe  # an answer: one line, and exit 0
cargo run --quiet --package firstorder  # the groups and commands, the lowest level first
cargo run --quiet --package firstorder -- card show --help  # one command whole, as `describe card show`
cargo run --quiet --package firstorder -- search "move a card"  # the commands that fit, the best first
cargo run --quiet --package firstorder -- descibe  # a refusal: the code `usage`, exit 2, and what to run
cargo test --package firstorder-cli  # the crate's tests, the census of commands among them
```

## Which reference to open

| You are about to | Open |
|---|---|
| shape what a command answers; give a result its type; offer a command to run next; print anything; write a command that goes on | [`the-answer.md`](references/the-answer.md) |
| write a command that lists things; take `--limit`; say what an empty list says | [`a-command.md`](references/a-command.md#a-list-answers-in-a-page) |
| refuse; word a message or a fix; add a code; decide an exit status; handle a wrong command line | [`refusals-and-exits.md`](references/refusals-and-exits.md) |
| add a command; change its words, its sentence or its effect; add a rule that every command owes; meet a failing census | [`a-command.md`](references/a-command.md) |
| write a command that destroys, or that acts on an outside system | [`look-before-you-act.md`](../../patterns/look-before-you-act.md) |
| change a published shape | [`types.md`](../coding-style/references/types.md) of `coding-style` |

## The rules, each in one line

[`the-answer.md`](references/the-answer.md):

| Rule | Held by |
|---|---|
| Every command answers with one JSON object on the last line of standard output, whether it did what was asked or not | the census; the tests `the_schema_refuses_a_planted_answer` and `the_schema_refuses_a_null` |
| What a command answers is a type of `crates/wire`, and its schema is a file that the type writes | the check `gen`; OUT-003; review |
| Standard output holds what a command answers: its answer, and before it only sayings; what is no part of it goes to standard error as log lines, through the one logger | OUT-001; LOG-001; `disallowed_methods`; the tests `describe_says_what_the_program_is` and `serve_answers_and_stops_on_a_signal` |
| Every envelope holds the commands that can be run next, each a command of the list or a listing that the program takes, and a refusal offers at least one | the census; the test `another_line_is_refused_with_what_to_run` |
| A command that follows something as it happens writes each line whole, stops at a bound that its caller gives, and says how it ended | review |
| A command that serves says where it listens once it serves, or that its engine beats where it runs that alone, and ends before it does either where that line does not go out | the tests `the_server_says_where_it_listens_once_its_signals_are_taken`, `a_server_whose_line_did_not_go_out_ends_before_it_serves`, `the_engine_alone_says_that_it_beats_and_listens_nowhere` and `an_engine_alone_whose_line_did_not_go_out_ends_before_it_beats` |

[`refusals-and-exits.md`](references/refusals-and-exits.md):

| Rule | Held by |
|---|---|
| A refusal is whole: its code, its message, whether to retry, its fix and what to run next | the types of `crates/wire`; the census; the test `a_refusal_holds_its_error_and_its_fix` |
| A caller branches on the code, never on the message, and what varies goes in `details` | review |
| The codes are one set, in `crates/wire`, and a command adds none of its own | the types of `crates/wire`; OUT-003, for a code that is taken away |
| The exit status follows from the refusal's code alone, and agrees with `ok` | the types of `crates/wire`; the census |
| A wrong command line is refused with `usage` and the exit status 2, before any command runs | CLI-001: the tests `another_line_is_refused_with_what_to_run` and `each_command_answers_as_every_command_must` |

[`a-command.md`](references/a-command.md):

| Rule | Held by |
|---|---|
| Every command is an entry of one list, and the program runs and offers a command only from that list | the census, for a next action; review |
| A command declares what it does: its effect, whether it can be undone, whether it reaches outside, its level, and one to three examples that the program takes; it needs nothing of a higher level | CLI-003: the type `Command`; the census, for the examples, a reach that its examples show, the levels that its answers name and the undoing of a command that reads; review, for the rest |
| The program with no word, and a group alone, list their groups and commands from the one list: whole levels, the lowest first, in `Listing::MOST` entries at most, and what `--detail full` adds | the census; CLI-004 |
| `describe` with a command's words, and `--help` after them, say that command whole in the same line; `search` lists the commands that fit an intent, the best first, and offers none of them to run next | the census; CLI-004 |
| A command that lists things answers in a page, `wire::Page`, which says how many there are and whether it was cut; `--limit` takes 1 to 100, and is 100 where it is left out | the tests `a_page_lists_as_many_as_it_is_asked_for_and_a_hundred_at_the_most`, `a_cut_list_holds_its_limit_and_says_how_to_see_the_rest` and `a_limit_is_a_whole_number_from_1_to_100`; review, for the 100 where it is left out and for a list that answers in another shape |
| A rule that every command owes enters the census, with a planted answer that breaks it | the test `a_planted_answer_is_refused`, for the rules that the census has; review |
| A command never prints, never ends the process, and never tries again by itself | OUT-001; `clippy/exit`; review |

## Pointers

- [`crates/cli/cli/AGENTS.md`](../../../crates/cli/cli/AGENTS.md): the hub of the commands, with the words command, census and effect (of a command)
- [`crates/wire/AGENTS.md`](../../../crates/wire/AGENTS.md): the hub of the published language, with the words envelope, refusal, code, next action and description
- [`crates/wire/src/`](../../../crates/wire/src/lib.rs): the envelope, the refusal and its codes, the next action
- [`crates/cli/cli/src/commands.rs`](../../../crates/cli/cli/src/commands.rs): the list of commands
- [`crates/cli/cli/tests/cli/census.rs`](../../../crates/cli/cli/tests/cli/census.rs): the census
- [`contracts/describe.json`](../../../contracts/describe.json): the published shape of an answer, written from the types
- [`decide-apart-from-apply.md`](../../patterns/decide-apart-from-apply.md): why a command returns and the program writes
- [`failure.md`](../coding-style/references/failure.md) of `coding-style`: how a refusal is made, and how its texts are worded
- [`REVIEW.md`](../../../REVIEW.md): what a review reports of a change
