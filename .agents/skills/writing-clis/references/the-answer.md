# The answer

What a command prints, whatever it does. Open this before you shape what a command answers, offer a command to run next, print anything, or write a command that goes on: one that serves, or that follows something as it happens.

The first reader of the program is another program: an agent that runs `firstorder` in a subprocess and reads what it prints. Each rule below is what that reader needs. A person reads the same line, through a tool of their own.

## One envelope, on one line

**Every command answers with one JSON object on the last line of standard output: the envelope,** so that one parse gives the caller all of it, and a caller that keeps only the last line keeps a whole answer. Most print that line alone; what may stand before it, [below](#standard-output-holds-what-a-command-answers).

- **The answer is JSON whatever the command and whoever reads it:** no table, no colour, and no flag that turns JSON on.
- **A command that did not do what was asked answers with an envelope too.** A caller never reads prose to learn that something failed.
- **The envelope has two shapes, and `ok` says which:** an answer holds `result`, and a refusal holds `error` and `fix`. Both hold `command`, the command that ran or that was asked for, and `next_actions`. The two are two types, so that no answer holds both or neither. Both may hold `args`, the arguments that the command ran with, each under its name, which `Envelope::with_args` sets, and only where it took some: [`refusals-and-exits.md`](refusals-and-exits.md#a-refusal-is-whole). `args` holds each argument that the line gave, as it was typed, and a revision that was read as its number, but none that the command's form withholds, a card's words, a database's address or what names a key's file, which only the refusal of a file that was opened says back; and what the run settled itself: its key, an id that it made from that key, and the address that `serve` is to listen on where its line gives none and it runs a part that listens. An argument that is one flag of an either is printed under the either's name, as an object of `form`, which of the two was given, and `locator`, its value. `args.listen` of `serve` is the address as it was typed: with port `0`, the address that it listens on is another, in `result.listened`; of `serve --part engine`, which listens nowhere, an answer has neither. The refusal of a line that the command's form does not take holds no `args`: an id or a revision that does not read may be a secret put in its place. Held for the card commands by the test `each_card_command_prints_each_argument_that_its_line_gave`, and, for an id or a revision that does not read, by `a_command_to_a_card_is_refused_by_its_ids_and_its_revision_then_its_key_then_its_words`.
- **A field that has nothing to say is absent, and never `null`.**
- **A reader passes over a field that it does not know,** since a newer program may write one. So a published shape may gain a field, and never loses one.

Exemplar: `Envelope`, in [`crates/wire/src/envelope.rs`](../../../../crates/wire/src/envelope.rs), and the two lines that [`crates/wire/tests/wire/envelopes.rs`](../../../../crates/wire/tests/wire/envelopes.rs) writes out.

Held by [the census of commands](a-command.md#the-census-holds-every-command), for one whole line of JSON that names its command, and holds a result where the command was done and none where it was refused; by the tests `the_schema_refuses_a_planted_answer`, `the_schema_refuses_a_null` and `the_schema_admits_what_a_newer_program_may_say`, for the two shapes; and by OUT-003, for a shape that lost something.

## The result is a type of the published language

**What a command answers is a type of `crates/wire`, the published language, and its schema is a file that the type writes,** so that every other language reads the answer from the schema, and a change to the shape is seen as one.

- A result is built as its type, and never as a map of keys that a command fills in by hand.
- The schema stands under [`contracts/`](../../../../contracts/describe.json). It is never edited: change the type, run `cargo xtask gen`, then `pnpm --dir typescript/firstorder run generate`, and commit what both write.
- A set of values that may grow says so where it is published: [`types.md`](../../coding-style/references/types.md) of `coding-style`.

Exemplar: `Description`, in [`crates/wire/src/description.rs`](../../../../crates/wire/src/description.rs), is the result of `describe`.

Held by the check `gen`, for a schema that is not what its type writes; by OUT-003, for a shape that lost something; and by review, for a result that is no type of `crates/wire`.

## Standard output holds what a command answers

**Standard output holds what a command answers: its answer, and before it nothing but sayings,** so that the caller parses every line of it. A command that goes on says what its caller needs before the answer in lines of their own, each one whole JSON object of a published sum, and answers on its last line: [below](#a-command-that-goes-on). Every other command prints one line. No command prints: it returns its answer, and a command that goes on is handed the way to say a line by the one place that prints. [`decide-apart-from-apply.md`](../../../patterns/decide-apart-from-apply.md) says why.

- **What a command has to tell that is no part of what it answers,** a failure along the way that has no caller to tell, **goes to standard error as log lines, through the one logger that the program's `main` sets up on it** (LOG-001), and never to standard output. By default what is written there is each log line of the program's own at `warn` and above, which is what went wrong, a line each, and [this is the list of them](#what-standard-error-holds-by-default). Words that are no log line may reach it too, as where the output itself cannot be written: [`refusals-and-exits.md`](refusals-and-exits.md#the-exit-status-follows-from-the-code-alone). A command that wrote to standard error itself would be refused, by `print_stderr` and by `disallowed_methods`.
- **`FIRSTORDER_LOG` says which log lines are written:** a caller sets a level, as `debug`, for the program's own lines, or names a dependency's target, as `sqlx=debug`, for that dependency's, which are its own words and may hold what the program's never do, as a value that a database's address gave its driver. LOG-001 states the rest, its syntax, its default and a value that does not read: `cargo xtask explain LOG-001`.
- A caller that closes the output early has read all that it wants: that is no failure.

Exemplar: `run`, in [`crates/cli/cli/src/answers.rs`](../../../../crates/cli/cli/src/answers.rs), writes a command's lines, its sayings and then its answer, to the output that it is handed, and [`crates/hosts/firstorder/src/main.rs`](../../../../crates/hosts/firstorder/src/main.rs) hands it standard output.

Held by OUT-001, and by `disallowed_methods` for the two standard streams; by the tests `describe_says_what_the_program_is`, for one line and a silent standard error, `a_panic_is_one_log_line_and_its_words_are_nowhere`, `the_engines_line_names_the_failures_code_alone` and `an_arrival_set_aside_is_one_line_at_error_with_its_number`, for what the engine tells, `a_request_that_the_program_failed_is_one_line`, for a failed request, `serve_is_not_ready_once_its_database_is_gone`, for a refused connection, `the_front_keeps_the_forges_delivery_for_the_organisation_of_its_installation`, for a delivery that does not read, `a_closed_output_ends_the_program_quietly`, and `serve_answers_and_stops_on_a_signal`, for a saying and then the answer.

### What standard error holds by default

Every log line of the program's own at `warn` and above, by its event. This list is kept here alone, and a page that speaks of one of them points at it: a line that is added is added here.

- **At `warn`, what is tried again or passes by itself:**
  - what the engine met, by a command that serves: `engine.beat`, `engine.portion`, `engine.advance`, `engine.read`, `engine.perform`, `engine.take` and `engine.give_back`;
  - `database.connection`, a new connection to the database that was refused, by the database's code alone, or by `unbelieved` or `declined` where one side refused the other's TLS; and `database.password`, a login's next token that could not be made, by its code alone;
  - `landing.delivery`, a delivery that the forge signed and that the front does not read, with its organisation where that is known, and the field at fault;
  - `access.sign_in`, a person who was not signed in from a browser, since the issuer or the store is away;
  - `flow.pool_proof`, a pool's call that was not judged, since the issuer that vouches for its runner is away;
  - `flow.binding`, an installation (of the forge's app) whose owner the forge could not say, since the forge itself failed;
  - `logging.unread`, a value of `FIRSTORDER_LOG` that does not read, by the variable's name alone;
  - `turn.call` and `turn.token`, of a scripted turn, each with its card and its turn: a call that the server did not take, by its code, and a newer token that could not be kept;
  - what a pool's runner met, by `pool run`, each with its organisation and its pool: `runner.call`, a call that the server did not take, by its code; `runner.list`, a round that its launcher gave no list of; and `runner.return`, `runner.remove` and `runner.start`, an attempt that was not handed back, not removed or not started. `runner.orders`, that a runner was given no key and takes work orders unchecked, no command writes: `pool run` does not start without the key;
  - what its launcher met: `launcher.call`, a call of the cluster that failed, by its code; and two that no runner mends, each told once, for a person to look at: `launcher.job`, a Job that has the pool's labels and is no attempt's, and `launcher.pod`, an attempt whose session has not begun in ten minutes.
- **At `error`, what stays so until somebody mends it:**
  - `program.panicked`, a panic, by whichever command met it, with the file and the line where it began and none of its words;
  - `http.request`, a request that `serve` or `up` answered as a `bug`, with its organisation, the address of its endpoint and the failure's code alone, `bug` where the refusal gives none;
  - `access.sign_in`, where the issuer refuses the program or answers as none does, or where the program itself failed, as by a row of a store that does not read; and `flow.pool_proof`, where a pool's issuer answers as none does;
  - `flow.binding`, where the forge does not take what was set for its app, or the line of `serve` names no app;
  - `launcher.read`, an attempt on this machine whose folder is shut to its runner, so that what became of it cannot be read; no command writes it yet, since none runs a pool on one machine;
  - `engine.take`, an arrival that the engine set aside, and `engine.follow`, an unread line of the log that it went past: the two by which the engine asks for a person. Each is told once at most: the engine tries the arrival no more until a person has it taken, and never comes back to the line.

What a line names is said beside it. Of those of the engine, of a pool's call, of an installation, of a person and of a delivery, laws 17, 57, 127 and 129 of [flow's page](../../../../docs/spec/flow.md#laws), law 55 of [access's](../../../../docs/spec/access.md#laws) and law 24 of [landing's](../../../../docs/spec/landing.md#laws) say more, and when each is written. Of those of a pool's runner and of its launcher, [the runner's hub](../../../../crates/cli/runner/AGENTS.md#rules) says more.

Held by review, for a line that the list lacks; and by the tests that the laws name, for what a line holds.

## What to run next travels with the answer

**Every envelope holds `next_actions`: the commands that can be run next, each with a sentence that says what running it does,** so that an agent follows the answer and never guesses a command.

- **A next action runs as it is written,** or it is a template: a command line with placeholders, and for each placeholder what it takes: a value that this answer knows, what leaving it out means, the only values that it takes, or what it means.
- **It is a command of the program's own list:** [`a-command.md`](a-command.md#one-list-of-commands).
- **A refusal offers at least one,** which is the way back. An answer offers what most often follows it, the most useful first, and may offer none.

Exemplar: `NextAction` and `Param`, in [`crates/wire/src/next.rs`](../../../../crates/wire/src/next.rs).

Held by the census, for a list that is there, that is not empty after a refusal, and that names only commands of the list; and by the test `another_line_is_refused_with_what_to_run`, which runs the command that a refusal offers.

## A command that goes on

**A command that goes on prints its lines as [standard output](#standard-output-holds-what-a-command-answers) holds them: sayings, then its answer,** so that a caller reads it line by line and never waits for an end.

- Each line is whole when it is written, so that a caller which stops reading has lost no part of one.
- **One that follows something as it happens** stops at a bound that its caller gives, a number of lines or a time, and its answer says how it ended: that the bound was met, or what failed. `smoke` follows the card that it made so: it says each step as a line of the card's log shows it (`step`), and each step has a longest wait of its own, which its caller's `--within` may cut; the close comes after that time, and its help says how much longer it may last; a signal ends it too, once it sent the card's close, and it is then refused, since the walk is not whole.
- **One that serves says where it listens, once it serves,** a saying of the published language (`Saying`), so that a caller connects to the address that the line names, and reads the answer once a signal stops it. That line is always its first, but of `serve --part engine`, which listens nowhere and says in its place that its engine beats (`beating`): one that runs an engine starts it once it serves, and says after that line, each time the engine begins to stand by while another program's holds the lease, that it stands by (`standing_by`); taking the lease is not said. `up` says after that line where the person who runs it signs in from a browser (`opens`), only where a terminal reads its output, since whoever reads the address may sign in as them; it is the one line of any command that depends on what reads it, and it adds a line to those that every reader is given, and changes none of them. A command that is refused before it serves answers that refusal as its one line, with no saying before it; one that serves and then ends by a fault of its own, as where its engine's loop ends before its stop, answers a refusal after its sayings. Where its first line, or the one that says where `up` opens, does not go out, it ends at once, before it serves or its engine beats, as a failed output ends any command; a reader that went away is no such failure, and it serves on.
- **`pool run` says one line, that its runner registered (`registered`), once the server took it,** with the id that it drew for this start, and nothing more before its answer: what goes wrong as it runs is a log line. It goes on until a signal, at which it retires and answers `ok`, or until another runner takes its place or what only a person mends ends it, at which it answers a refusal. Where its line does not go out, it retires and ends.

Held by review; for `smoke`, by the tests `a_step_that_does_not_come_fails_the_walk_at_its_longest_wait`, `a_walk_lasts_no_longer_than_its_words_say`, `a_walk_that_is_asked_to_end_closes_its_card` and `a_signal_ends_a_walk_and_its_card_is_closed`; for one that serves, by the tests `the_server_says_where_it_listens_once_its_signals_are_taken` and `a_server_whose_line_did_not_go_out_ends_before_it_serves`, by `the_engine_alone_says_that_it_beats_and_listens_nowhere` and `an_engine_alone_whose_line_did_not_go_out_ends_before_it_beats`, for one that runs the engine alone, and, for a refusal after a saying, by `a_loop_that_panics_before_its_stop_ends_the_program_and_its_words_are_nowhere`; and for `pool run`, by the tests `a_runner_starts_what_its_engine_signed_and_retires_on_a_signal`, `a_runner_whose_place_another_took_is_refused_replaced` and `a_runner_whose_line_did_not_go_out_retires`.
