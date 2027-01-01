# A command

How a command enters the program, and what holds every command. Open this before you add a command, change a command's words, its sentence or its effect, or add a rule that every command owes.

## One list of commands

**Every command is an entry of one list, as data, and the program runs and offers a command only from that list,** so that what the program says of a command is what it runs. `describe` says what the program is, or one command whole, and a refusal offers `describe` last, after the line run again where `offered` says that may mend it, or after `card show` of the card where a card command's refusal sends its caller to it, or after `org list` where `org create` is refused `answer_lost`, but for a policy's problems, which offer `policy check` of its folder alone, as step 4 says; what a line that is refused before any command runs offers ahead of `describe`, and where its fix points, `cargo xtask explain CLI-001` says.

Two things that the program does are no commands, but roles that another program starts it in: the [supervisor of an attempt](../../../../crates/cli/runner/AGENTS.md), by the name that it is started under, and the [scripted turn](../../../../crates/cli/turn/AGENTS.md), by the word `scripted-turn`. `main` takes each before a command reads a word, and neither is an entry of the list, so nothing offers one. What a person or an agent runs is a command.

The list is `COMMANDS`, in [`crates/cli/cli/src/commands.rs`](../../../../crates/cli/cli/src/commands.rs). An entry is a `Command`, which is the whole of what the program knows of the command: what a caller reads of it, and its leaf, the code that answers from what the command's form read, kept in a file of its own. A new command's entry stands first in its leaf's file, and the list names it, so that the list's file gains its name and nothing more; beside the list stand those of `describe`, `search`, `dev cases`, `dev read`, `dev replay`, `policy check` and `serve`.

| Field | What it is |
|---|---|
| `words` | what a caller types after the program's name, parted by a space |
| `says` | what running the command does, in one sentence |
| `effect` | what the command does to what it reaches |
| `reversible` | whether what it does can be undone |
| `external` | whether it reaches outside the program's own: a system that another runs, as the forge, or a person |
| `level` | who meets it first, `Level::Zero` to `Level::Three` |
| `examples` | one to three lines that run it, each the words after the program's name |
| `given` | what it takes after its words, as the fix of a line that its form does not take says it: `and one folder`; it names each word by place, each flag that a line must give and each flag of its either |
| `form` | what it takes after its words, as the one reader of words reads them: its words by place, and the closed list of its flags, each once, with a value or alone, in any order, `Flag::repeated` where a line may give it again with one more value, `Flag::required` where a line must give it, or `Flag::required_or` where the fix of a line without it says what to run instead, and `Flag::together_with` on each of two that a line gives together or not at all, and `Flag::not_with` on one that a line never gives beside a value of another; its `either`, two flags of which a line gives one; a word by place or a value may be held to a declared choice, or to the way that it is written; the program takes a line that the form takes, and no other |
| `run` | its leaf's answer, given the program's parts, what the form read of the words after its own, `Given`, the program's input and what writes a line that a command says before its answer, which a command that serves alone uses |

- **A line is found in the list before it is run,** so that no command runs that the list lacks.
- **What the program says of a command, it reads from the command's entry:** the next action of a refusal is made of the entry's `words` and its `says`, and neither is typed a second time.
- **`says` is a whole sentence, in the words of someone who looks for the command,** so that a reader who searches by what they want to do finds it.

Held by the census, below, for a next action that names no command of the list, or gives it what it does not take, and for a `says` that does not end as a sentence does; by the compiler, for an entry that nothing names, which is dead code; and by review, for a text that is typed a second time.

## A command declares what it does

**A command says what it does to what it reaches: it reads, it writes, or it destroys,** so that a caller knows before running it whether the command can be run to look. **It says apart whether what it does can be undone,** `reversible`, so that a caller knows whether it can be put back: true of a command that reads. No command of the list puts back whole what another wrote, so each one that writes or destroys says false; and the first command that does put another's change back changes the census with it.

| Effect | Means |
|---|---|
| `Reads` | it changes nothing |
| `Writes` | it makes or changes something, and destroys nothing: what it takes away, a later command can add again |
| `Destroys` | it takes away something that no later command can add again |

The effect is a field of the entry, so no command is listed without one. It is said of the worst that the command can do: a command that most often reads and sometimes writes is one that writes.

A command that destroys shows first what it would do, and acts only when its caller says so: [`look-before-you-act.md`](../../../patterns/look-before-you-act.md).

**It also says whether it reaches outside the program's own, who meets it first, and one to three examples,** so that a caller knows what a run may touch beyond the program, the tree can be told lowest level first, and an agent copies a line that runs. A level is that of the program's levels where its first reader stands, and `wire::Level`, in [`level.rs`](../../../../crates/wire/src/tree/level.rs), names the reader of each. A command needs nothing of a higher level than its own: no answer of it names one, to run next or in its fix. An example is the words after the program's name, as a caller types them; each is a line of its own command that the program takes.

