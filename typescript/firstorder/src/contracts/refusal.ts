// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/refusal.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

/**
 * One failure. Its class and whether to retry follow from its code, and are never said apart from it.
 */
export interface Refusal {
  code: Code;
  /**
   * The class of the code. Absent from the refusal of an older program.
   */
  class?: Class;
  /**
   * What went wrong, in a sentence.
   */
  message: string;
  /**
   * Whether the same command, run again unchanged, may succeed.
   */
  retryable: boolean;
  /**
   * The finer cause, where `code` groups several.
   */
  reason?: string;
  /**
   * The facts of the failure, so that a caller need not read them out of the message.
   */
  details?: {
    [k: string]: unknown;
  };
}

/**
 * What kind of failure it was. A caller branches on it, and never on the message. A reader that meets a code that it does not know acts on the refusal's class. Known values: `no_card`: No card has this id, key or alias. `no_comment`: The card has no comment with this id. `no_ask`: The card has no ask with this id. `no_link`: The card has no link with this id. `no_check`: The card has no check of this name. `no_tag`: The card carries no tag of this id. `no_organisation`: The address names no organisation of the caller's: it is another's, none has that id, or the text is no organisation's id. Which it was is never said. Or a command that works on the database itself names one that the database does not keep, or keeps as removed. `no_pool`: The address names no pool that its organisation has: it is another's, none has that id, or the text is no id; or the request's token is of another pool of the organisation. Which it was is never said. `no_turn`: The address is of another turn than the one whose attempt the request's token is of, or writes that turn's card or its number in another text than the attempt's claim gives. Which it was is never said. `no_object`: The address names no object of its collection that the caller may see: none has that id, it is hidden, or the text is no id. Which it was is never said. `tag_conflict`: The tag cannot stand beside a tag that the card already has. `held`: A hold on the card stops what was asked. `already_settled`: The ask is settled already: answered, withdrawn or defaulted. Where an investigation's turn hands over while no consult stands on its card, `reason` says so: `no_consult_stands`. `already_paused`: Whoever asks the pause paused it already, themselves or by an agent of theirs, so it writes nothing; `details` says since when, `since`, by whom, `by`, and why, `reason`, where that pause said it. `not_paused`: It is not paused, so there is nothing to resume. `duplicate`: What the command would add is on the card already. Where a build's turn asks a question while one of its card's stands, `reason` says so: `consult_stands`. `over_cap`: A limit of the policy is reached. `not_live`: The agent that asked no longer works on the card. Where a turn host asked, for the attempt that it runs, `reason` says why: `gone`, `stopped` or `lapsed`. `taken`: A person took the card over, and no agent acts on it. `no_brief`: The move needs a brief, and the card has none. `person_signoff`: The card's work waits for a sign-off, which only a person gives. `reopen_window`: The card closed too long ago to be taken back into work. `person_column`: A person moves a card into that role, never an agent. `person_acceptance`: A person moves a card into waiting to start, never an agent: out of a role that waits for a yes, that move accepts it. `platform_column`: The platform moves a card into that role, never an agent. `before_acceptance`: The card lacks the yes that what was asked waits for: it stands in a role that waits for one, or its type waits for one and nobody has said it. `no_such_move`: Nothing opens what was asked of the card as it stands. `stale`: The card is not at the revision that the command expected: a line was written on it since the caller read it. Read the card again, and send what is still wanted under a new key. Or the object is not at the etag that a write sent: it changed, or is gone, since the caller read it. Read it again, and write what is still wanted under its etag. Or a plan was not written against its project's newest revision: read that revision, and hand the plan in again written against it. `key_reused`: The key was given before with another command, and a key names one command: send this one under a new key. `newer_card`: A newer program wrote something that this one does not know: a line of the card, which this program then neither shows nor decides anything on; the sort of the ask that is answered; or the kind of the turn that asks. `address_taken`: The address to listen on is held by another program. `database_down`: The database that the program runs itself, where none is named, is not up; `reason` says why: `root`, `no_build`, `bad_archive`, `folder`, `socket_folder`, `another_major`, `in_use`, `not_run` or `ended`. `replaced`: Another runner (of a pool) registered for the pool in the place of the one that was refused, which is not the pool's active one any more and calls no more. Where that was no roll-out, the pool is installed twice, or another runner of it runs. `already_exists`: A write would make an object whose id another object holds already. `answer_lost`: What was asked was sent, and its answer was lost: it may have been done and kept, with the secret that it made, or nothing was kept, and which it was is not known. Where it was kept, the same again does not give what was asked: the fix says how to see which it was. `not_signed_in`: The request shows no token of ours that its endpoint takes and the program keeps: none, one that does not read as a token, one of another type than the endpoint takes, or one that the program does not know. Or, at an endpoint that takes the forge's signature in a token's place, it carries none, or one that is not the forge's of the body that arrived. Or a person who signs in from a browser was not signed in: their browser did not come back from the issuer as the one that asked, or what the issuer gave does not say who they are, or there is no such organisation, or it has nobody whom they could be signed in as, or their invitation's code is wrong or missing. Which of these it was is never said: they start again, see that the organisation's id is right, and, if it goes on, ask an admin of it. Or the code that a page shows at `up` signs nobody in, and the message says why: it was used already; or it is not the one that `up` said, or its minute is over, which two are told alike; or this `up` said none. Its person stops `up`, runs it again and opens the address that it says. Or the request shows a browser's sign-in that has ended, or never was one, which its message says: its person signs in again. `token_ended`: The token that the request shows has ended. `not_yours`: The card, or what was asked of it, is another's. `person_only`: Only a person may ask this, never an agent. Where it would let a card go on that somebody else paused, took or closed, or the program, `details` says since when, `since`, by whom, `by`, and why, `reason`, where the stop said it. `not_permitted`: No grant or relation gives the caller what was asked, or their credential does not hold it, whoever they are; `details` names the permission, the step that refused and the roles whose holders can grant it. `never_waivable`: No one may waive this check: continuous integration, a sign-off or an approval. `not_an_engineer`: The actor named is no engineer of the policy. `not_an_owner`: The actor named as the card's owner may not own a card on its board. `not_the_reporter`: The cited words are neither the reporter's nor the owner's of the card, and only theirs drop it. Nothing is refused with it any longer, since no command cites a person's words: it is kept because it was published. `managed_elsewhere`: Another manager manages the object, and only it writes the object or hands it over; `details` names it. `reserved_tag`: Commands of its own put the tag on a card and take it off, `pause` and `resume` for `paused`, so no other command names it. `not_citable`: The move takes no citation. Nothing is refused with it any longer, since no command cites a person's words: it is kept because it was published. `not_on_card`: The cited words are not on the card. Nothing is refused with it any longer, since no command cites a person's words: it is kept because it was published. `not_a_person`: The cited words are no person's. Nothing is refused with it any longer, since no command cites a person's words: it is kept because it was published. `before_brief`: The cited words came before the brief that they would answer. Nothing is refused with it any longer, since no command cites a person's words: it is kept because it was published. `empty_words`: The words are empty. `too_long`: The words are longer than the program takes. `bad_ref`: A reference is malformed, or names something of the wrong sort. `bad_request`: The request is one that the program cannot take as it is written, where a command line would have been refused before any request left: a `check` that says `waived`, a `split` with no piece, or, in the order that an endpoint reads a request, a path or a method that no endpoint holds, a part of its path that is no text, a command that the program does not know, a making that does not say `If-None-Match: *`, a query that its endpoint does not read, a body past its endpoint's limit, or a body that is not the command's. Or it holds words of an agent whose words are held, and has no private form to keep them in, as a new card has none. Or a delivery of a forge's carries no id or no name of its event, or an id that is longer than the program keeps. Or it shows two credentials, a token and a browser's sign-in or two tokens; or it is a request by the sign-in of a person's browser, or one by which a page signs its person in or out, that does not say that it comes from a page of the program's own, or a sign-in by an issuer, at a program that is told of none. The message says which, and what to send instead. `holds_nul`: A text of the request's body holds a NUL character, which the program's store keeps in no text. `leak`: A text of a command, or its key, reads as holding a credential, whoever sent it: a token of this program's, or one of the other forms that the program knows. The command is not taken, and nothing of it is written. `details` says where each stands and of which form it is, and never what stands there. `bad_key`: The command is given no key, or one that is not a key: 1 to 255 characters of visible ASCII. `not_a_case`: A line of input is no recorded case: it is no JSON, names no rule, or holds a value that its rule cannot read, or one by reference. `unknown_rule`: A case names a rule that this program does not know. `bad_policy`: The policy does not hold: a file of it is missing, is none of its files or cannot be read as a file of text, or a file holds what its shape or the context that judges it refuses; `details` lists its problems. `drifted`: A card as kept differs from the fold of its lines, so what the store keeps of it is not what its log says; or the chain of a log is broken, so the log is not as it was written. `details` names each such card by its organisation and its id, and each such log by its organisation, the first line where its chain is broken and how, beside the replay's counts. `smoke_failed`: The walk of the card that `smoke` created is not whole. `reason` says why: the step whose line did not come in its time, `created`, `begun`, `claimed`, `started`, `ended` or `closed`; or `other_pool`, where another pool claimed the attempt, `lost`, where the attempt was lost, `ended_otherwise`, where the turn ended and not completed, `spent`, where it spent something, or `interrupted`, where a signal stopped the command. `details` says how far the walk came, and by which line the card was closed. `not_well`: A check that `doctor` made found a fault. `details` holds each check that it made, with what it found, those that found none among them. `plan_shape`: The text does not read as a plan: it holds a key that a plan does not hold, a card's headline or acceptance block among them, a value of the wrong form, or a shape of a brief other than the second; or the plan names one id twice. `details` says where. `plan_without_aim`: The plan says no aim: what will be true when its project is done. `plan_without_proof`: The plan names no criterion: nothing that will be proven, and how. `plan_without_behind`: The plan says nothing of what keeps unfinished work from users. `criterion_unknown`: A piece proves, or a milestone asks for, a criterion that the plan does not hold. `piece_without_proof`: A piece neither proves a criterion nor says when it is done. `piece_needs_unknown`: A piece needs an id that is no piece and no milestone of the plan, nor a piece already cut or a milestone already passed. `piece_cycle`: Pieces and milestones of the plan need one another in a circle, so none of them can be cut. `milestone_follows_unknown`: A milestone follows an id that is no piece of the plan, nor a piece already cut. `signer_unknown`: A milestone's signer is a person, named by their id, who is none of the organisation's. `piece_id_reused`: A piece or a milestone takes an id that an earlier revision of the plan held and a later one dropped. `criterion_number_reused`: A criterion takes a number that an earlier revision of the plan held and a later one dropped. `type_unknown`: A piece's type is none of those that its board takes. `decision_unknown`: A decision of the plan names, or reverses, an ask that its project's card does not hold. `budget_over_ceiling`: The plan's budget is above the ceiling of a budget that is given beside it. `piece_already_cut`: The piece is already cut, and its card's brief speaks for it now: a plan changes it, or a cut would make its card again. `busy`: The command could not be decided this time: the store did not answer, as a lock or a connection was not given in time, or the connection went; or a policy was kept after the command was judged and before it was decided. Or a delivery of a forge's was not taken in within the time that one is held for, whether its store was asked or not; or the body of a request did not arrive whole within the time that one is waited for, and nothing of the request was done. The same command, run again, may succeed, and so may the same delivery, sent again; one sent under a key, and a delivery, is kept once at most. `no_route`: A delivery is the forge's, and the installation of the program's app that it is for is no organisation's that is active, so nothing of it is kept. The same delivery, sent again once an organisation has that installation, may be kept. `invalid`: A write does not hold: a field that it does not know, or a value that does not read; `details` lists its problems, each where it is. `away`: Something that the program needs in order to answer, the database, the server that it calls, the forge that `dev guards` asks, the issuer that people sign in at or the one that vouches for a pool's runner, cannot be reached now or did not answer in time; a refusal names the first two by their host, with its port or its database's name, and never by a user or a password. Or an act was stopped, or its answer was lost, and the same line again ends as was asked, or says that it was done. Where there is a finer cause, `reason` says which: `no_connection`, where nothing took a call of the server; `late`, where no answer to one came in its time; `no_issuer`, where an issuer cannot be asked, or does not answer as one; `no_credentials`, where the cloud gave the program no credentials for its database; `not_fetched`, where the archive of the Postgres that `up` runs was not fetched; `stopped`, where a signal stopped `up` before it served, and the same line again goes on from what it made; `making_lost`, where the making of an organisation with no token was sent and its answer was lost, and the same line again makes it, or finds it there; `invitation_lost`, where a member's invitation was sent and its answer was lost, so the file of its code is removed, and the same line again makes another code; `unread`, where no check of `doctor` found a fault, and one read nothing that the same line may read when it is run again, or where `dev guards` read nothing of any repository, and may then. Of `unread`, `details` says what each check found, or what is told of each repository; where the same line may read nothing more, `doctor` answers the first such check's own refusal, and `dev guards` `usage` or `bug`, with the same `details`. `bug`: The program failed, or what its store keeps does not read, as a line of a log. Where the refusal holds a `reason` or `details`, they say which; else the program's trace says where. `usage`: The command line names no command, or gives one what it does not take: a word, a value that does not read, or an address that cannot be listened on or that its database's server refuses.
 */
