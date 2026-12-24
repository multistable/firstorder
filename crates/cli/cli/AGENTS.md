The commands. Each line of words is answered with one line of JSON, the envelope of the published language, last, after any sayings, and with the status to exit with.

The crate `cli/`, the package `firstorder-cli`, of the row `cli`, whose [hub](../AGENTS.md) its rules join.

## Rules

- **Every command is an entry of the one list, `COMMANDS`; a new command adds its entry, its leaf, the leaf's `mod` line, its word below and its lines in `LINES` of `tests/cli/words.rs`, and changes nothing else here, in the example or in the host,** unless it needs a part of the host that none did, which enters `Program`, the stand-ins of `testing` and the host's `program`, as the skill says. Held by `a_command_is_run_taken_and_told_by_its_entry_alone`, which plants a list of its own; by the census; by review.
- **A command that takes words after its own reads them through the one reader, `words::read`, by its form; one that takes none has `Form::NOTHING`.** Held by the tests of `words` and the census.
- **The program reads a line by its command's form before the command runs, and refuses one that it does not take with `usage` and its details (of a usage refusal); it never writes a value that a word gave, nor runs or offers a guess,** since a value may be a secret, and an agent takes a guess for a confirmation. A path by place that opens with `--` is given as `./--…`. Held by the tests of `words` and `answers`.
- **A command returns its answer, and never prints or ends the process; `serve` alone says lines before it, through the sayer that `run` hands each command,** so that the program's `main` is the one place that opens its output: [`decide-apart-from-apply.md`](../../../.agents/patterns/decide-apart-from-apply.md). Held by OUT-001 and `clippy/exit`.
- **No line that the program writes holds what a database's address gives as its password or its user's part, and a text that is not read as an address is written nowhere:** one reader, the program's, decides what an address is, writes of it only a host or a socket's folder of plain characters and a database's name, and [`database.rs`](src/database.rs), the one check of `--database` and `FIRSTORDER_DATABASE`, asks it through `Database::read`. A password of digits and then an unencoded `?` or `#` makes its user the host, by the URL's own grammar, which no reader can tell from a host of that name: the rule does not claim that case. Held by the tests `an_address_out_of_place_is_refused_and_no_line_holds_its_password` and `a_database_that_cannot_be_reached_is_away` of the program, `an_address_in_an_argument_that_holds_a_password_is_refused` here, and `whatever_text_is_read_what_is_written_of_it_is_plain`, `a_text_whose_user_and_password_slipped_out_of_place_is_not_read` and `an_address_that_names_no_database_is_written_as_its_host_alone` of `pg`.
- **The forge's token is read from one variable, named by `FORGE_TOKEN_VARIABLE`, which the program's `main` reads, each refusal's fix names and `dev read`'s sentence holds,** so that what a caller sets is what the program reads. Held by `dev_reads_sentence_names_the_variable_that_the_program_reads`, for the sentence; by `a_token_that_is_no_text_is_refused_before_the_forge_is_asked`, for its judging; by review, for the one line of `main` that reads it. Landing's hand-run recorder, in `infrastructure/examples/`, spells it: landing may not name the commands.
- **A command's name enters `## Language` below in the change that lists it,** before the code says it, so that a word has one definition: [`a-command.md`](../../../.agents/skills/writing-clis/references/a-command.md#adding-a-command). Held by review.

## Map

<!-- begin generated map -->
<!-- end generated map -->
- [`commands.rs`](src/commands.rs): `COMMANDS`, the list of commands.
- [`answers.rs`](src/answers.rs): `Program`, `run` and `takes`.
- [`words.rs`](src/words.rs): the one reader of the words after a command's own. [`shell.rs`](src/shell.rs): a next action's word, quoted for a shell.
- [`database.rs`](src/database.rs): `Database`. [`refused.rs`](src/refused.rs): `Refused`. [`testing.rs`](src/testing.rs): the stand-ins.
- Each leaf, with its part: [`describe.rs`](src/describe.rs), [`cases.rs`](src/cases.rs), [`read.rs`](src/read.rs), [`doctor.rs`](src/doctor.rs), [`policy.rs`](src/policy.rs), [`serve.rs`](src/serve.rs) and [`card.rs`](src/card.rs), the card commands'.
- [`census.rs`](tests/cli/census.rs): the census.

## Language

Owns:

