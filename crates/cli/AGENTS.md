The commands, and the typed client.

The row `cli`, which holds one crate today: `cli/`, the commands, in the package `firstorder-cli`. This hub speaks for that crate too.

## Rules

- **Load the skill [`writing-clis`](../../.agents/skills/writing-clis/SKILL.md) before you add or change a command, its answer or a refusal,** so that a command is written from its rules as written: the skill is the long form of every rule here. Held by review.
- **Every command is an entry of the one list, `COMMANDS`; a new command adds its entry, its leaf, the leaf's `mod` line and its word below, and changes nothing else here, in the example or in the host,** so that what the program runs, takes, offers next and what the census reads are one list; only a part of the host that no command needed before enters `Program` and the host's `main`. Held by the census, for a next action; by `a_command_is_run_taken_and_told_by_its_entry_alone`, which plants into a list of its own; by review, for the rest.
- **A command that takes words after its own reads them through the one reader, `words::read`, by its entry's form, and one that takes none says so in its form, `Form::NOTHING`.** Held by the tests of `words`; by the census, for a command that takes none.
- **A command returns its answer, and never prints or ends the process,** so that the program's `main` is the one place that opens its output: [`decide-apart-from-apply.md`](../../.agents/patterns/decide-apart-from-apply.md). Held by OUT-001 and `clippy/exit`.
- **What a command answers is a type of [`wire/`](../wire/AGENTS.md), and this row adds no shape and no code of a refusal,** so that every caller reads one language. Held by review.
- **No line that the program writes holds what a database's address gives as its password or its user's part, and a text that is not read as an address is written nowhere:** one reader, the program's, decides what an address is, writes of it only a host or a socket's folder of plain characters and a database's name, and `serve`'s check of `--database` and of `FIRSTORDER_DATABASE` asks it through `Serve::read`. A password of digits and then an unencoded `?` or `#` makes its user the host, by the URL's own grammar, which no reader can tell from a host of that name: the rule does not claim that case. Held by the tests `an_address_out_of_place_is_refused_and_no_line_holds_its_password` and `a_database_that_cannot_be_reached_is_away` of the program, `an_address_in_an_argument_that_holds_a_password_is_refused` here, and `whatever_text_is_read_what_is_written_of_it_is_plain`, `a_text_whose_user_and_password_slipped_out_of_place_is_not_read` and `an_address_that_names_no_database_is_written_as_its_host_alone` of `pg`.
- **The forge's token is read from one variable, named by `FORGE_TOKEN_VARIABLE`, which the program's `main` reads, each refusal's fix names and `dev read`'s sentence holds,** so that what a caller sets is what the program reads. Held by `dev_reads_sentence_names_the_variable_that_the_program_reads`, for the sentence; by `a_token_that_is_no_text_is_refused_before_the_forge_is_asked`, for its judging; by review, for the one line of `main` that reads it. The hand-run recorder under landing's `infrastructure/examples/` spells the name, since landing may not name the commands.
- **A command's name enters `## Language` below in the change that lists it,** before the code says it, so that a word has one definition: [`a-command.md`](../../.agents/skills/writing-clis/references/a-command.md#adding-a-command). Held by review.

## Map

<!-- begin generated map -->
- [`cli/`](cli/): the commands. Each line of words is answered with one line of JSON, the envelope of the published language, and with the status to exit with.
<!-- end generated map -->
- [`cli/src/commands.rs`](cli/src/commands.rs): the list of commands, each with its words, its sentence, its effect, what it takes and its leaf.
- [`cli/src/answers.rs`](cli/src/answers.rs): `Program`, the parts that the program hands the commands; `run`, which writes the answer to a line of words to the output that it is given, and returns the status to exit with; and `takes`.
- [`cli/src/words.rs`](cli/src/words.rs): the one reader of the words after a command's own.
- [`cli/src/describe.rs`](cli/src/describe.rs): what `describe` answers.
- [`cli/src/cases.rs`](cli/src/cases.rs): what `dev cases` answers, and `Rules`, the value by which the program hands it its rules.
- [`cli/src/policy.rs`](cli/src/policy.rs): what `policy check` answers, and `Judgements`, the value by which the program hands it the contexts' judgements.
- [`cli/src/read.rs`](cli/src/read.rs): what `dev read` answers, and `DevRead`, what it asks.
- [`cli/src/serve.rs`](cli/src/serve.rs): what `serve` answers; `Serve`, the value by which the program hands it its server; `Serving`, what it is asked to serve; and `Unserved`, why it did not.
- [`cli/src/shell.rs`](cli/src/shell.rs): a word of a next action, written as a shell reads it back as one word.
- [`cli/tests/cli/census.rs`](cli/tests/cli/census.rs): the census.