export type Code = string;

/**
 * Each value of `Code` that its contract knows.
 */
export const CODE_VALUES = [
  "no_card",
  "no_comment",
  "no_ask",
  "no_link",
  "no_check",
  "no_tag",
  "no_organisation",
  "no_pool",
  "no_turn",
  "no_object",
  "tag_conflict",
  "held",
  "already_settled",
  "already_paused",
  "not_paused",
  "duplicate",
  "over_cap",
  "not_live",
  "taken",
  "no_brief",
  "person_signoff",
  "reopen_window",
  "person_column",
  "person_acceptance",
  "platform_column",
  "before_acceptance",
  "no_such_move",
  "stale",
  "key_reused",
  "newer_card",
  "address_taken",
  "database_down",
  "replaced",
  "already_exists",
  "answer_lost",
  "not_signed_in",
  "token_ended",
  "not_yours",
  "person_only",
  "not_permitted",
  "never_waivable",
  "not_an_engineer",
  "not_an_owner",
  "not_the_reporter",
  "managed_elsewhere",
  "reserved_tag",
  "not_citable",
  "not_on_card",
  "not_a_person",
  "before_brief",
  "empty_words",
  "too_long",
  "bad_ref",
  "bad_request",
  "holds_nul",
  "leak",
  "bad_key",
  "not_a_case",
  "unknown_rule",
  "bad_policy",
  "drifted",
  "smoke_failed",
  "not_well",
  "plan_shape",
  "plan_without_aim",
  "plan_without_proof",
  "plan_without_behind",
  "criterion_unknown",
  "piece_without_proof",
  "piece_needs_unknown",
  "piece_cycle",
  "milestone_follows_unknown",
  "signer_unknown",
  "piece_id_reused",
  "criterion_number_reused",
  "type_unknown",
  "decision_unknown",
  "budget_over_ceiling",
  "piece_already_cut",
  "busy",
  "no_route",
  "invalid",
  "away",
  "bug",
  "usage",
] as const;

