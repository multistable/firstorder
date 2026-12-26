The commands. Each line of words is answered with one line of JSON, the envelope of the published language, last, after any sayings, and with the status to exit with.

The crate `cli/`, the package `firstorder-cli`, of the row `cli`, whose [hub](../AGENTS.md) its rules join.

## Rules

- **Every command is an entry of the one list, `COMMANDS`; a new one changes only what [`a-command.md`](../../../.agents/skills/writing-clis/references/a-command.md#adding-a-command) lists.** Held by `a_command_is_run_taken_and_told_by_its_entry_alone`, the census and review.
- **A command says all that it takes in its form, and its leaf answers from what the form read, `Given`, never reading its words again; one that takes nothing has `Form::NOTHING`.** Held by the tests of `words` and the census.
- **The program reads a line by its command's form, or a listing's, before anything runs, and lists, as CLI-001, CLI-002 and CLI-004 say whole; a path by place that opens with `--` is given as `./--…`.** Held by the tests of `words` and `answers`, and the census.
- **A command returns its answer, and never prints or ends the process; `serve` alone says lines before it, through the sayer that `run` hands each command,** so that the program's `main` is the one place that opens its output: [`decide-apart-from-apply.md`](../../../.agents/patterns/decide-apart-from-apply.md). Held by OUT-001 and `clippy/exit`.
- **No line of the program's own holds what a database's address gives as its password or its user's part, or a text that is not read as an address:** one reader, the program's, decides what an address is, writes of it only a host or a socket's folder of plain characters and a database's name, and [`database.rs`](src/database.rs), the one check of `--database` and `FIRSTORDER_DATABASE`, asks it through `Addresses::read`. A password of digits and then an unencoded `?` or `#` makes its user the host, by the URL's own grammar, which no reader can tell from a host of that name: the rule does not claim that case. Held by the tests `an_address_out_of_place_is_refused_and_no_line_holds_its_password` and `a_database_that_cannot_be_reached_is_away` of the program, `an_address_in_an_argument_that_holds_a_password_is_refused` here, and `whatever_text_is_read_what_is_written_of_it_is_plain`, `a_text_whose_user_and_password_slipped_out_of_place_is_not_read` and `an_address_that_names_no_database_is_written_as_its_host_alone` of `pg`.
- **The forge's token is read from one variable, named by `FORGE_TOKEN_VARIABLE`, which the program's `main` reads, each refusal's fix names and `dev read`'s sentence holds,** so that what a caller sets is what the program reads. Held by `dev_reads_sentence_names_the_variable_that_the_program_reads`, for the sentence; by `a_token_that_is_no_text_is_refused_before_the_forge_is_asked`, for its judging; by review, for the one line of `main` that reads it. Landing's hand-run recorder, in `infrastructure/examples/`, spells it: landing may not name the commands.
- **A command's name enters `## Language` below in the change that lists it,** before the code says it, so that a word has one definition; the card commands share one: [`a-command.md`](../../../.agents/skills/writing-clis/references/a-command.md#adding-a-command). Held by review.

## Map

<!-- begin generated map -->
<!-- end generated map -->
- [`commands.rs`](src/commands.rs): `COMMANDS`, the list of commands.
- [`answers.rs`](src/answers.rs): `Program`, `run` and `takes`; [`listing.rs`](src/answers/listing.rs), the listings.
- [`words.rs`](src/words.rs): the one reader of the words after a command's own. [`shell.rs`](src/shell.rs): a next action's word, quoted for a shell.
- [`database.rs`](src/database.rs): `Addresses`. [`refused.rs`](src/refused.rs): `Refused`. [`testing.rs`](src/testing.rs): the stand-ins.
- Each leaf, with its part: [`describe.rs`](src/describe.rs), [`cases.rs`](src/cases.rs), [`read.rs`](src/read.rs), [`doctor.rs`](src/doctor.rs), [`policy.rs`](src/policy.rs), [`serve.rs`](src/serve.rs) and [`card.rs`](src/card.rs), the card commands'.
- [`census.rs`](tests/cli/census.rs): the census.

## Language

Owns:

- **command (of the command line)**: one entry of `COMMANDS`: the words after the program's name, its sentence, its declarations, what it takes and its leaf. In this row command alone means this one; board owns **command (to the board)**.
- **leaf**: a command's code that answers from what its form read, in a file of its own.
- **`describe`**: the command that says what the program is, and the parts that it is made of.
- **`dev cases`**: the command that answers each case of standard input by its rule, as its sentence in `COMMANDS` says whole.
- **`dev read`**: the command that asks the forge for each pull named, as its sentence and `read.rs` say whole.
- **`doctor --replay`**: the command that replays the board's log, writing nothing, as its sentence in `COMMANDS` says whole.
- **`DevRead`, `Serve`, `Addresses` and `DoctorReplay`**: what the host hands `dev read`, `serve`, a command that opens a database, and `doctor --replay`, as `Program`'s fields; `Addresses` names the database and reads its address as an `AddressRead`.
- **`policy check`**: the command that reads the policy in one folder, as its sentence and `policy::held` say whole.
- **`serve`**: the command that serves the API on one database, under the policy in one folder, as its sentence in `COMMANDS` says whole. It refuses a wrong line, address, policy or token before anything connects, the forge's token as the host's forge says.
- **card commands**: the group `card`, each one call of the client, naming a card by its id or key, as `card.rs` says. One that writes sends the board's command of its name under `--key`'s key, printed by an earlier run, else a new one from `Keys`, printed; the same line under the same key is the same command, and a `create` whose id another key's card holds is refused `duplicate`.
- **address to listen on (of `serve`)**: the host and the port where `serve` takes connections: `--listen`'s, else the loopback's, `127.0.0.1:7171`. Port `0` lets the system choose, and `serve` answers the one chosen. In this row address to listen on is this one; utils owns **address (of a database)**.
- **case**: one recorded call of a function of the program, as one line of JSON: its rule, `rule`; its values, `args` and `defaults`; and what it answered, `ok`, or raised, `raised`. It may carry `stays`, where it may not leave where it was recorded. A value is written in place: its bytes as text, else `{"$base64": …}` where they are no UTF-8.
- **rule**: a named decision of the program that a recorded case asks, as `diffs.patch_ids`: the trait `Rules`, which the host fills from its table, answers a case by the rule that it names, and refuses a name that the table does not hold. The tools' **rule** is another sense, stated in [`tools/AGENTS.md`](../../../tools/AGENTS.md).
- **judgement (of a policy)**: what a context refuses in a policy that read, said as its problems: the trait `Judgements`, which the host fills from the contexts, the board's and then landing's, as it fills `Rules`.
- **program (as the commands are handed it)**: the one value, `Program`, that the host makes once and `run` answers every command with: its version, and a part for each command that needs one. Program alone means `firstorder` itself.
- **refused (by a part)**: what a part of the host answers when it cannot do what a command asks: `Refused`, a refusal and its fix. The client's **stop (of a call)** is its sense.
- **census**: a test that reads every entry of one list and holds each to what every entry owes; the census holds each of `COMMANDS` to what it owes its callers.
- **flag**: a word opening with `--`, taken once, anywhere after the command's words, with the next word as its value or alone, required or not: `Flag`. **either (of a form)**: two flags of which a line gives one: `Either`. **withheld (of a value)**: never said back, as a card's words: `Values::Withheld`.
- **choice (declared)**: the closed set that a word by place or a flag's value is held to, given by the type that owns the set, so that the two cannot disagree: `Choice`. **written (of a word)**: how a word must be written, as `owner/name#number`: `Written`.
- **details (of a usage refusal)**: its facts by key: `places`, the count of words by place; `flag`, the flag that is wrong, up to any `=`, or missing; `flags`, the pair given both or neither; `closest`, the commands or flags nearest what was given; `argument`, the place, by what it names, or the flag whose value is wrong; `valid`, the choice's values; `written`, how the value is written.
- **effect (of a command)**: what a command does to what it reaches: it reads, writes or destroys. In this row effect alone means this one; board owns **effect (of a tag)**, and flow **effect (an act owed outside)**.
- **level (of a command)**: who meets it first, 0 to 3: `wire::Level`. In this row level alone means this one; flow owns **level (of a budget)**.
- **group (of commands)**: the commands whose words open with one word and then one that is no flag, read from `COMMANDS`. Board owns **group (of tags)**.
- **external (of a command)**: whether it reaches outside the program's own: `Command::external`.
- **reversible (of a command)**: whether what it does can be undone: `Command::reversible`. Board owns **reversible (of an ask)**.

Reads from below: from `wire`, envelope, refusal, code, next action, description (of the program), listing (of commands), case answer, forge answer, served, saying and credentials (file); from access's page, first token. Reads from the client's hub, beside it in the row: client, transport and stop (of a call). Reads from the board's page: policy, policy file, problem (of a policy), checked (policy), replayed, drifted, key (of a command), key (of a card), expect (of a command), revision, card view, committed (of a command), role (of a column) and kind (of a link); from landing's: forge, pull as found and failure (of the forge); each of which `wire` publishes. Each keeps its owner's sense.

## Commands

```sh
cargo test --package firstorder-cli  # the crate's tests, the census among them
```