## Language

Owns:

- **command (of the command line)**: one entry of `COMMANDS`: the words that a caller types after the program's name, a sentence that says what running it does, its effect, what it takes after its words, and its leaf. In this row command alone means this one; board owns **command (to the board)**.
- **leaf**: a command's code that reads the words after the command's own and answers, kept in a file of its own.
- **`describe`**: the command that says what the program is, and the parts that it is made of.
- **`dev cases`**: the command that answers each case of standard input, one a line, by the rule that it names, and gives the answers in their order; one line that cannot be answered refuses all of them, with its number. It knows no rule: the program hands it its rules, as one value.
- **`dev read`**: the command that asks the forge once for each pull named, each written `owner/name#number`, and for none after it says that it is limited, and answers each in the order named, as found or with its failure (of the forge), with what to run again for those that asking again may mend; a line that names no pull is refused before the forge is asked. The token in `FIRSTORDER_FORGE_TOKEN`, where it is set, says who asks. It knows no forge: the program hands it its `DevRead`.
- **`DevRead`**: what the program hands `dev read`, which the host fills: it asks the forge once for each pull named, and answers each as found or with its failure (of the forge). `Program` holds it as `dev_read`.
- **`policy check`**: the command that reads the policy in one folder, as `firstorder policy check <folder>`, and answers the policy files read, or refuses the policy with each of its problems: those of the folder's reading, else of the policy's, else those that the contexts judge. It is given no card, so it lists none. It knows no context: the program hands it their judgements, as one value.
- **`serve`**: the command that serves the API on one database, under the policy in one folder, which it takes as it starts, as `firstorder serve --policy <folder>`, until a signal stops it, after which it waits 10 s at most for the requests that it is answering, and answers the address that it listened on and the policy's number; a signal that comes while it starts ends it with no line. The database is named by `FIRSTORDER_DATABASE`, or by `--database`, whose address may hold no password; what the address leaves out, the driver takes from Postgres's own variables, as `PGPASSWORD`; it listens on the address to listen on; with `--first-token <file>`, it writes the first token there where no owner holds a live one. It refuses a line, an address or a policy that is wrong before anything connects. It knows no server: the program hands it one, as one value, `Serve`.
- **address to listen on (of `serve`)**: the host and the port where `serve` takes connections: `--listen`'s, else the loopback's, `127.0.0.1:7171`. Port `0` lets the system choose, and `serve` answers the port chosen. In this row address to listen on is this one; utils owns **address (of a database)**.
- **case**: one recorded call of a function of the program, as one line of JSON: the name of its rule, `rule`; the values it was given, `args` and `defaults`; and what it answered, `ok`, or raised, `raised`. It may also carry `stays`, where it may not leave the place it was recorded in. No rule reads `defaults` or `stays` yet. A value is written in place, its bytes as text, or as `{"$base64": …}` where they are no UTF-8.
- **rule**: a named decision of the program that a recorded case asks, as `diffs.patch_ids`: the trait `Rules`, which the host fills from its table of rules, answers a case by the rule that the case names, and a name that the table does not hold is refused. The tools' **rule** is another sense, stated in [`tools/AGENTS.md`](../../tools/AGENTS.md).
- **judgement (of a policy)**: what a context refuses in a policy that read, said as its problems: the trait `Judgements`, which the host fills from the contexts, the board's and then landing's, as it fills `Rules`.
- **program (as the commands are handed it)**: the one value that the host makes once and that `run` answers every command with: the program's version, its rules, its judgements, its server and its `DevRead`. The type is `Program`; program alone means `firstorder` itself.
- **census**: a test that reads every entry of one list, and holds each to what every entry owes. The census of commands reads `COMMANDS`, and holds each command to what every command owes its callers.
- **effect (of a command)**: what a command does to what it reaches: it reads, it writes, or it destroys. In this row effect alone means this one; board owns **effect (of a tag)**, and flow **effect (an act owed outside)**.

Reads from below: from `wire`, envelope, refusal, code, next action, description (of the program), case answer, forge answer, served and credentials (file); from access's page, first token. Reads from the board's page: policy, policy file, problem (of a policy) and checked (policy); from landing's: forge, pull as found and failure (of the forge); each of which `wire` publishes. Each keeps its owner's sense.

Never says: lane; ledger.

## Commands

```sh
cargo test --package firstorder-cli  # the crate's tests, the census among them
```

## Pointers

- [`writing-clis`](../../.agents/skills/writing-clis/SKILL.md), how a command is written, and each rule with what holds it
- [`../wire/AGENTS.md`](../wire/AGENTS.md), the envelope, the refusal and its codes
