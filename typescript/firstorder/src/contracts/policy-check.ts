// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/policy-check.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

/**
 * What a command answers.
 */
export type Envelope = Answered | Refused;

/**
 * The answer of a command that did what was asked.
 */
export interface Answered {
  /**
   * Always true: the command did what was asked.
   */
  ok: true;
  /**
   * The command that ran.
   */
  command: string;
  /**
   * The arguments that it ran with. Absent where it took none.
   */
  args?: {
    [k: string]: unknown;
  };
  /**
   * What it answers.
   */
  result: Checked;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

/**
 * What `policy check` answers of a policy that holds.
 *
 * Two tags *disagree* when a card may not carry both, as one group's or as two values of one key, which is the word's one sense in this language; `tag_conflict`, of the class `conflict`, is the code of the refusal that reports a disagreement at `create` and at `tag`.
 */
export interface Checked {
  /**
   * The policy's files that were read, in the order in which they are read.
   */
  read: PolicyFile[];
  /**
   * Each open card that `policy check` is given, two of whose tags disagree under the policy, a pair of tags to an entry, in the order of the cards' ids and then of the tags' names; empty where none do. A caller sees it empty today, since `policy check` is given no card.
   */
  disagreeing: Disagreeing[];
}

/**
 * A file of the policy, by its name, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `board.toml`: The boards. `people.toml`: The people, the working week and the reminders. `tags.toml`: The declared tags. `repositories.toml`: The repositories that a change may touch, in their order. It may be absent, and then names none.
 */
export type PolicyFile = string;

/**
 * An open card two of whose tags disagree under the policy, and every key that they disagree over.
 */
export interface Disagreeing {
  /**
   * The card.
   */
  card: CardId;
  /**
   * The two tags, in the order of their names.
   *
   * @minItems 2
   * @maxItems 2
   */
  tags: [TagName, TagName];
  /**
   * Every key that they disagree over, each once, in the order of the keys in `tags.toml`: `group`, `route`, `type`, `accept`, `runner`. Never empty.
   *
   * @minItems 1
   */
  over: [Over, ...Over[]];
}

/**
 * A card's id.
 */
export type CardId = string;

/**
 * A tag's name.
 */
export type TagName = string;

/**
 * A key of `tags.toml` that two tags of one card may disagree over, from a set that may grow: their group, or an effect that takes one value on a card. The cases stand in the order of the keys in the file. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `group`: Both are of one group, and a card carries one tag of a group at most. `route`: Each gives a route, and the two differ: in the lead, or in the cap. `type`: Each gives a type of card, and the two differ: in the type, or in its gate. `accept`: Each says who may accept the card, and the two differ. `runner`: Each says how the card's turns run, and the two differ.
 */
export type Over = string;

/**
 * A command that can be run next.
 */
export interface NextAction {
  /**
   * The command line. It runs as written or, with `params`, once each placeholder is filled.
   */
  command: string;
  /**
   * What running it does, in one sentence.
   */
  description: string;
  /**
   * What each placeholder of the command takes, by its name.
   */
  params?: {
    [k: string]: Param;
  };
}

/**
 * What one placeholder of a command takes.
 */
export interface Param {
  /**
   * The value to give, known from this answer.
   */
  value?: Scalar;
  /**
   * What leaving it out means.
   */
  default?: Scalar;
  /**
   * The only values that it takes.
   */
  enum?: string[];
  /**
   * What it means in the command.
   */
  description?: string;
}

/**
 * A value that is written as one word of a command line.
 */
export type Scalar = number | string;

/**
 * The answer of a command that did not do what was asked.
 */
export interface Refused {
  /**
   * Always false: the command did not do what was asked.
   */
  ok: false;
  /**
   * The command that was asked for, as far as it was understood.
   */
  command: string;
  /**
   * The arguments that it ran with. Absent where it never ran.
   */
  args?: {
    [k: string]: unknown;
  };
  error: Refusal;
  /**
   * What to do about it. It never says the message again.
   */
  fix?: string;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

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
 * What kind of failure it was. A caller branches on it, and never on the message. A reader that meets a code that it does not know acts on the refusal's class. Known values: `no_card`: No card has this id, key or alias. `no_comment`: The card has no comment with this id. `no_ask`: The card has no ask with this id. `no_link`: The card has no link with this id. `no_check`: The card has no check of this name. `no_tag`: The card carries no tag of this name. `tag_conflict`: The tag cannot stand beside a tag that the card already has. `held`: A hold on the card stops what was asked. `already_settled`: The ask is settled already: answered, withdrawn or defaulted. `duplicate`: What the command would add is on the card already. `over_cap`: A limit of the policy is reached. `not_live`: The agent that asked no longer works on the card. `taken`: A person took the card over, and no agent acts on it. `no_brief`: The move needs a brief, and the card has none. `person_signoff`: The card's work waits for a sign-off, which only a person gives. `reopen_window`: The card closed too long ago to be taken back into work. `person_column`: A person moves a card into that role, never an agent. `person_acceptance`: A move to waiting to start accepts the card, which only a person does. `platform_column`: The platform moves a card into that role, never an agent. `before_acceptance`: The card has not passed the gate: it stands in a role that waits for a yes. `no_such_move`: Nothing opens what was asked of the card as it stands. `stale`: The card is not at the revision that the command expected: a line was written on it since the caller read it. Read the card again, and send what is still wanted under a new key. Or the object is not at the etag that a write sent: it changed, or is gone, since the caller read it. Read it again, and write what is still wanted under its etag. Or a plan was not written against its project's newest revision: read that revision, and hand the plan in again written against it. `key_reused`: The key was given before with another command, and a key names one command: send this one under a new key. `newer_card`: The card holds a line that a newer program wrote, of a kind or a shape that this program does not know, so this program neither shows the card nor decides anything on it. `address_taken`: The address to listen on is held by another program. `already_exists`: A write would make an object whose id another object holds already. `not_signed_in`: The request shows no token of ours that the program keeps: none, one that does not read as a token, or one that it does not know. `token_ended`: The token that the request shows has ended. `not_yours`: The card, or what was asked of it, is another's. `person_only`: Only a person may ask this, never an agent. `never_waivable`: No one may waive this check: continuous integration, a sign-off or an approval. `not_an_engineer`: The cited words are not an engineer's, and only an engineer's accept a card. `not_the_reporter`: The cited words are not the reporter's, and only the reporter's drop a card. `managed_elsewhere`: Another manager manages the object, and only it writes the object or hands it over; `details` names it. `not_citable`: The move takes no citation. `not_on_card`: The cited words are not on the card. `not_a_person`: The cited words are no person's. `before_brief`: The cited words came before the brief that they would answer. `empty_words`: The words are empty. `too_long`: The words are longer than the program takes. `bad_ref`: A reference is malformed, or names something of the wrong sort. `bad_request`: The request is one that the program cannot take as it is written, where a command line would have been refused before any request left: a `check` that says `waived`, a `split` with no piece, or, in the order that an endpoint reads a request, a path or a method that no endpoint holds, a command that the program does not know, a body past its endpoint's limit, or a body that is not the command's. The message says which, and what to send instead. `bad_key`: The command is given no key, or one that is not a key: 1 to 255 characters of visible ASCII. `not_a_case`: A line of input is no recorded case: it is no JSON, names no rule, or holds a value that its rule cannot read, or one by reference. `unknown_rule`: A case names a rule that this program does not know. `bad_policy`: The policy does not hold: a file of it is missing, is none of its files or cannot be read as a file of text, or a file holds what its shape or the context that judges it refuses; `details` lists its problems. `drifted`: A card as kept differs from the fold of its lines, so what the store keeps of it is not what its log says; `details` names each such card by its id, beside the replay's counts. `plan_shape`: The text does not read as a plan: it holds a key that a plan does not hold, a card's headline or acceptance block among them, a value of the wrong form, or a shape of a brief other than the second; or the plan names one id twice. `details` says where. `plan_without_aim`: The plan says no aim: what will be true when its project is done. `plan_without_proof`: The plan names no criterion: nothing that will be proven, and how. `plan_without_behind`: The plan says nothing of what keeps unfinished work from users. `criterion_unknown`: A piece proves, or a milestone asks for, a criterion that the plan does not hold. `piece_without_proof`: A piece neither proves a criterion nor says when it is done. `piece_needs_unknown`: A piece needs an id that is no piece and no milestone of the plan, nor a piece already cut or a milestone already passed. `piece_cycle`: Pieces and milestones of the plan need one another in a circle, so none of them can be cut. `milestone_follows_unknown`: A milestone follows an id that is no piece of the plan, nor a piece already cut. `signer_unknown`: A milestone's signer is no person of the organisation, or is the project's owner where the project has none. `piece_id_reused`: A piece or a milestone takes an id that an earlier revision of the plan held and a later one dropped. `type_unknown`: A piece's type is none of those that its board takes. `decision_unknown`: A decision of the plan names, or reverses, an ask that its project's card does not hold. `budget_over_ceiling`: The plan's budget is above the ceiling that the policy sets. `piece_already_cut`: The plan changes a piece that is already cut, whose card's brief speaks for it now. `busy`: The command could not be decided this time: the store did not answer, as a lock or a connection was not given in time, or the connection went; or a policy was kept after the command was judged and before it was decided. The same command, run again, may succeed; one sent under a key is kept once at most. `invalid`: A write does not hold: a field that it does not know, or a value that does not read; `details` lists its problems, each by its path. `away`: Something that the program needs in order to answer, the database or the server that it calls, cannot be reached now or did not answer in time; a refusal names it by its host, with its port or its database's name, and never by a user or a password. `bug`: The program failed, and its trace says where. `usage`: The command line names no command, or gives one what it does not take: a word, a value that does not read, or an address that cannot be listened on or that its database's server refuses.
 */
export type Code = string;

/**
 * The class of a refusal: the group of codes that a caller treats alike, from a set that may grow. The exit status, the HTTP status and whether to retry follow from it. A reader that meets a class that it does not know keeps it as it came, as a case of its own, never as a known class: the command line exits 1 for it, as for a bug, and retries only where `retryable` says so. Known values: `not_found`: What was named does not exist. `conflict`: What was asked does not fit what stands now: a card as it stands, a key already given, or an address that another program holds. `forbidden`: The caller may not ask this. `unauthenticated`: The caller is not signed in. `invalid`: What was given, or what the command was given to examine, does not hold: it is malformed, or it breaks a rule that it must keep. `transient`: The program cannot answer now, and may later. `bug`: The program failed. `usage`: The command line is wrong, as the program, or a server that the line names, says; run again unchanged, it fails again.
 */
export type Class = string;

/**
 * A problem of a policy: one thing wrong with it, as the file, what of the file it is said of, and what is wrong.
 */
export interface Problem {
  /**
   * The file, by its name: a policy file, or a name beside them that is none.
   */
  file: string;
  /**
   * Which case this is, from a set that may grow. The definition named `Problem.` and the case states the case's other fields. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `whole`: The file as a whole: it is missing, it is none of the policy's, or it cannot be read as a file of text. `text`: A line and a column of the file's text, where its reading as TOML of its shape stopped. `value`: A value that a check refuses.
   */
  location: string;
  /**
   * What is wrong, in a sentence.
   */
  message: string;
}

/**
 * The `details` of a refusal whose code is `bad_policy`.
 */
export interface Problems {
  /**
   * The policy's problems, at least one, in the order in which they were found: the reading's in the order of the policy files, `board.toml`, `people.toml`, `tags.toml`, `repositories.toml`, and then each name that is no policy file, in the byte order of the names; a context's check's in the order that it gives them.
   *
   * @minItems 1
   */
  problems: [Problem, ...Problem[]];
}

export interface ProblemWhole {}

export interface ProblemText {
  /**
   * The line, from 1.
   */
  line: number;
  /**
   * The column, from 1, in characters.
   */
  column: number;
}

export interface ProblemValue {
  /**
   * The value's JSON pointer from the top of the file, as RFC 6901 writes one: `/board/1/prefix` is the prefix of the file's second board.
   */
  pointer: string;
}
