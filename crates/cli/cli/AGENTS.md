The commands. Each line of words is answered with one line of JSON, the envelope of the published language, last, after any sayings, and with the status to exit with.

The crate `cli/`, the package `firstorder-cli`, of the row `cli`, whose [hub](../AGENTS.md) its rules join.

## Rules

- **Every command is an entry of the one list, `COMMANDS`; a new one changes only what [`a-command.md`](../../../.agents/skills/writing-clis/references/a-command.md#adding-a-command) lists.** Held by `a_command_is_run_taken_and_told_by_its_entry_alone`, the census and review.
- **A command says all that it takes in its form, and its leaf answers from what the form read, `Given`, never reading its words again; one that takes nothing has `Form::NOTHING`.** Held by the tests of `words` and the census.
- **The program reads a line by its command's form, or a listing's, before anything runs, and lists, as CLI-001, CLI-002 and CLI-004 say whole; a word by place that opens with `--` is given as its `Place` says: a path as `./--…`, a title by `card edit --title`.** Held by the tests of `words` and `answers`, and the census.
- **A command returns its answer, and never prints or ends the process; one that serves says lines before it, through the sayer that `run` hands each command,** so that the program's `main` is the one place that opens its output: [`decide-apart-from-apply.md`](../../../.agents/patterns/decide-apart-from-apply.md). Held by OUT-001 and `clippy/exit`.
- **No line of the program's own holds what a database's address gives as its password or its user's part, or a text that is not read as an address:** one reader, the program's, decides what an address is, writes of it only a host or a socket's folder of plain characters and a database's name, and [`database.rs`](src/database.rs), the one check of `--database` and `FIRSTORDER_DATABASE`, asks it through `Addresses::read`. A password of digits and then an unencoded `?` or `#` makes its user the host, by the URL's own grammar, which no reader can tell from a host of that name: the rule does not claim that case. Held by the tests `an_address_out_of_place_is_refused_and_no_line_holds_its_password` and `a_database_that_cannot_be_reached_is_away` of the program, `an_address_in_an_argument_that_holds_a_password_is_refused` here, and `whatever_text_is_read_what_is_written_of_it_is_plain`, `a_text_whose_user_and_password_slipped_out_of_place_is_not_read` and `an_address_that_names_no_database_is_written_as_its_host_alone` of `pg`.
- **The forge's token is read from one variable, named by `FORGE_TOKEN_VARIABLE`, which the program's `main` reads, each refusal's fix names and `dev read`'s sentence holds,** so that what a caller sets is what the program reads. Held by `dev_reads_sentence_names_the_variable_that_the_program_reads`, for the sentence; by `a_token_that_is_no_text_is_refused_before_the_forge_is_asked`, for its judging; by review, for the one line of `main` that reads it. Landing's hand-run recorder, in `infrastructure/examples/`, spells it: landing may not name the commands.
- **A command's name enters `## Language` below in the change that lists it,** before the code says it; the card commands share one: [`a-command.md`](../../../.agents/skills/writing-clis/references/a-command.md#adding-a-command). Held by review.

## Map

<!-- begin generated map -->
<!-- end generated map -->
- [`commands.rs`](src/commands.rs): `COMMANDS`, the list of commands.
- [`answers.rs`](src/answers.rs): `Program`, `run` and `takes`; [`listing.rs`](src/answers/listing.rs), the listings.
- [`words.rs`](src/words.rs): the one reader of the words after a command's own.
- [`database.rs`](src/database.rs): `Addresses`. [`refused.rs`](src/refused.rs): `Refused`. [`testing.rs`](src/testing.rs): the stand-ins.
- Each leaf, with its part: [`describe.rs`](src/describe.rs), [`search.rs`](src/answers/search.rs), [`cases.rs`](src/cases.rs), [`read.rs`](src/read.rs), [`doctor.rs`](src/doctor.rs), [`policy.rs`](src/policy.rs), [`serve.rs`](src/serve.rs), [`up.rs`](src/serving/up.rs), [`card.rs`](src/card.rs), the card commands', and [`org/`](src/org/operate.rs), the commands of organisations'.
- [`census.rs`](tests/cli/census.rs): the census.

## Language

Owns:

- **command (of the command line)**: one entry of `COMMANDS`: the words after the program's name, its sentence, its declarations, what it takes and its leaf. In this row command alone means this one; board owns **command (to the board)**.
- **leaf**: a command's code that answers from what its form read, in a file of its own.
- **`describe`**: the command that says what the program is, and its parts, or one command whole, as `--help` after its words does.
- **`search`**: the command that lists those that fit an **intent**, a caller's aim, best first.
- **`dev cases`**: the command that answers each case of standard input by its rule.
- **`dev read`**: the command that asks the forge for each pull named, as `read.rs` says.
- **`doctor --replay`**: the command that replays the board's log, writing nothing.
- **commands of organisations**: `migrate`, `org create` and `org list`, each as its sentence says.
- **`DevRead`, `Serve`, `Start`, `Addresses`, `DoctorReplay` and `Operate`**: the parts that the host fills, as `Program`'s fields, each for the commands that its own text names.
- **`policy check`**: the command that reads a folder's policy, as its sentence and `policy::held` say whole.
- **`serve`**: the command that runs both `Parts`, or one, as its sentence says whole.
- **`up`**: the command that brings the program up on one machine and serves it, as its sentence says whole.
- **card commands**: the group `card`, each one call of the client, naming a card by its id or key. One that writes sends the board's command of its name, or `set-owner` by `card assign --owner`, under `--key`'s key, else a new one from `Keys`, printed; the same line under the same key is the same command, and a `create` whose id another key's card holds is refused `duplicate`.
- **address to listen on (of `serve`)**: the host and the port where `serve` takes connections: `--listen`'s, else `serve.rs`'s `LISTEN`. Utils owns **address (of a database)**.
- **case**: one recorded call of a function of the program, as one line of JSON: its rule, `rule`; its values, `args` and `defaults`; and what it answered, `ok`, or raised, `raised`. It may carry `stays`, where it may not leave where it was recorded. A value is written in place: its bytes as text, else `{"$base64": …}` where they are no UTF-8.
- **rule**: a named decision of the program that a recorded case asks, as `diffs.patch_ids`: the trait `Rules`, which the host fills from its table, answers a case by the rule that it names, and refuses a name that the table does not hold. [Tools](../../../tools/AGENTS.md) own another **rule**.
- **judgement (of a policy)**: what a context refuses in a policy that read, said as its problems: the trait `Judgements`, which the host fills from the contexts, the board's and then landing's, as it fills `Rules`.
- **program (as the commands are handed it)**: the one value, `Program`, that the host makes once and `run` answers every command with. Program alone means `firstorder` itself.
- **refused (by a part)**: what a part of the host answers when it cannot do what a command asks: `Refused`, a refusal and its fix. The client's **stop (of a call)** is its sense.
- **census**: a test that holds each entry of one list to what every entry owes: here each of `COMMANDS`, to its callers.
- **flag**: a word opening with `--`, taken once, anywhere after the command's words, with a value or alone: `Flag`. **either (of a form)**: two flags of which a line gives one: `Either`. **together (of a pair)**: both or neither: `Flag::together_with`. **barred**: never beside a value of another: `Flag::not_with`. **withheld (of a value)**: never said back: `Values::Withheld`.
- **choice (declared)**: the closed set that a word by place or a flag's value is held to, listed by the type that owns it, else in the leaf, held to the type by a test: `Choice`. **written (of a word)**: how a word must be written, as `owner/name#number` or a UUID, and where a caller finds one, where its fix says it: `Written`.
- **details (of a usage refusal)**: its facts by key: `places`, the count of words by place; `flag`, the flag wrong or missing, by its name alone; `flags`, an either, a pair, or a barred flag with the other; `closest`, the commands or flags nearest what was given; `group`, the group given for a command; `argument`, the place, by what it names, or the flag whose value is wrong; `valid`, the choice's values; `written`, how the value is written.
- **effect (of a command)**: what it does to what it reaches: `wire::Effect`. Board owns **effect (of a tag)**, and flow **effect (an act owed outside)**.
- **level (of a command)**: who meets it first, 0 to 3: `wire::Level`. In this row level alone means this one; flow owns **level (of a budget)**.
- **group (of commands)**: the commands whose words open with one word and then one that is no flag, read from `COMMANDS`. Board owns **group (of tags)**.
- **external (of a command)**: whether it reaches outside the program's own: `Command::external`.
- **reversible (of a command)**: whether what it does can be undone: `Command::reversible`. Board owns **reversible (of an ask)**.

Reads from below: from `wire`, envelope, refusal, code, next action, description (of the program), listing (of commands), case answer, forge answer, served, saying and credentials (file); from access's page, first token, organisation and database role; from [charts](../../../charts/AGENTS.md), part (of `serve`). Reads from the client's hub, beside it in the row: client, transport and stop (of a call). Reads from the board's page: policy, policy file, problem (of a policy), checked (policy), replayed, drifted, key (of a command), key (of a card), expect (of a command), revision, card view, committed (of a command), role (of a column) and kind (of a link); from landing's: forge, pull as found and failure (of the forge); each of which `wire` publishes. Each keeps its owner's sense.

## Commands

```sh
cargo test --package firstorder-cli  # the crate's tests
```
