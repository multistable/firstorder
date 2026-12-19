# board

What the work is, and what people decided about it. board is a core context, and the third of [the four](contexts.md#3-the-order) from the top: it may use access.

## Language

Owns:

- **card**: the unit of work: what is asked, where it stands and who may act on it.
- **title**: a card's name, in one line, above its body.
- **number (of a card)**: a card's number on its board, from 1, which its key is written with.
- **priority**: how urgent a card is, from 0 to 4: 1 is the most urgent and 4 the least, and 0 says that no one has said, never that a card is the most urgent.
- **reporter (of a card)**: who asked for a card: a person, whatever their role (of a person).
- **create**: to put a new card on a board. A card may grow out of another, which passes its reporter and its place to it.
- **file**: a document attached to a card, with a name, a media type, a size and a digest.
- **accept**: to say yes to a card, after which its work may begin: a person's yes, or the creating of the card where one of its tags' acceptance names its creator, a person or an extension. A move to waiting to start means it. **decline** is a person's no, and a move to dropped means it.
- **close**: to end a card, saying how: as one whose work merged, whose work was done to data, that was answered, that is another's duplicate, or that is not planned, which ends it with nothing done.
- **words**: what a person says in their own words beside a fixed part: of a closing, beside how the card was closed; of an answer, beside the option chosen.
- **split**: to share a card's work out among new cards, its pieces, each with the id that the caller makes for it.
- **take**: a person's act of holding a card, after which the program stops acting on it; **hand back** gives it back to the program.
- **assignment**: how a card got its engineer, who answers for its work: by the round robin over the policy's engineers, as the engineer who moved it, or named by a person.
- **column**: where a card stands on its board, under the name that an install gives it. An install is one running set-up of the program, with its own policy.
- **role (of a column)**: what a column means to the program, whatever an install names it, from a set that may grow: intake, waiting for a yes, waiting to start, working, needs a person, awaiting sign-off, landing, done or dropped.
- **move**: a card's change of column, which the table of whoever makes it allows: an agent's, a person's or the platform's own.
- **grounds (of a move)**: what allowed a move: the platform's code, its `why`, from a set that may grow; a person's words that the mover `cites`; or the mover's own right. `why` is said of the platform's moves alone.
- **reason (in words)**: why, in words: of a decline, a reopen, a waive, a withdrawal or an unlink.
- **cite**: to name a person's comment as what allows an agent's act: an acceptance, a decline, a waiver or a move.
- **command (to the board)**: what a caller asks of a card, which the board judges and answers with events or a refusal; a command that makes something carries the new thing's id, which the caller makes, and a command names each thing by the field that its events name it by. The platform's own commands are its acts on a card, which only the platform sends.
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
- **check**: a named condition on a card, or on all the pull requests of a card taken together, with an owner, a stage and a state.
- **url (of a check)**: where to read more of a check, as its owner gives it. **detail (of a check)** is what its owner says of its state, in words.
- **subject (of a check)**: what a check is said of, from a set that may grow; a check is named by its subject and its name, and has no other id.
- **state (of a check)**: where a check stands: pending, passed, failed (the agent looks), rejected (a person looks), waived, or not needed.
- **waive**: to let a check go, with a reason. No one may waive continuous integration, a sign-off or an approval.
- **stage**: what a check holds up: the first build, handing in the brief, the move into landing, every merge, or closing the card. Stage is said of a check alone.
- **holder**: who may act on a card: the program, a person, or no one.
- **log**: the record of what happened, in the order it happened: the truth of it.
- **feed**: the log as a reader outside follows it, in order, from the place that the reader names.
- **follower**: a reader of the feed that keeps its own place in it.
- **inbox**: what arrived from outside, stored as it came until the program has taken it.
- **policy**: an install's rules as data: its boards, people, tags, kinds of session, repositories and limits.
- **prefix (of a board)**: the capitals that open the keys of a board's cards.
- **hidden (of a board)**: left out of the lists that show every board. A board is shown unless its policy says otherwise.
- **gated (of a type)**: what a board says of a type whose cards wait for a person's yes before their work begins. A tag that gives the type may say otherwise.
- **reopen window**: how many whole days after its close a card may be taken back into work.
- **group (of tags)**: tags of which a card carries one at most.
- **setter (of a tag)**: who besides an engineer may add a declared tag or remove it: the turns of a kind of session, or one actor.
- **route (of a tag)**: the effect that sends the cards that a tag brings to its lead, and its **cap**: how many cards the tag may bring a day.
- **lead (of a tag's route)**: the person whom the cards that a tag brings go to. When a person stays quiet on such a card, the second reminder tells the lead. Access's owner is a role, never a lead.
- **creator (of a card)**: the actor that created a card, who may differ from its reporter: an extension or the platform creates cards that people asked for.
- **acceptance (of a tag)**: the effect that says who may accept a card that carries the tag: its engineer; its creator, where the creator is one of the tag's actors; or no one, until the card is handed over.
- **requirement (of a tag)**: the effect that holds a stage until a check of the card passes, or a status that landing reads.

Reads from below: from access, actor, caller, role (of a person), token, sign-in and kind (of session), and its answer to who may. Each keeps access's sense, and reaches board in the published language.

Translates at: no place of its own. An outside place's words become commands of the published language in its connector, before they reach board.

Never says: kind, for what a tag gives a card, which is its type; filing, for creating a card; ledger, for the log; lane.

## Laws

A law is a statement of this page that code keeps and a named test holds. It enters the page in the change that brings both. This page states none.
