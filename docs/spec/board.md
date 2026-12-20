# board

What the work is, and what people decided about it. board is a core context, and the third of [the four](contexts.md#3-the-order) from the top: it may use access.

## Language

Owns:

- **card**: the unit of work: what is asked, where it stands and who may act on it. Two of its facts no event sets yet, so a card's log leaves them empty: its brief, which `brief.given` sets, and the sign-off on its change, which `check.set` sets once a check may be said of the change.
- **title**: a card's name, in one line, above its body.
- **number (of a card)**: a card's number on its board, from 1, which its key is written with. A command takes one number for each card that it creates, in order, starting at the number that the store gives it: a create takes one, and a split one for each piece.
- **priority**: how urgent a card is, from 0 to 4: 1 is the most urgent and 4 the least, and 0 says that no one has said, never that a card is the most urgent.
- **reporter (of a card)**: who asked for a card: a person, whatever their role (of a person).
- **create**: to put a new card on a board. A card may grow out of another, which passes its reporter and its place to it.
- **file**: a document attached to a card, with a name, a media type, a size and a digest.
- **accept**: to say yes to a card, after which its work may begin: a person's yes, or the creating of the card where one of its tags' acceptance names its creator, a person or an extension. A move to waiting to start means it. **decline** is an engineer's no, and a move to dropped means it, but for the reporter's move of their card into dropped, their own or a turn's that cites their words, which withdraws it and decides nothing.
- **close**: to end a card, saying how: as one whose work merged, whose work was done to data, that was answered, that is another's duplicate, or that is not planned, which ends it with nothing done. The first three put it in done and the last two in dropped. A move into done or dropped closes it too, saying no how.
- **words**: what a person says in their own words beside a fixed part: of a closing, beside how the card was closed; of an answer, beside the option chosen.
- **split**: to share a card's work out among new cards, its pieces, each with the id that the caller makes for it. Only an open card is split, and its pieces start where it stands.
- **take**: a person's act of holding a card, after which the program stops acting on it; **hand back** gives it back to the program.
- **assignment**: how a card got its engineer, who answers for its work: by the round robin, which picks among the policy's engineers who are present, in the policy's order, by the card's number, and among all of them where none is; as the engineer who moved it; or named by a person. To **reassign** a card is to take it from its engineer and give it to another, by the round robin over the engineers present but them, or to no one where no one else is present.
- **column**: where a card stands on its board, under the name that an install gives it. An install is one running set-up of the program, with its own policy.
- **role (of a column)**: what a column means to the program, whatever an install names it, from a set that may grow: intake, waiting for a yes, waiting to start, working, needs a person, awaiting sign-off, landing, done or dropped.
- **move**: a card's change of column, which the table of whoever makes it allows: an agent's, a person's or the platform's own.
- **grounds (of a move)**: what allowed a move: the platform's code, its `why`, from a set that may grow; a person's words that a turn `cites`; or the mover's own right, which a person's move always has. `why` is said of the platform's moves alone.
- **reason (in words)**: why, in words: of a decline, a reopen, a waive, a withdrawal or an unlink.
- **cite**: to name a person's comment as what allows a turn's act: an acceptance, a waiver or a move. Wherever board judges whose words they are, an owner counts as an engineer, by their role.
- **command (to the board)**: what a caller asks of a card, which the board judges and answers with events or a refusal; a command that makes something carries the new thing's id, which the caller makes, and a command names each thing by the field that its events name it by. The platform's own commands are its acts on a card, which only the platform sends. Access says who the caller is and what its token may send at all; board says what that caller may do to a card, by its sort, as it decides the command. What a build's turn and an investigation's turn may send are the lists of those two built-in kinds of session, held here until access reads the policy's list for each kind; a turn's guards, the agent's table and citations are board's. The **command table**, at the foot of this page, says who may send each command, and the rules that each command keeps of its own.
- **given (facts)**: what a command is decided with beside the card, the command and the caller, which the program reads before board decides it: the card's board, the declared tags, the reporter of the card that a new card grows out of, the number of the first card that the command makes, how many cards each capped tag has brought today, the round robin's engineers, the sort of the cited comment's author, and the file that an `attach` names, as the store holds it. Board reads nothing else, and is given these as `Given`.
- **event**: what happened on a card, one of a set of kinds that may grow, each with fields of its own; each command that the board takes writes one or more.
- **kind (of an entry, an ask or a link)**: which sort a thing is: an entry's kind says what happened, from a set that may grow; an ask's is a plain question, an acceptance, a sign-off or a trial; a link's names what sort of thing it ties the card to. A session's kind is access's.
- **comment**: words on a card, by one author: a remark, a brief, a proof or a workpad.
- **body**: the words of a card or of a comment, as their author wrote them. What an entry of the log holds of an event is its payload, which wire states.
- **reply**: a comment that answers another, which it names as `reply_to`.
- **revision**: which state of a card or a comment, from 1, one more with each change: a card's goes up with each line of the log about it, and a comment's with each writing of it. A brief's revision is its comment's. A revision is never a version, which is a release of the program.
- **addressee**: whom words or an ask are for, never where: everyone on the card, its reporter, its engineer, or the reporters of the cards closed as its duplicates. Words that are **private** are for that person alone.
- **note**: a step that an agent took, put on a card for people to see.
- **text**: the words of a note, or of an option of an ask.
- **tag**: a word on a card. One that the policy declares has a meaning in words and effects; any other is plain information.
- **plain (of a tag)**: a tag that the policy did not declare when it was added, so that it had no effect then, and keeps none.
- **effect (of a tag)**: what a declared tag makes the program do, from a closed set. An effect's meaning belongs to the context that judges it, as hold does to flow.
- **type (of a card)**: what sort of work a card is. A tag gives it.
- **link**: what ties a card to a thing outside it, or to another card: a pull request, a thread, a file, the card that it duplicates. A link's kind is any name; the one that a rule judges is `duplicate`, whose card goes on in its place.
- **target (of a link)**: what a link points at, in one of a set of forms that may grow: another card, by its id, or a thing outside the board, by its address. It is written as its **form**, which says which sort of target it is, and its **locator**, which says where it is: the card's id, or the address.
- **ask**: a question put to a person: a plain question, an acceptance, a sign-off or a trial.
- **question (of an ask)**: what an ask asks, in words.
- **option (of an ask)**: one answer that an ask offers, named by its key. The asker may **recommend** one; the **default** is the option taken when no one answers in time: after a wait of whole seconds (`after_seconds`, the unit in the name), counted from when the ask was **shown**, which is when it reached its addressee.
- **blocking (of an ask)**: whether the card waits on the ask; **reversible**, whether what its answer decides can be undone.
- **need (of an ask)**: what an agent needs of a person, which makes it ask, from a set that may grow: a decision of the product, a fact that only a person has, access that the agent lacks, a way past the program's tools, a person whom a rule asks for, or a confirmation of what it could have found.
- **check**: a named condition on a card, or on all the pull requests of a card taken together, with the stages that it holds up and a state, set by whoever runs it: the actor that first sets it on the card sets its state from then on, and no other. Today an engineer or an owner sets one, as does their laptop's session, a build's turn or the platform; an extension sets none yet, and its own checks arrive with the kit that extensions are written with.
- **url (of a check)**: where to read more of a check, as whoever sets it gives it. **detail (of a check)** is what they say of its state, in words.
- **subject (of a check)**: what a check is said of, from a set that may grow; a check is named by its subject and its name, and has no other id.
- **state (of a check)**: where a check stands: pending, passed, failed (the agent looks), rejected (a person looks), waived, or not needed.
- **waive**: to let a check go, with a reason. A waiver is the command `waive`'s alone: `check` never sets the state waived. Board knows three checks by their names, `ci`, `signoff` and `approval`, because they are landing's and a person's to settle, never an agent's: no agent sets them, in any state, and no one waives them or says that they are not needed.
- **stage**: what a check holds up: the first build, handing in the brief, the move into landing, every merge, or closing the card. Stage is said of a check alone.
- **holder**: who may act on a card: the program, a person, or no one.
- **log**: the record of what happened, in the order it happened: the truth of it.
- **feed**: the log as a reader outside follows it, in order, from the place that the reader names.
- **follower**: a reader of the feed that keeps its own place in it.
- **inbox**: what arrived from outside, stored as it came until the program has taken it.
- **policy**: an install's rules as data: its boards, people, tags, kinds of session, repositories and limits.
- **prefix (of a board)**: the capitals that open the keys of a board's cards.
- **hidden (of a board)**: left out of the lists that show every board. A board is shown unless its policy says otherwise.
- **gated (of a type)**: what a board says of a type whose cards wait for a person's yes before their work begins. A tag that gives the type may say otherwise. A type that does not wait is **ungated**.
- **untyped (of a card)**: a card of no type, or of one that its board does not know, which is neither gated nor ungated: only the rows of the agent's table that are for all cards open a move to it.
- **reopen window**: how many whole days after its close a card may be taken back into work.
- **group (of tags)**: tags of which a card carries one at most.
- **setter**: who may set a thing. A declared tag's setters, which the policy declares, are the turns of a kind of session or one actor, who add the tag or remove it besides an engineer. A check's setter is the actor that first set it on the card, who runs it and alone sets its state after; another lets it go by `waive`, where it may.
- **route (of a tag)**: the effect that sends the cards that a tag brings to its lead, and its **cap**: how many cards the tag may bring a day.
- **lead (of a tag's route)**: the person whom the cards that a tag brings go to. A person who stays quiet on a card that waits on them is reminded in three steps, each after the working days that its key of `people.toml` counts: `remind_after_working_days` reminds them, `lead_after_working_days` tells the lead of the route that brought the card, and `someone_else_after_working_days` asks another person. Access's owner is a role, never a lead.
- **creator (of a card)**: the actor that created a card, who may differ from its reporter: an extension or the platform creates cards that people asked for.
- **acceptance (of a tag)**: the effect that says who may accept a card that carries the tag: an engineer or an owner, as anywhere board judges a role, since whom the ask for a yes is put to is not board's to judge; its creator, where the creator is one of the tag's actors; or no one, until the card is handed over.
- **requirement (of a tag)**: the effect that holds a stage until a check of the card passes, or a status that landing reads.

Reads from below: from access, actor, caller, role (of a person) with its values, owner among them, token, sign-in and kind (of session), and its answer to who the caller is and what its token may send. Each keeps access's sense, and reaches board in the published language.

Translates at: no place of its own. An outside place's words become commands of the published language in its connector, before they reach board.

Never says: kind, for what a tag gives a card, which is its type; filing, for creating a card; ledger, for the log; lane.

## Laws

A law is a statement of this page that code keeps and a named test holds. It enters the page in the change that brings both.

1. A command to a card that the log does not hold is refused `no_card`, before any other reason, whoever sends it; a create, which makes a card, is the one command sent to no card. Of a command to a card that the log holds, a turn acts on its own card alone: one to any other card is refused `not_yours`, before any other reason, and on its own card it is refused `not_live` once its attempt has ended, then `taken` while a person holds the card, before any other reason. A turn's create is held to its live attempt alone: `not_live` once it has ended. Held by `an_ended_attempt_is_refused_first_and_a_held_card_next`, in [`moves.rs`](../../crates/contexts/board/domain/tests/domain/moves.rs), and `a_turn_acts_on_its_own_card_alone_and_in_law_1s_order` and `a_command_to_no_card_and_a_turns_create_meet_their_own_guards`, in [`guards.rs`](../../crates/contexts/board/domain/tests/domain/guards.rs).
2. An agent may make the moves of the table below, each for the cards of its gate and on its condition, and no other: a move that no row opens is refused, in this order, as `person_signoff` from awaiting sign-off into landing; as `person_column` into intake, waiting for a yes or dropped; as `person_acceptance` into waiting to start; as `platform_column` into awaiting sign-off or done; as `before_acceptance` from a role that waits for a yes into accepted work; and else as `no_such_move`. Held by `each_row_of_the_agents_table_opens_its_move_to_a_turn`, `a_rows_condition_that_does_not_hold_refuses_its_move` and `every_move_of_an_agent_is_judged_as_the_golden_file_says`, in [`moves.rs`](../../crates/contexts/board/domain/tests/domain/moves.rs).
3. Cited words let a turn move a card that waits for a yes into waiting to start where they are an engineer's or an owner's, by the author's role whether or not the round robin lists them, and into dropped where they are its reporter's; a citation is refused, in this order, as `not_citable`, `not_on_card`, `not_a_person`, `before_brief`, then `not_an_engineer` or `not_the_reporter`. One judgement of a yes holds for a move and for `accept` alike, and a laptop's session never accepts, declines or waives, citing or not: `person_only`. A person acts by their own right: a comment that they cite must stand on the card, else `not_on_card`, and is never written as the grounds or the citation of their act. A reporter's move of their card into dropped is their withdrawal, never a no, whoever brings it: their own move, or a turn's that cites their words, and the platform's whose why is `withdrawn` records one. It writes `card.moved` alone, on their own grounds, on the cited words or on that why, and folds into no decline, while their `decline` is refused `not_yours`. A decline is an engineer's no, which no turn brings: its `decline` is refused `person_only`, citing or not, and its move into dropped that cites an engineer's words `not_the_reporter`. Held by `cited_words_allow_a_turn_to_accept_or_drop_a_card_that_waits_for_a_yes`, in [`moves.rs`](../../crates/contexts/board/domain/tests/domain/moves.rs), `a_citation_is_refused_in_its_own_order`, in [`citations.rs`](../../crates/contexts/board/domain/tests/domain/citations.rs), `one_yes_is_judged_alike_by_a_move_and_by_accept`, `a_turn_never_declines_and_its_move_on_the_reporters_words_withdraws` and `a_persons_citation_must_stand_on_the_card_and_their_grounds_are_their_own`, in [`yes.rs`](../../crates/contexts/board/domain/tests/domain/yes.rs), and `a_reporters_drop_of_their_own_card_is_a_withdrawal_and_no_decline`, in [`acts.rs`](../../crates/contexts/board/domain/tests/domain/acts.rs).
4. An engineer moves a card anywhere, and a reporter only drops their own. A move is judged as the act that it means, so a laptop's move that would accept or decline is refused `person_only`. A move writes `card.moved`, and `card.assigned` beside it where law 6 gives the card an engineer, but never its act's own event, no `card.accepted`, `card.declined` or `card.closed`: the fold reads the act from the move. Held by `an_engineer_moves_a_card_anywhere_and_a_reporter_only_drops_their_own`, in [`moves.rs`](../../crates/contexts/board/domain/tests/domain/moves.rs), and `a_drag_writes_its_move_and_any_assignment_and_is_judged_as_its_act`, in [`acts.rs`](../../crates/contexts/board/domain/tests/domain/acts.rs).
5. The platform moves a card for one of its codes, each named by a row of its table, and moves a card that a person holds only when a pull request opens or the last one merges. Held by `the_platforms_table_names_each_code_and_moves_a_held_card_only_by_its_pulls`, in [`moves.rs`](../../crates/contexts/board/domain/tests/domain/moves.rs).
6. A card entering waiting for a yes, needs a person or awaiting sign-off, or one that waits for no yes as it is created or begun, is given an engineer by the round robin, unless it has one; a person who moves it from intake into waiting to start is given it, where they are an engineer; a card reassigned from its engineer goes to another engineer who is present, or to no one. Held by `the_round_robin_picks_by_number_among_those_present`, `a_card_is_given_an_engineer_as_it_enters_a_role_that_waits_on_one` and `a_reassigned_card_goes_to_another_who_is_present`, in [`round_robin.rs`](../../crates/contexts/board/domain/tests/domain/round_robin.rs).
7. A create writes the card in intake, then each of its tags, then its acceptance where one of its tags lets its creator accept; a tag past its cap for the day is refused `over_cap`, and a second tag of a group `tag_conflict`, whether the card carries the first or the create names both; a creator who is not among the tag's actors writes no acceptance, and an ended turn creates no card. Held by `creating_a_card_writes_it_its_tags_and_a_creators_acceptance` and `a_tags_cap_and_its_group_refuse_what_would_pass_them`, in [`commands.rs`](../../crates/contexts/board/domain/tests/domain/commands.rs), and `a_create_judges_its_tags_as_a_whole_and_its_creator_by_the_tags_actors`, in [`creating.rs`](../../crates/contexts/board/domain/tests/domain/creating.rs).
8. A close puts the card in done or dropped as its `how` says, and a close as a duplicate needs a link of the kind `duplicate`. Held by `closing_puts_the_card_in_the_role_that_its_how_names`, in [`commands.rs`](../../crates/contexts/board/domain/tests/domain/commands.rs).
9. A reopen takes a card that was done back to working, and one that was dropped back to intake, where its decision is unset again. Held by `a_reopen_takes_a_done_card_back_to_working_and_a_dropped_one_back_to_intake`, in [`commands.rs`](../../crates/contexts/board/domain/tests/domain/commands.rs).
10. A command that makes a thing under an id already on the card, a comment, a tag, a link, an ask, a file or a piece, is refused `duplicate`, and writes nothing; so is a split that names the card itself, or one piece twice. Held by `a_turn_acts_while_it_runs_and_an_id_on_the_card_is_written_once`, in [`commands.rs`](../../crates/contexts/board/domain/tests/domain/commands.rs), and `each_id_that_a_command_makes_is_written_once`, in [`ids.rs`](../../crates/contexts/board/domain/tests/domain/ids.rs).
11. Folding a card's lines as its commands are decided, and replaying them from no card once they are written as JSON and read back, give the same card, whose revision counts its lines, for logs that between them write each of the 26 kinds of entry. This holds that a line folds after the store as it did when it was decided, since the lines folded as decided never pass through JSON, and only the replayed ones do; what each kind folds into is law 13's. Held by `replaying_the_written_log_gives_the_card_that_folding_it_as_decided_gave` and `the_propertys_logs_write_every_kind_of_entry`, in [`replay.rs`](../../crates/contexts/board/domain/tests/domain/replay.rs).
12. One guard judges a check's state for `check` and `waive` alike: `ci`, `signoff` or `approval` waived or said not needed is refused `never_waivable`, and set by an agent, in any state, `person_only`; `check` that would waive is refused `usage`; and `check` of a check that another actor first set, in any state, `not_yours`, while a waiver is judged by its own rules. Held by `one_guard_judges_a_checks_state_and_its_waiver_for_every_sort_of_caller`, in [`checks.rs`](../../crates/contexts/board/domain/tests/domain/checks.rs).
13. A line about a card folds by its kind. `card.created` makes the card at revision 1, its creator the line's actor, and each line after it counts one more revision. A move puts the card in its role, closes it in done or dropped and opens it elsewhere, and, out of a role that waits for a yes where nothing was decided, accepts it into waiting to start or declines it into dropped, unless the move is the reporter's withdrawal, which decides nothing: their own move, a turn's that cites their words, or the platform's whose why is `withdrawn`. A close puts it in the role that its how names, and a reopen as law 9 says. `card.taken` gives the card to the line's actor; a comment's author and an ask's asker are the line's actor; a check's setter is the actor that first set it; an ask is shown when it first reaches its addressee. `note.added` changes nothing but the revision, and a line about no card folds into nothing. Every other kind sets or removes what it names. Held by the tests of [`folds.rs`](../../crates/contexts/board/domain/tests/domain/folds.rs), at least one for each kind, each against a card written by hand.
14. A split is made of an open card alone, else `no_such_move`, and its pieces are new cards in its role, with its board, type, priority, reporter, engineer and holder, each taking one number in their order, starting at the number that the store gives the split. Held by `a_split_makes_numbered_pieces_of_an_open_card_alone`, in [`creating.rs`](../../crates/contexts/board/domain/tests/domain/creating.rs).
15. Each command is sent by the callers that its row of the command table names, and by no other: law 1's guards come first, and any other caller is refused `person_only` or `not_yours`. Held by `the_command_table_gives_each_command_to_its_callers`, which sends each of the 26 commands from each sort of caller, `an_ask_for_the_reporters_of_duplicates_is_an_engineers_to_answer` and `an_engineers_laptop_withdraws_another_engineers_ask`, in [`table.rs`](../../crates/contexts/board/domain/tests/domain/table.rs).
16. One judgement of a yes holds for every caller, by a move into waiting to start or by `accept`: a tag whose acceptance is no one's refuses the card's acceptance, as `not_yours`, until a person holds the card, and so never lifts for a turn; it refuses no decline. A tag that gives a card its type decides whether it waits for a yes where the tag says so, else the board's word for the type does, and a card of no type that its board knows is untyped. Held by `a_tag_that_says_no_one_accepts_refuses_every_yes_until_a_person_holds_the_card`, in [`yes.rs`](../../crates/contexts/board/domain/tests/domain/yes.rs), and `a_tags_word_on_its_type_decides_a_cards_gate`, in [`acts.rs`](../../crates/contexts/board/domain/tests/domain/acts.rs).

The agent's table, of law 2. A gated card is one whose type waits for a yes, and an ungated one one whose type does not; an untyped card meets only the rows for all:

| From | Into | For | On the condition |
|---|---|---|---|
| intake | waiting for a yes | gated | it has a brief, else `no_brief` |
| intake | working | ungated | |
| waiting to start | working | all | |
| working | needs a person | all | |
| needs a person | working | all | |
| awaiting sign-off | working | all | |
| working | landing | gated | no sign-off stands open on its change, else `person_signoff` |
| landing | working | all | |
| done | working | all | it closed within the reopen window, else `reopen_window` |
| working | done | ungated | |
| needs a person | done | ungated | |

The command table, of law 15. A person sends a command from a page, the command line or a connector, and counts as an engineer where they are an engineer or an owner, else as a reporter; their laptop's session has their rights, but where the table says so. A turn is a build's or an investigation's. A command that names a thing on the card, or an option of an ask, is refused where the card holds no such thing, and one that gives words, a title or a reason refuses them empty.

| Command | Sent by | Its own rules |
|---|---|---|
| `create` | anyone but a build's turn | its tags are judged as `tag` judges them, and law 7; only an engineer, or their laptop, takes a card as they create it |
| `edit` | an engineer, or their laptop | an edit that changes nothing is refused `duplicate` |
| `move` | a person, their laptop, or a turn | the person's table of law 4, the agent's of law 2, and law 3 for a citation |
| `accept` | an engineer, or a turn that cites an engineer's words; never a laptop | law 3; only while the card waits for a yes |
| `decline` | an engineer; never a laptop or a turn | law 3; only while the card waits for a yes; with a reason |
| `close` | an engineer, or their laptop | law 8 |
| `reopen` | an engineer, or their laptop | only a closed card, with a reason; law 9 |
| `split` | an engineer, their laptop, or a build's turn | law 14 |
| `take` | an engineer, or their laptop | refused `not_yours` while another person holds the card, and `duplicate` while the caller does |
| `hand-back` | an engineer, or their laptop | while a person holds the card, whoever they are |
| `assign` | an engineer, or their laptop | to one of the policy's engineers, else `not_an_engineer` |
| `comment` | every caller | a reply answers a comment on the card, else `no_comment` |
| `edit-comment`, `withdraw-comment` | the comment's author alone | an edit that changes nothing, or a comment withdrawn already, is refused `duplicate` |
| `note` | an engineer's laptop, or a turn | |
| `tag`, `untag` | an engineer, their laptop, or a turn; a declared tag, an engineer, their laptop, or one of its setters | a second tag of a group is refused `tag_conflict`; an untag needs the tag on the card, else `no_tag` |
| `link`, `unlink` | an engineer, their laptop, or a turn | an unlink gives a reason |
| `attach` | a person, their laptop, or a turn | the store holds the file |
| `ask` | an engineer, their laptop, or a turn | it recommends and defaults only to an option that it offers, else `bad_ref`; a reversible or blocking that it leaves unsaid reads as false |
| `answer` | a person alone: an engineer; or another whom the ask is for, where it is for everyone on the card, for its reporter or for its engineer; an ask for the reporters of the card's duplicates, an engineer alone | an option that the ask offers, or words, or both, else `empty_words` |
| `withdraw-ask` | whoever asked, or an engineer, or their laptop | with a reason |
| `confirm-shown` | a connector, or the platform | once: a second is refused `duplicate` |
| `check` | an engineer, their laptop, a build's turn, or the platform; once a check is on the card, the actor that first set it alone | law 12 |
| `waive` | an engineer, or a build's turn that cites an engineer's words | law 12, with a reason |
| the platform's own | the platform alone | law 5 |
