# Refusals, and the exit status

What a command answers when it does not do what was asked, and the status that the program exits with. Open this before you refuse anything, word a refusal's message or its fix, add a code, or decide what a wrong command line gives.

How a refusal is made as a value, and how its texts are worded, is [`failure.md`](../../coding-style/references/failure.md) of `coding-style`. This file is what the caller of a command reads of it.

## A refusal is whole

**A refusal tells its caller all that the caller needs to act: what kind of failure it was, what went wrong, whether trying again may help, what to do, and what to run next,** so that an agent that is refused goes on without a guess, and without a second call to learn more.

| Part | What it is | Who reads it |
|---|---|---|
| `error.code` | the kind of failure, one of a set that `crates/wire`, the published language, lists | a program, which branches on it |
| `error.reason` | the finer cause, where a code groups several | a program |
| `error.details` | the facts of the failure, each under a key | a program, which never reads them out of the message |
| `error.retryable` | whether the same command, run again unchanged, may succeed | a program |
| `error.message` | what went wrong, in a sentence | a person, or an agent as a reader |
| `fix` | what to do about it, as an instruction that never says the message again | a person, or an agent as a reader |
| `next_actions` | the commands that lead on from the refusal | a program, which runs one |

- **A caller branches on the code, and never on the message.** So what a caller must tell apart is a code or a reason of its own, and the words of a message may change.
- **What varies goes in `details`.** A value that the caller gave, a number that was met, a name that was expected: each is a key, so that no caller reads it out of a sentence.
- **A refusal is not a result.** No command answers `ok: true` where nothing happened: either it did what was asked, and its result says what, or it refuses, with a code.
- **A finer cause goes in `reason`, and never in `details`,** so that a caller reads it in one place, whatever the code. The code's sentence lists each cause that the code has, as `database_down`'s does, but for a `bug`, whose reason is the code of the failure that the program met. `not_permitted` keeps what the caller lacks in `details`, under `missing`, beside the `permission` and the `ask` that its fix names, because it is a fact of the refusal, and no finer cause of the code.
- **A field is set by a maker of `crates/wire`.** `Refusal::new` takes the code and the message; `Refusal::with_reason` sets `reason`; `Refusal::with_details` sets `details`, and `Refusal::with_shape` sets them from a shape of `crates/wire`, as a judge that finds every problem at once does by `Problems::refusal`. `Envelope::answered` and `Envelope::refused` set no `args`, and `Envelope::with_args` sets those that the command ran with, where it ran.

Exemplar: `Refusal`, in [`crates/wire/src/refusal.rs`](../../../../crates/wire/src/refusal.rs), and the refusals that `unnamed` and `misread` make, in [`crates/cli/cli/src/answers.rs`](../../../../crates/cli/cli/src/answers.rs).