Held by CLI-003: by the type `Command`, for each declaration that is there; by the census, for examples that are one to three and that each run their command and are taken, and, in `each_command_needs_nothing_above_its_level_and_reaches_outside_only_as_it_says` with its plant `a_planted_declaration_is_refused`, for a command that its examples or its words show reaching outside and that declares that it does not, and for an answer of them that names a command of a higher level; for whether it can be undone, by the census, in `each_command_that_reads_declares_that_it_can_be_undone`, for a command that reads, and in `what_a_command_writes_cannot_be_undone`, for one that writes or destroys, with their plant `a_planted_undoing_is_refused`; and by review, for an effect, and for a reach and a level past what those lines show.

## The program lists its groups

**The program run with no word lists its groups (of commands) and the commands that stand beside them, and a group run alone, as `firstorder card`, lists its commands, each one entry, read from the list,** so that an agent that has never seen the program finds a command in a few calls, and meets nothing of a higher level before a lower one.

- **A group is read from the commands' words,** and is no entry of the list: the commands whose words open with one word and go on with another. A command of one word stands beside the groups. No command's words hold a flag: the census refuses one, in `no_command_has_a_flag_among_its_words`.
- **A listing shows whole levels, the lowest first:** the lowest level always, and each level above it, whole, while the listing holds `wire::Listing::MOST` entries at most. `more` counts what it leaves out, and `--detail full` lists every one.
- **A new command owes its group nothing but its words:** they open with its group's word, or they are one word. Its level keeps the lowest level of its group, and of the program's listing, within `Listing::MOST` entries: a level that passes them is listed whole and refused by the census.

**`describe` with a command's words says that command whole, and `--help` after them is the same line,** from the entry and its form, so a new command writes no help of its own. `--help` is read before a command's form refuses anything, and runs nothing; and after a flag that takes a value it is that value. With no command's words, or a group's, it answers the listing, before the listing's form refuses anything. Held by the census, in `each_commands_help_is_what_describe_says_of_it`; and by the tests of `describe` and of `--help`.

**`search` lists the commands that fit an intent, the best first,** by the words of each entry and its sentence, so a sentence says what its caller would call the act. Its ranking, in [`search.rs`](../../../../crates/cli/cli/src/answers/search.rs), gives `closest` too, and it offers none of what it finds to run next. Held by the census, in `each_command_is_found_first_by_its_words`, with the plant `a_planted_search_is_refused`; and by the tests of `search`.

The listing is [`listing.rs`](../../../../crates/cli/cli/src/answers/listing.rs), and its shape `Listing`, in `crates/wire`. Held by the census: `each_listing_lists_whole_levels_lowest_first_in_twelve` and `each_command_is_listed`, with the plants `a_planted_listing_is_refused` and `a_command_that_no_listing_lists_is_refused`; and by CLI-004.

## The census holds every command

A census is a test that reads every member of one list, and holds each to what every member owes. The census of commands is [`crates/cli/cli/tests/cli/census.rs`](../../../../crates/cli/cli/tests/cli/census.rs). A command is held by it from the change that lists it, and needs no line there.

It runs each command of the list by its words alone, by each of its examples, and then with a word that the command does not take, and then a word that is no command. What it holds of a command is said there and in the files of the folder `census/` beside it, by the tests, and by the functions that they call, which return a sentence for each rule that is broken. What a command's `given` must name of its form is held beside the list, in `src/commands/tests.rs`, since only the crate reads a form.

**A rule that every command owes enters the census, with a planted answer that breaks it,** so that the rule holds for each command that is listed after it, and the census is seen to refuse what breaks it. `a_planted_answer_is_refused` plants one fault at a time, and holds that each is refused for its own fault alone: [`planted-faults.md`](../../writing-tests/references/planted-faults.md) of `writing-tests`.

A rule that only one command owes is a test of that command, in a file beside the census.

Held by the tests of the census's own files, and by those of `src/commands/tests.rs` for what a `given` names, with their plants, for the rules that the census has. That a rule enters with its planted answer is held by review.

## A list answers in a page

**A command that lists things answers in a page, `wire::Page`: the first of them, how many that is, how many there are, whether the list was cut, and where the next page begins,** so that an agent that is given ten things of a hundred knows it, and knows how to see the rest. What was published before the page keeps the shape of its own that it answers in: `org list`, `Organisations`; and `search`, the program with no word and a group (of commands) alone, `Listing`, which says how many `more` there are.