- **command (of the command line)**: one entry of `COMMANDS`: the words after the program's name, its sentence, its effect, what it takes and its leaf. In this row command alone means this one; board owns **command (to the board)**.
- **leaf**: a command's code that reads the words after its own and answers, in a file of its own.
- **`describe`**: the command that says what the program is, and the parts that it is made of.
- **`dev cases`**: the command that answers each case of standard input by its rule, as its sentence in `COMMANDS` says whole.
- **`dev read`**: the command that asks the forge for each pull named, and answers each as found or with its failure (of the forge), as its sentence and `read.rs` say whole.
- **`DevRead`**: what the host hands `dev read`, `Program`'s `dev_read`: it asks the forge for the pulls named.
- **`Serve`**: what the host hands `serve`, `Program`'s `serve`: it serves.
- **`Database`**: what the host hands a command that opens a database, `Program`'s `database`, as its docs say.
- **`doctor --replay`**: the command that replays the board's log, writing nothing, as its sentence in `COMMANDS` says whole.
- **`DoctorReplay`**: what the host hands `doctor --replay`, `Program`'s `doctor_replay`.
- **`policy check`**: the command that reads the policy in one folder, and answers the policy files read, or refuses the policy with each of its problems, in the order that `policy::held` says.
- **`serve`**: the command that serves the API on one database, under the policy in one folder, as its sentence in `COMMANDS` says whole. It refuses a wrong line, address, policy or token before anything connects, the forge's token as the host's forge says.
- **`card create`, `card show`, `card move` and `card link`**: the card commands, each one call of the client, naming a card by its id or key, as `card.rs` says. One that writes goes under the key of `--key`, one that an earlier run printed, else a new one from `Keys`, printed; the same line under the same key is the same command, and a `create` whose id another key's card holds is refused `duplicate`. A move or link expects `--expect`'s revision.
- **address to listen on (of `serve`)**: the host and the port where `serve` takes connections: `--listen`'s, else the loopback's, `127.0.0.1:7171`. Port `0` lets the system choose, and `serve` answers the port chosen. In this row address to listen on is this one; utils owns **address (of a database)**.
- **case**: one recorded call of a function of the program, as one line of JSON: the name of its rule, `rule`; the values it was given, `args` and `defaults`; and what it answered, `ok`, or raised, `raised`. It may also carry `stays`, where it may not leave the place it was recorded in. A value is written in place, its bytes as text, or as `{"$base64": …}` where they are no UTF-8.
- **rule**: a named decision of the program that a recorded case asks, as `diffs.patch_ids`: the trait `Rules`, which the host fills from its table of rules, answers a case by the rule that the case names, and a name that the table does not hold is refused. The tools' **rule** is another sense, stated in [`tools/AGENTS.md`](../../../tools/AGENTS.md).
- **judgement (of a policy)**: what a context refuses in a policy that read, said as its problems: the trait `Judgements`, which the host fills from the contexts, the board's and then landing's, as it fills `Rules`.
- **program (as the commands are handed it)**: the one value, `Program`, that the host makes once and that `run` answers every command with: its version, and a part for each command that needs one. Program alone means `firstorder` itself.
- **refused (by a part)**: what a part of the host answers when it cannot do what a command asks, as a reader of a command's words does: `Refused`, a refusal and its fix. The client's **stop (of a call)** is its sense.
- **census**: a test that reads every entry of one list, and holds each to what every entry owes. The census of commands reads `COMMANDS`, and holds each command to what every command owes its callers.
- **flag**: a word that opens with `--`, which a form takes once, anywhere after the command's words, with the next word as its value or alone: `Flag`.
- **choice (declared)**: the closed set that a word by place or a flag's value is held to, given by the type that owns the set, so that the two cannot disagree: `Choice`.
- **details (of a usage refusal)**: its facts by key: `places`, the count of words by place; `flag`, the flag that is wrong, up to any `=`; `closest`, the commands or flags nearest what was given; `argument`, the place, by what it names, or the flag whose value is outside its choice; `valid`, that choice's values.
- **effect (of a command)**: what a command does to what it reaches: it reads, it writes, or it destroys. In this row effect alone means this one; board owns **effect (of a tag)**, and flow **effect (an act owed outside)**.

Reads from below: from `wire`, envelope, refusal, code, next action, description (of the program), case answer, forge answer, served, saying and credentials (file); from access's page, first token. Reads from the hub of the client's crate, which stands beside this one in the row: client, transport and stop (of a call). Reads from the board's page: policy, policy file, problem (of a policy), checked (policy), replayed, drifted, key (of a command), key (of a card), expect (of a command), revision, card view, committed (of a command), role (of a column) and kind (of a link); from landing's: forge, pull as found and failure (of the forge); each of which `wire` publishes. Each keeps its owner's sense.

## Commands

```sh
cargo test --package firstorder-cli  # the crate's tests, the census among them
```
