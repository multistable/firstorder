The commands. Each line of words is answered with one line of JSON, the envelope of the published language, last, after any sayings, and with the status to exit with.

The crate `cli/`, the package `firstorder-cli`, of the row `cli`, whose [hub](../AGENTS.md) its rules join.

## Rules

- **Every command is an entry of the one list, `COMMANDS`; a new one changes only what [`a-command.md`](../../../.agents/skills/writing-clis/references/a-command.md#adding-a-command) lists.** Held by `a_command_is_run_taken_and_told_by_its_entry_alone`, the census and review.
- **A command says all that it takes in its form, and its leaf answers from what the form read, `Given`, never reading its words again; one that takes nothing has `Form::NOTHING`.** Held by the tests of `words` and the census.
- **The program reads a line by its command's form, or a listing's, before anything runs, and lists, as CLI-001, CLI-002 and CLI-004 say whole; a word by place that opens with `--` is given as its `Place` says: a path as `./--…`, a title by `card edit --title`.** Held by the tests of `words` and `answers`, and the census.
- **A command returns its answer, and never prints or ends the process; one that goes on says lines before it, through the sayer that `run` hands each command,** so that the program's `main` is the one place that opens its output: [`decide-apart-from-apply.md`](../../../.agents/patterns/decide-apart-from-apply.md). Held by OUT-001 and `clippy/exit`.
- **No line of the program's own holds what a database's address gives as its password or its user's part, or a text that is not read as an address:** one reader, the program's, decides what an address is, writes of it only a host or a socket's folder of plain characters and a database's name, and `database.rs`, the one check of `--database` and `FIRSTORDER_DATABASE`, asks it through `Addresses::read`. A password of digits and then an unencoded `?` or `#` makes its user the host, by the URL's own grammar, which no reader can tell from a host of that name: the rule does not claim that case. Held by `an_address_out_of_place_is_refused_and_no_line_holds_its_password` and `a_database_that_cannot_be_reached_is_away` of the program, `an_address_in_an_argument_that_holds_a_password_is_refused` here, and `whatever_text_is_read_what_is_written_of_it_is_plain`, `a_text_whose_user_and_password_slipped_out_of_place_is_not_read` and `an_address_that_names_no_database_is_written_as_its_host_alone` of `pg`.
- **The forge's token is read from one variable, named by `FORGE_TOKEN_VARIABLE`, which the program's `main` reads, each refusal's fix names and the sentences of `dev read` and `dev guards` hold,** so that what a caller sets is what the program reads. Held by `dev_reads_sentence_names_the_variable_that_the_program_reads` and its like, for the sentences; by `a_token_that_is_no_text_is_refused_before_the_forge_is_asked`, for its judging; by review, for the one line of `main` that reads it. Landing's `guards/words.rs` and its hand-run recorder spell it: landing may not name the commands.
- **A command's name enters `## Language` of [`src/`](src/AGENTS.md) in the change that lists it,** before the code says it; the card commands share one, as `a-command.md` says. Held by review.

## Map

<!-- begin generated map -->
- [`src/`](src/AGENTS.md): the leaves of the command line: each command, by its name.
<!-- end generated map -->
- [`commands.rs`](src/commands.rs): `COMMANDS`, the list.
- [`answers.rs`](src/answers.rs): `Program`, `run` and `takes`; [`listing.rs`](src/answers/listing.rs), the listings.
- [`words.rs`](src/words.rs): the one reader of the words after a command's own.
- [`database.rs`](src/database.rs): `Addresses`, `DatabaseGiven`. [`refused.rs`](src/refused.rs): `Refused`. [`testing.rs`](src/testing.rs): the stand-ins.
- Each leaf, with its part: [`describe.rs`](src/describe.rs), [`search.rs`](src/answers/search.rs), [`cases.rs`](src/cases.rs), [`read.rs`](src/read.rs), [`guards.rs`](src/read/guards.rs), [`replay.rs`](src/replay.rs), [`policy.rs`](src/policy.rs), `policy check`'s, [`show.rs`](src/policy/show.rs), `policy show`'s, [`permission.rs`](src/permission.rs), [`serve.rs`](src/serve.rs), [`up.rs`](src/serving/up.rs), [`doctor.rs`](src/serving/doctor.rs), [`smoke.rs`](src/serving/smoke.rs), [`page.rs`](src/feed/page.rs), the feed's, [`list.rs`](src/asked/list.rs) and [`show.rs`](src/asked/show.rs), the asks', [`list.rs`](src/repository/list.rs) and [`get.rs`](src/repository/get.rs), the repositories', [`show.rs`](src/skill/show.rs) and [`install.rs`](src/skill/install.rs), the skill's, [`card.rs`](src/card.rs), the card commands', [`create.rs`](src/automation/create.rs), `automation create`'s, and [`org/`](src/org/operate.rs), the other commands of organisations', with the part that answers them all.
- [`census.rs`](tests/cli/census.rs): the census.

## Language

Owns:

- **command (of the command line)**: one entry of `COMMANDS`: the words after the program's name, its sentence, its declarations, what it takes and its leaf. In this row command alone means this one; board owns **command (to the board)**.
- **leaf**: a command's code that answers from what its form read, in a file of its own.
- **`DevRead`, `DevGuards`, `Serve`, `Start`, `Pace`, `Addresses`, `DevReplay` and `Operate`**: the parts that the host fills, as `Program`'s fields, each for the commands that its own text names.
- **address to listen on (of `serve`)**: the host and the port where `serve` takes connections: `--listen`'s, else `serve.rs`'s `LISTEN`; and, of the front's metrics, `--metrics`'s, which has no default. Utils owns **address (of a database)**.
- **login (of a database)**: how a command logs in to the database that it is given: by a password, or, as `--database-login token` says, by a token: `DatabaseLogin`. Utils own **login (of an address)** and **login (to a database)**.
- **case**: one recorded call of a function of the program, as one line of JSON: its rule, `rule`; its values, `args` and `defaults`; and what it answered, `ok`, or raised, `raised`. It may carry `stays`, where it may not leave where it was recorded. A value is written in place: its bytes as text, else `{"$base64": …}` where they are no UTF-8.
- **rule**: a named decision of the program that a recorded case asks, as `diffs.patch_ids`: the trait `Rules`, which the host fills from its table, answers a case by the rule that it names, and refuses a name that the table does not hold. [Tools](../../../tools/AGENTS.md) own another **rule**.
- **judgement (of a policy)**: what a context refuses in a policy that read, said as its problems: the trait `Judgements`, which the host fills from the contexts, the board's and then landing's, as it fills `Rules`.
- **program (as the commands are handed it)**: the one value, `Program`, that the host makes once and `run` answers every command with. Program alone means `firstorder` itself.
- **refused (by a part)**: what a part of the host answers when it cannot do what a command asks: `Refused`, a refusal and its fix. The client's **stop (of a call)** is its sense.
- **census**: a test that holds each entry of one list to what every entry owes: here each of `COMMANDS`, to its callers.
- **flag**: a word opening with `--`, taken once, anywhere after the command's words, with a value or alone: `Flag`. **repeated (of a flag)**: once for each value, each withheld: `Flag::repeated`. **either (of a form)**: two flags of which a line gives one: `Either`. **together (of a pair)**: both or neither: `Flag::together_with`. **barred**: never beside a value of another: `Flag::not_with`. **withheld (of a value)**: never said back: `Values::Withheld`.
- **choice (declared)**: the closed set that a word by place or a flag's value is held to, listed by the type that owns it, else in the leaf, held to the type by a test: `Choice`. **written (of a word)**: how a word must be written, as `owner/name#number` or a UUID: `Written`.
- **details (of a usage refusal)**: its facts by key: `places`, the count of words by place; `flag`, the flag wrong or missing, by its name alone; `flags`, an either, a pair, or a barred flag with the other; `closest`, the commands or flags nearest what was given; `group`, the group given for a command; `argument`, the place, by what it names, or the flag whose value is wrong; `valid`, the choice's values; `written`, how the value is written.
- **effect (of a command)**: what it does to what it reaches: `wire::Effect`. Board owns **effect (of a tag)**, and flow **effect (an act owed outside)**.
- **level (of a command)**: who meets it first, 0 to 3: `wire::Level`. In this row level alone means this one; flow owns **level (of a budget)**.
- **group (of commands)**: the commands whose words open with one word and go on with another, read from `COMMANDS`. Board owns **group (of tags)**.
- **external (of a command)**: whether it reaches outside the program's own: `Command::external`.
- **reversible (of a command)**: whether what it does can be undone: `Command::reversible`. Board owns **reversible (of an ask)**.

Reads from below: from `wire`, envelope, refusal, code, next action, description (of the program), listing (of commands), case answer, forge answer, served, saying and credentials (file); from access's page, automation, first token, organisation and database role; from [charts](../../../charts/AGENTS.md), part (of `serve`). From the client's hub: client, transport and stop (of a call). From the board's page: policy, policy file, problem (of a policy), checked (policy), replayed, drifted, chain (of a log), broken (of a chain), key (of a command), key (of a card), expect (of a command), revision, card view, committed (of a command), role (of a column), tag, pause, resume, link, ask, pass (of held words), option (of an ask), need (of an ask), kind (of an ask or a link), note, check, state (of a check), waive, proof (of a card), entry (of a proof), consult and piece; from landing's: forge, pull as found and failure (of the forge); each of which `wire` publishes. Each keeps its owner's sense.

## Commands

```sh
cargo test --package firstorder-cli  # the crate's tests
```