- **Every page holds `items`, `count`, `total` and `truncated`:** what it lists, in the list's own order; how many it lists; how many there are in all; and whether more stand after its last. `Page::of` makes the first page of a list that is whole in memory and takes no `after`, `Page::within` a page of one that takes it, `Page::following` a page of one that its store cuts, and nothing else makes one, so that the four never disagree. A thing that has no total does not answer in a page: it answers in a shape of its own, which holds its end and the place to read on from, as `feed` does in `FeedPage`. The endpoint of the feed takes no limit, so the limit of `feed` is its leaf's own, `FeedPage::MOST` at the most, until the endpoint takes one.
- **`--limit` says how many a page lists at the most:** a whole number from 1 to 100, and 100 where it is left out, which is the most that any page lists, `Page::MOST`. Any other value is a wrong line, `usage`. [`limit.rs`](../../../../crates/cli/cli/src/words/limit.rs) declares and reads the flag, for `feed` too, whose `FeedPage::MOST` the build holds to the same number.
- **`guidance` is one sentence, and is there only where the page was cut or is empty.** Of a cut page it says how to see the rest: `` `--limit 73` lists all 73. ``, for a list of a hundred things at the most that takes no `after`; and for one that takes it, that more stand, since the page's own `after` says how the next is asked. Of an empty page it says what was read, so that nothing found is never taken for nothing looked at.
- **What to run next stays in `next_actions`:** a cut page offers its line again, by `Command::again`, with what lists the rest: the limit that lists them all, for a list that is never of more than a hundred things, or its `after`, as `--after`; and `guidance` holds no command that is only there.
- **A list that may hold more than a hundred things says in the page's `after` where the next begins,** since no `--limit` reaches past the hundredth: its endpoint reads it as `after`, as that of the cards does, and its command as `--after`. It is absent from the last page, so that a caller who reads on until it is absent has read the list.

Exemplars, each in its leaf's file: `PERMISSION_LIST`, in [`permission.rs`](../../../../crates/cli/cli/src/permission.rs), of a list that is whole in memory; and `CARD_LIST`, in [`list.rs`](../../../../crates/cli/cli/src/card/listing/list.rs), of one that its store cuts, whose answer holds what it counts beside the page.

Held by `a_page_lists_as_many_as_it_is_asked_for_and_a_hundred_at_the_most`, `an_empty_page_says_its_sentence` and `the_schema_of_a_page_asks_for_all_but_its_sentence`, in [`page.rs`](../../../../crates/wire/tests/wire/list/page.rs), for the page, and by `a_page_that_begins_later_counts_the_whole_list`, `a_page_of_a_list_that_its_store_cut_says_the_total_that_it_is_given` and `a_page_ends_before_its_bytes_pass_the_most_and_lists_one_at_the_least`, there too, for one that takes an `after`; by `a_cut_list_holds_its_limit_and_says_how_to_see_the_rest` and `a_limit_is_a_whole_number_from_1_to_100`, in [`permission.rs`](../../../../crates/cli/cli/tests/cli/permission.rs), and `a_line_asks_for_what_it_narrows_the_list_by_and_offers_the_next_page`, in [`cards/list.rs`](../../../../crates/cli/cli/tests/cli/cards/list.rs), for the exemplars; by the census, for a next action that the program takes; and by review, for a list that answers in another shape, and for what a sentence says.

## Adding a command