/**
 * A value of `Code` that its contract knows.
 */
export type KnownCode = (typeof CODE_VALUES)[number];

/**
 * The class of a refusal: the group of codes that a caller treats alike, from a set that may grow. The exit status, the HTTP status and whether to retry follow from it. A reader that meets a class that it does not know keeps it as it came, as a case of its own, never as a known class: the command line exits 1 for it, as for a bug, and retries only where `retryable` says so. Known values: `not_found`: What was named does not exist. `conflict`: What was asked does not fit what stands now: a card as it stands, a key already given, an address that another program holds, or the same act, which may have been kept already, since its answer was lost. `forbidden`: The caller may not ask this. `unauthenticated`: The caller is not signed in. `invalid`: What was given, or what the command was given to examine, does not hold: it is malformed, or it breaks a rule that it must keep. `transient`: The program cannot answer now, and may later. `bug`: The program failed. `usage`: The command line is wrong, as the program, or a server that the line names, says; run again unchanged, it fails again.
 */
export type Class = string;

/**
 * Each value of `Class` that its contract knows.
 */
export const CLASS_VALUES = [
  "not_found",
  "conflict",
  "forbidden",
  "unauthenticated",
  "invalid",
  "transient",
  "bug",
  "usage",
] as const;

/**
 * A value of `Class` that its contract knows.
 */
export type KnownClass = (typeof CLASS_VALUES)[number];
