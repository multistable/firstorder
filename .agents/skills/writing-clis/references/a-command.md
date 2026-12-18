# A command

How a command enters the program, and what holds every command. Open this before you add a command, change a command's words, its sentence or its effect, or add a rule that every command owes.

## One list of commands

**Every command is an entry of one list, as data, and the program runs and offers a command only from that list,** so that what the program says of a command is what it runs. Nothing lists the commands to a caller today: `describe` says what the program is, and a refusal offers `describe` alone.

The list is `COMMANDS`, in [`crates/cli/cli/src/commands.rs`](../../../../crates/cli/cli/src/commands.rs). An entry is a `Command`:

| Field | What it is |
|---|---|
| `words` | what a caller types after the program's name, parted by a space |
| `says` | what running the command does, in one sentence |
| `effect` | what the command does to what it reaches |

- **A line is found in the list before it is run,** so that no command runs that the list lacks.
- **What the program says of a command, it reads from the command's entry:** the next action of a refusal is made of the entry's `words` and its `says`, and neither is typed a second time.
- **`says` is a whole sentence, in the words of someone who looks for the command,** so that a reader who searches by what they want to do finds it.

Held by the census, below, for a next action that names no command of the list and for a `says` that does not end as a sentence does; and by review, for a text that is typed a second time.

## A command declares its effect

**A command says what it does to what it reaches: it reads, it writes, or it destroys,** so that a caller knows before running it whether the command can be run to look, and whether it can be put back.

| Effect | Means |
|---|---|
| `Reads` | it changes nothing |
| `Writes` | it changes something, and a later command can put it back |
| `Destroys` | it changes something that no command can put back |

The effect is a field of the entry, so no command is listed without one. It is said of the worst that the command can do: a command that most often reads and sometimes writes is one that writes.

A command that destroys shows first what it would do, and acts only when its caller says so: [`look-before-you-act.md`](../../../patterns/look-before-you-act.md).

Held by the type `Command`, for an effect that is there; and by review, for an effect that is true.

## The census holds every command

A census is a test that reads every member of one list, and holds each to what every member owes. The census of commands is [`crates/cli/cli/tests/cli/census.rs`](../../../../crates/cli/cli/tests/cli/census.rs). A command is held by it from the change that lists it, and needs no line there.

It runs each command of the list by its words alone, and then with a word that the command does not take, and then a word that is no command. What it holds of each answer is said there, a sentence to a rule: `faults` returns the sentence of each rule that an answer breaks.

**A rule that every command owes enters the census, with a planted answer that breaks it,** so that the rule holds for each command that is listed after it, and the census is seen to refuse what breaks it. `a_planted_answer_is_refused` plants one fault at a time, and holds that each is refused for its own fault alone: [`planted-faults.md`](../../writing-tests/references/planted-faults.md) of `writing-tests`.

A rule that only one command owes is a test of that command, in a file beside the census.

Held by the tests `each_command_answers_as_every_command_must` and `a_planted_answer_is_refused`, for the rules that the census has. That a rule enters with its planted answer is held by review.

## Adding a command

1. **Name it in words that are stated.** A command's name is a word of the command line, and a field of its result a word of the published shapes: each is stated in its part's hub, [`crates/cli/AGENTS.md`](../../../../crates/cli/AGENTS.md) for the first and [`crates/wire/AGENTS.md`](../../../../crates/wire/AGENTS.md) for the second, in this change, before the code says it. A word that a context owns keeps the sense of that context's page: [`a-word.md`](../../writing-the-specification/references/a-word.md) of `writing-the-specification`.
2. **Give its result a type,** in `crates/wire`: [`the-answer.md`](the-answer.md#the-result-is-a-type-of-the-published-language).
3. **List it:** one entry of `COMMANDS`, with its words, its sentence and its effect.
4. **Answer it where the list is read:** return an envelope, with the result and what can be run next, or a refusal that is whole: [`refusals-and-exits.md`](refusals-and-exits.md).
5. **Write the tests of what it alone does:** the exact line that it answers, and each refusal that it gives, as [`writing-tests`](../../writing-tests/SKILL.md) says. The census holds the rest.
6. **Run `cargo xtask gen`, and then `cargo xtask verify`.**

Exemplar: `DESCRIBE`, in the same file as the list.

The second command changes three places that were written for one, all in the crate of the list:

- the fix of the `usage` refusal, in [`crates/cli/cli/src/answers.rs`](../../../../crates/cli/cli/src/answers.rs), whose text says that `describe` is the only command there is;
- the type that `answer` returns, in the same file: the envelope of one result, `Description`;
- the first lines of the crate's root, which say that there is one command.

## What a command never does

- It never prints, and never ends the process: it returns its answer, and the program's `main` writes it.
- It never answers in a second form: no text beside the line, and no line that is not an envelope.
- It never chooses an exit status: the code gives it.
- It never puts into a message what its caller must read as data: that goes in `details`, with the maker that the change brings: [`refusals-and-exits.md`](refusals-and-exits.md#a-refusal-is-whole).
- It never offers a next action that the list lacks, or one that needs a guess before it runs.
- It never tries again by itself. It answers once, and `retryable` tells its caller whether the same command may succeed.

Held by OUT-001 and `clippy/exit`, for the first; by the census, for the second and for a next action that the list lacks; by the types of `crates/wire`, for the third; and by review, for the rest.