1. **Name it in words that are stated.** A command's name is a word of the command line, and a field of its result a word of the published shapes: each is stated in its part's hub, [`crates/cli/cli/src/AGENTS.md`](../../../../crates/cli/cli/src/AGENTS.md) for the first and [`crates/wire/AGENTS.md`](../../../../crates/wire/AGENTS.md), or its module's, for the second, in this change, before the code says it. A word that a context owns keeps the sense of that context's page: [`a-word.md`](../../writing-the-specification/references/a-word.md) of `writing-the-specification`.
2. **Give its result a type,** in `crates/wire`: [`the-answer.md`](the-answer.md#the-result-is-a-type-of-the-published-language).
3. **List it:** one entry, where [the list's section](#one-list-of-commands) says, with its words, its sentence, what it declares that it does, what it takes and its leaf; and its name in `COMMANDS`.
4. **Answer it in its leaf's file, from what its form read:** the program reads the line by the entry's form before the leaf runs, and refuses a line that the form does not take, so the leaf reads its words by place and its flags' values from `Given` and writes no usage refusal; where it finds none of a flag that its form requires, it answers `misread` of it, the program's own, and of a value that does not read, `misread` of what `Choice::unread` or `Written::unread` gives. A command that takes nothing has the form `Form::NOTHING`. Return an envelope, with the result and what can be run next, or a refusal that is whole: [`refusals-and-exits.md`](refusals-and-exits.md). The envelope names the command by its line, `Command::line`, which opens every line that it offers to run next, and a refusal offers `describe` by the one `describe()`, in `describe.rs`, after the line run again where `offered` says that may mend it, or after `card show` where `called`, in `card.rs`, says that a server's refusal sends its caller to the card, or after `org list` where `org create` is refused `answer_lost`, by `Refused::offering`, but for a policy's problems, which `policy check` and `org create` answer with `policy check` of its folder alone, the line that says each problem, by the one `policy::refused`; a part's refusal is made by the makers of `Refused` and answered by `Refused::envelope`, and the client's by the makers of `Stop`. A leaf that sends one command to one card gives it to `Sending::sent`, in [`card.rs`](../../../../crates/cli/cli/src/card.rs), which reads the card, the first word by place, `--key` and `--expect`, sends it, prints it and offers its line again; a leaf that reads by a call of the server, and names no one card, ends by the one `ended`, in `answers.rs`; any other leaf prints what `Command::args` gives of its line, and offers, to run it again, what `Command::again` writes. A flag that holds a card's words or a secret is declared `.withheld()`, and a word by place that does takes `Values::Withheld`, so that neither of the two says it back. A flag whose value is held to how it is written, as an id that is a UUID or a slug, or a revision, is made by `Flag::written`, so that `describe` says it and the form refuses any other as a wrong line, `usage`, with where to find one where the form says that, in `Written::found`, and never says it back; `--expect` is the one `EXPECTED`, `--limit` is the one `LIMIT`, read by `limit_of`, `--after` of a list in the log's order is the one `AFTER`, read by `after_of`, a flag that names a comment on the card is made by `naming_a_comment` and read by `comment_of`, `--ask` is the one `NAMING_AN_ASK`, read by `ask_of`, `--tag` of `card tag` and of `card untag` is the one `NAMING_A_TAG`, read by `tag_of`, and that of `card list` is written as the same `TAG`, with where to find one; and any other id that is a UUID is written as `an_id` says and read by `id_of`, that of `--owner` as the one `OWNER`; an id that is a name, as a board's, is any text. `--to`, whom words are for, is the one `ADDRESSED`, read by `addressee`, and `private` reads `--private` beside it. A flag that holds a list of things, as `--options` and `--pieces` do, takes a JSON list of objects, which `objects` reads as its `ListOf` says.
5. **Write the tests of what it alone does:** the exact line that it answers, and each refusal that it gives, as [`writing-tests`](../../writing-tests/SKILL.md) says. The census holds the rest, its examples among it.
6. **Run `cargo xtask gen`, then `pnpm --dir typescript/firstorder run generate` where a contract changed, and then `cargo xtask verify`.**

Exemplars, each in its leaf's file: `ORG_CREATE`, in [`create.rs`](../../../../crates/cli/cli/src/org/create.rs), and `CARD_MOVE`, in [`moves.rs`](../../../../crates/cli/cli/src/card/moves.rs).

**A new command adds its entry, its name in `COMMANDS`, its leaf, the leaf's `mod` line in its parent module, and its word in `## Language` of the hub of `src/`, where the card commands share one entry, and, for a card command with a word by place or a flag whose value may be any text and is not withheld, that name in the list `NO_WORDS` of `src/card/tests.rs`, and changes nothing else in the commands' crate, in `examples/takes.rs` or in the host, but for the line that a new group (of commands), or a new command outside every group, owes the host's test of the program's listing, `the_program_with_no_word_lists_its_groups`:** `run` and `takes` find a line's command in the list and read the words after its own by its form, the program's listing and each group's are read from each entry's `words` and `level`, and `examples/takes.rs` reads the list. A command that needs a part of the host that none needed before adds it to `Program`, to the stand-ins that the crate hands up under its feature `testing` (`src/testing.rs`), whose `program` every test overrides with `..program()`, to the census's `Outside`, in `census/declarations.rs`, where the part reaches outside the program's own, and to the host's `program` in its `main.rs`, which, where the program's environment fills the part, its two callers hand it; and one that makes a new kind of call adds its answer to the census's `Server`, in `census/offers.rs`: those are the other places, and only then.

Held by the test `a_command_is_run_taken_and_told_by_its_entry_alone`, which plants commands in a list of its own, naming none of the program's, and sees the planted one run, taken and told.

## What a command never does

- It never prints, and never ends the process: it returns its answer, and the program's `main` writes it.
- It never answers in a second form: no text beside the line, and no line that is not an envelope.
- It never chooses an exit status: the code gives it.
- It never puts into a message what its caller must read as data: a finer cause of the refusal's code goes in `reason`, by `Refusal::with_reason`, and the rest in `details`, by `Refusal::with_details`, or by `Refusal::with_shape` from a shape of the published language: [`refusals-and-exits.md`](refusals-and-exits.md#a-refusal-is-whole).
- It never offers a next action that the list lacks, or one that needs a guess before it runs.
- It never tries again by itself. It answers once, and `retryable` tells its caller whether the same command may succeed.

Held by OUT-001 and `clippy/exit`, for the first; by the census, for the second and for a next action that the list lacks; by the types of `crates/wire`, for the third; and by review, for the rest.