Held by the types of `crates/wire`; by [the census of commands](a-command.md#the-census-holds-every-command), for a refusal that says its code, its fix and at least one command to run next; by the test `a_refusal_holds_its_error_and_its_fix`; and by the tests `the_published_sentence_lists_each_cause_that_up_gives` and `the_published_sentence_lists_each_reason_of_away`, for the causes that the sentences of `database_down` and of `away` list. The rules of the list are held by review.

## The codes are the published language's

**The codes are one set, in `crates/wire`, each with its sentence, the status that it exits with and whether it is worth trying again,** so that every command refuses by the same codes, and a caller learns the set once.

A command adds no code of its own. Where no code says what happened, one is added to the set: [`failure.md`](../../coding-style/references/failure.md#a-refusal-is-whole-where-it-is-made) of `coding-style` says where, and with what. The set is closed in the code and open where it is published, so that an older reader takes a code that a newer program wrote: [`types.md`](../../coding-style/references/types.md#a-set-that-may-grow-says-so). A code that was published stays.

**Where the store's answer to the keeping of an act was lost, the code says what the same again comes to.** The act may have been kept or not. What may be sent again as it is, since it is kept once at most, by its key, its etag, its delivery's id or what it says, as a call of a pool's runner, or ends the same, as a sign-out does, is `busy`, and its message says that the end is not known. Any other act but a sign-in takes one of two others. It is `away` where the same line, run again, ends as was asked, or says that it was done, and nothing that it made is out of reach: an invitation, whose code is made again, and an organisation made with no token. It is `answer_lost` where, had it been kept, a secret that it made is shown to nobody any more, or the same line is refused for the file that it left: an organisation made with a first token, an automation, and a pool. Its fix then says how to see which it was, and what to do in each case. A sign-in stands apart, through an issuer or at `up`: it is `busy`, though what the browser brought may be spent by then, and whoever signs in starts again; at `up` its fix says what to do where the code is spent. And where it is the server's own answer that did not come, the command line's client says `away` of every call, and its fix says how that call is made again, a command under the key that it names.

[`contracts/refusal.json`](../../../../contracts/refusal.json) lists each code under `x-known-values`, with its sentence; each contract that holds a refusal refers to it.

Held by the types of `crates/wire`; by OUT-003, for a code that a change takes away; by the test `the_schema_admits_what_a_newer_program_may_say`, for a code that a reader does not know; and by the tests `a_lost_making_that_asked_for_no_token_is_away_and_offers_the_same_line`, `an_invitation_that_is_not_known_to_be_kept_leaves_no_file`, `a_making_whose_answer_was_lost_leaves_its_file_and_offers_the_list`, `a_lost_answer_leaves_the_file` and `a_pool_that_was_not_made_is_answered_by_why`, for the code of each of the program's own acts that is `away` or `answer_lost` since the store's answer was lost.

## The exit status follows from the code alone

**The program exits 0 where the command did what was asked, and otherwise with the status that the refusal's code gives. No command chooses a number,** so that a caller branches on the status without parsing, and the status and the line never say two things.

- The exit status says the class of the failure, and the code says which failure: several codes may give one exit status.
- `ok` and the exit status agree: `ok` is true where the program exits 0, and nowhere else.
- **A new code gets its exit status where it is added.** `Code::class` names a class for each code in one `match`, which is whole, so the build stops until the new code has one, and the class alone gives the status, by `Class::exit`. `Code::exit` is where each code's status is read: a wrong command line gives 2, and an input that is no valid document for the command gives 6.
- **One failure has no envelope:** where the output itself cannot be written, the program exits 1, and Rust's own report of the error goes to standard error. A reader of the output that went away is no such failure: the program exits with the status of the answer.

Exemplar: `Envelope::exit`, in [`crates/wire/src/envelope.rs`](../../../../crates/wire/src/envelope.rs), asks the code. `run` returns that status, and the program's `main` exits with it.

Held by the types of `crates/wire`; by the census, for an `ok` and a status that disagree; and by the test `a_closed_output_ends_the_program_quietly`, for a reader that went away. An output that cannot be written is held by review.

## A wrong command line is refused before anything runs

**A line that names no command and no group of commands, or gives a command or a listing what it does not take, is refused with the code `usage` and the exit status 2, before any command runs,** so that a wrong line changes nothing, and its caller is told what to run in its place.

- The program run with no word at all is no wrong line: it answers its listing, as [`a-command.md`](a-command.md#the-program-lists-its-groups) says.
- Its next action is a command that runs as written, and exits 0: a listing or `describe`, as `cargo xtask explain CLI-001` says of each line.
- `usage` is never worth trying again unchanged: the line itself is wrong.
- **Its `details` say what to type, and never run it.** A line of no command, or `describe` of none, gives `closest`, the commands nearest its first words, as many as a command has at most and none past a flag, best first. `describe` of a group gives `group`, the group's words. A line that its command's form does not take is refused for that command, before it runs, with the facts of what is wrong, each under a key that the [command line's hub](../../../../crates/cli/cli/AGENTS.md) lists, in its entry **details (of a usage refusal)**. No fact, message or fix writes a value that a word gave, which may be a secret, but in two cases: a value that nothing, a lower-case letter or `-` joins to a flag that the command lacks cannot be told from the flag's name, and is said back; and a value that the form itself names, as the one beside which `Flag::not_with` bars a flag, is written as the form has it. A flag of the command is named by its name alone, whatever joins a value to it; one that the command lacks, up to the first character that is no lower-case letter and no `-`; and a value outside its choice is said to be so. A guess is never offered as a command to run next, since an agent takes what it is offered for a confirmation.

Exemplar: `answered` finds the words in the list of commands, or a group's, before it runs anything, `unnamed` refuses what it does not find there, and `misread` the words that the command's form does not take.

Held by CLI-001 and CLI-002, and the tests `another_line_is_refused_with_what_to_run`, for a word that is no command and a word too many; `each_command_answers_as_every_command_must`, which gives every command of the list a word that it does not take; `a_line_is_read_by_its_commands_form_before_the_command_runs`, for the details and the command that never ran; and `no_usage_refusal_holds_a_value_given_to_a_flag`, for a value that no refusal writes.
