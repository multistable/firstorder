// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/card-view.json`, and never by hand, by:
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
  result: CardView;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

/**
 * A card as an endpoint answers it: its fields, and the comments, tags, links, files, asks and checks on it, each in the order of its id, or of its name for a tag.
 */
export interface CardView {
  /**
   * Its id.
   */
  id: CardId;
  /**
   * Its key: its board's prefix, `-`, and its number.
   */
  key: CardKey;
  /**
   * Its board.
   */
  board: BoardId;
  /**
   * Its number on the board.
   */
  number: number;
  /**
   * Its title.
   */
  title: string;
  /**
   * Its body.
   */
  body: string;
  /**
   * Its type. Absent until someone gives it one.
   */
  type?: CardType;
  /**
   * How urgent it is.
   */
  priority: Priority;
  /**
   * Who asked for it.
   */
  reporter: ActorId;
  /**
   * The actor that created it.
   */
  creator: ActorId;
  /**
   * Who answers for its work. Absent until someone is given it.
   */
  engineer?: ActorId;
  /**
   * Who may act on it.
   */
  holder: Holder;
  /**
   * The role of its column.
   */
  role: Role;
  /**
   * The card that it grew out of. Absent where it grew out of none.
   */
  from?: CardId;
  /**
   * How many lines of the log are about it.
   */
  revision: number;
  /**
   * Whether its work waits for a person's yes, as its board judges it. Absent where the policy states no board of the card's.
   */
  gate?: Gate;
  /**
   * When it last entered done or dropped, and how. Absent while it is open.
   */
  closed?: ClosedView;
  /**
   * The pieces that it was split into, in their order.
   */
  pieces: CardId[];
  /**
   * Its tags, in the order of their names.
   */
  tags: TagAdded[];
  /**
   * Its links, in the order of their ids.
   */
  links: LinkAdded[];
  /**
   * Its comments, in the order of their ids.
   */
  comments: CommentView[];
  /**
   * Its files, in the order of their ids.
   */
  files: FileAttached[];
  /**
   * Its asks, in the order of their ids.
   */
  asks: AskView[];
  /**
   * Its checks, each with its setter.
   */
  checks: CheckView[];
  /**
   * Its latest brief. Absent until one is handed in.
   */
  brief?: BriefView;
  /**
   * The state of the check `signoff` on the card's change. Absent until one is said.
   */
  change_signoff?: CheckState;
}

/**
 * A card's id.
 */
export type CardId = string;

/**
 * A card's key: its board's prefix, `-`, and its number (of a card), written from 1 with no zero before it, as `FO-12`. Its schema admits a number of any length, and the program reads one up to the greatest number of a card, 4,294,967,295.
 */
export type CardKey = string;

/**
 * A board's id, which its policy gives it.
 */
export type BoardId = string;

/**
 * The name of a type of card, which a board's policy declares.
 */
export type CardType = string;

/**
 * How urgent a card is, from 0 to 4: `0` says that no one has said, and is never the most urgent; `1` is the most urgent, then `2` and `3`, and `4` is the least.
 */
export type Priority = number;

/**
 * An actor's id: a person's, an agent's or the platform's.
 */
export type ActorId = string;

/**
 * Who may act on a card, from a set that may grow.
 */
export interface Holder {
  /**
   * Which case this is, from a set that may grow. The definition named `Holder.` and the case states the case's other fields. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `program`: The program: its agents may work on the card. `person`: A person, and no agent acts on the card. `no_one`: No one, and nothing works on the card.
   */
  who: string;
}

/**
 * What a column means to the program, from a set that may grow. Every rule is written against the role, and a board has one column for each. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `intake`: Where a card comes in, before anyone sorts it. `waiting_for_yes`: Where a card's brief waits for a person to accept the card or decline it. `waiting_to_start`: Where an accepted card waits for its work to begin. `working`: Where a card's work is done. `needs_person`: Where a card waits on a person. `awaiting_signoff`: Where a card's work waits for a person's sign-off. `landing`: Where a card's work is merged. `done`: Where a card ends once its work is done. `dropped`: Where a card ends that no one will work on.
 */
export type Role = string;

/**
 * Whether a card's work waits for a person's yes, as its board judges it, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `gated`: It waits. `ungated`: It does not. `untyped`: The card has no type that its board knows.
 */
export type Gate = string;

/**
 * When and how a card was closed.
 */
export interface ClosedView {
  /**
   * When it entered done or dropped.
   */
  at: Time;
  /**
   * How it was closed. Absent where a move closed it.
   */
  how?: Closing;
}

/**
 * An instant, written in RFC 3339 and in UTC.
 */
export type Time = string;

/**
 * How a card was closed, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `merged`: Its work merged. `data`: Its work was done to data, outside any repository. `answer`: It was answered, in words. `duplicate`: It asks what another card asks, and that one goes on. `not_planned`: It ended with nothing done, since no one plans its work.
 */
export type Closing = string;

/**
 * The payload of `tag.added`.
 */
export interface TagAdded {
  /**
   * The tag.
   */
  name: TagName;
  /**
   * Whether the policy declared no tag of that name when it was added, so that it had no effect then, and keeps none.
   */
  plain: boolean;
}

/**
 * A tag's name.
 */
export type TagName = string;

/**
 * The payload of `link.added`.
 */
export interface LinkAdded {
  /**
   * The link's id.
   */
  link: LinkId;
  /**
   * What sort of thing it ties the card to.
   */
  kind: LinkKind;
  /**
   * What it points at.
   */
  target: Target;
}

/**
 * A link's id.
 */
export type LinkId = string;

/**
 * What sort of thing a link ties a card to: any name. A kind that the program does not know is taken and kept, and no rule judges it. Known values: `duplicate`: The card asks what the card that the link points at asks, and that card is the one that goes on. `pull`: The link's address names a pull request of the card, written `owner/name#number`, whose state the card's log follows.
 */
export type LinkKind = string;

/**
 * What a link points at, in one of a set of forms that may grow.
 */
export interface Target {
  /**
   * Which case this is, from a set that may grow. The definition named `Target.` and the case is what `locator` holds. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `card`: Another card, by its id. `address`: A thing outside the board, by its address.
   */
  form: string;
  /**
   * The case's own value, as the definition named for the sum and its `form` says.
   */
  locator: {
    [k: string]: unknown;
  };
}

/**
 * A comment on a card, as last written: with its words, unless they are private and the reader neither wrote them nor is whom they are for.
 */
export interface CommentView {
  /**
   * Its id.
   */
  comment: CommentId;
  /**
   * Who wrote it.
   */
  author: ActorId;
  /**
   * The door that they came through.
   */
  via: Via;
  /**
   * When it was first written.
   */
  at: Time;
  /**
   * The comment that it answers. Absent where it answers none.
   */
  reply_to?: CommentId;
  /**
   * Whom it is for.
   */
  to: Addressee;
  /**
   * Whether it is for that person alone.
   */
  private: boolean;
  /**
   * Its words, as last written. Absent where they are private, and the reader neither wrote them nor is whom they are for.
   */
  body?: string;
  /**
   * How many times it was written, from 1.
   */
  revision: number;
  /**
   * Whether it stands or was withdrawn.
   */
  standing: Standing;
}

/**
 * A comment's id.
 */
export type CommentId = string;

/**
 * The door through which an act came, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `page`: The web page. `cli`: A person's command line. `laptop`: An agent on a person's own machine. `turn`: An agent that the program started, in a pod of its own. `linear`: The connector to Linear, for the person it heard. `slack`: The connector to Slack, for the person it heard. `extension`: An extension. `engine`: The program itself, on its own account.
 */
export type Via = string;

/**
 * Whom words or an ask are for: who, never where, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `everyone`: Everyone on the card. `reporter`: The card's reporter. `engineer`: The card's engineer. `duplicate_reporters`: The reporters of the cards closed as duplicates of this one.
 */
export type Addressee = string;

/**
 * Whether a comment or an ask still stands, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `stands`: It stands. `withdrawn`: Its author withdrew it.
 */
export type Standing = string;

/**
 * The payload of `file.attached`.
 */
export interface FileAttached {
  /**
   * The file's id.
   */
  file: FileId;
  /**
   * Its name.
   */
  name: string;
  /**
   * Its media type, as `text/plain`.
   */
  media_type: string;
  /**
   * Its size, in bytes.
   */
  bytes: Bytes;
  /**
   * The SHA-256 of its content, in hexadecimal.
   */
  sha256: string;
}

/**
 * A file's id.
 */
export type FileId = string;

/**
 * A size in bytes, from 0 to 2^53 − 1, the greatest whole number that every reader of JSON holds exactly.
 */
export type Bytes = number;

/**
 * An ask on a card: whom it is for, as it was put, and where it stands; as it was put, unless it is private and the reader neither asked it nor is whom it is for.
 */
export interface AskView {
  /**
   * Its id.
   */
  ask: AskId;
  /**
   * Whom it is for.
   */
  to: Addressee;
  /**
   * Whether it is for that person alone.
   */
  private: boolean;
  /**
   * The ask, as it was put. Absent where it is private, and the reader neither asked it nor is whom it is for.
   */
  put?: AskPut;
  /**
   * Who asked.
   */
  asker: ActorId;
  /**
   * When it reached its addressee. Absent until then.
   */
  shown?: Time;
  /**
   * How it was settled. Absent while it is open.
   */
  settled?: Settling;
  /**
   * The option that answered it. Absent where words alone answered it, it is not answered, or the ask as it was put is absent.
   */
  option?: OptionKey;
}

/**
 * An ask's id.
 */
export type AskId = string;

/**
 * The payload of `ask.put`.
 */
export interface AskPut {
  /**
   * The ask's id.
   */
  ask: AskId;
  /**
   * What sort of question it is.
   */
  kind: AskKind;
  /**
   * Whom it is for.
   */
  to: Addressee;
  /**
   * Whether it is for that person alone.
   */
  private: boolean;
  /**
   * The question, in words.
   */
  question: string;
  /**
   * The answers that it offers. Empty where words answer it.
   */
  options: AskOption[];
  /**
   * The option that the asker recommends. Absent where it recommends none.
   */
  recommend?: OptionKey;
  /**
   * The option that it takes when no one answers in time. Absent where it waits for an answer.
   */
  default?: AskDefault;
  /**
   * Whether what its answer decides can be undone.
   */
  reversible: boolean;
  /**
   * Whether the card waits on it.
   */
  blocking: boolean;
  /**
   * What the agent needs, which made it ask.
   */
  need: Need;
}

/**
 * What sort of question an ask is, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `question`: A plain question, which words answer. `acceptance`: Whether to accept a card's brief. `signoff`: Whether to sign a card's work off. `trial`: Whether what a person tried out does what they asked.
 */
export type AskKind = string;

/**
 * One answer that an ask offers.
 */
export interface AskOption {
  /**
   * The option's key, which an answer names.
   */
  key: OptionKey;
  /**
   * What the option says.
   */
  text: string;
}

/**
 * The key of one option of an ask, which an answer names.
 */
export type OptionKey = string;

/**
 * The option that an ask takes when no one answers it in time.
 */
export interface AskDefault {
  /**
   * The option taken.
   */
  option: OptionKey;
  /**
   * How long after the ask was shown it is taken, in whole seconds: the unit is in the name, so that no caller sends minutes.
   */
  after_seconds: Seconds;
}

/**
 * A wait, in whole seconds, from 1.
 */
export type Seconds = number;

/**
 * What an agent needs of a person, which makes it ask, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `product_decision`: Business, scope or behaviour that only a person may decide. `missing_context`: A fact that only a person knows or can reach. `missing_access`: The agent cannot act or check: it lacks a place, an account or a right. `friction`: The program's own tools got in the agent's way. `governance`: A rule asks for a person: a sign-off, an approval or a decision that someone must own. `findable`: The agent could have found the answer itself, and chose to confirm it.
 */
export type Need = string;

/**
 * How an ask was settled, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `answered`: Answered, by an option, words or both. `withdrawn`: Withdrawn by who asked.
 */
export type Settling = string;

/**
 * A check on a card: its latest state, and its setter.
 */
export interface CheckView {
  /**
   * The actor that first set it on the card, who alone sets its state after.
   */
  setter: ActorId;
  /**
   * Its latest state, with its stages, as the last line that set it or waived it left it.
   */
  set: CheckSet;
}

/**
 * The payload of `check.set`: a check was set, or its state changed.
 */
export interface CheckSet {
  /**
   * The check's name.
   */
  check: CheckName;
  /**
   * What it is said of.
   */
  subject: Subject;
  /**
   * What it holds up until it passes.
   */
  stages: Stage[];
  /**
   * Where it stands.
   */
  state: CheckState;
  /**
   * Where to read more of it. Absent where there is no such place.
   */
  url?: string;
  /**
   * What its owner says of its state. Absent where they say nothing.
   */
  detail?: string;
}

/**
 * A check's name, which is its id among the checks of one subject.
 */
export type CheckName = string;

/**
 * What a check is said of, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `card`: The card itself.
 */
export type Subject = string;

/**
 * What a check holds up until it passes, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `brief`: Handing in the brief. `build`: The first build. `landing`: The move into landing. `merge`: Every merge. `done`: Closing the card.
 */
export type Stage = string;

/**
 * Where a check stands, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `pending`: It is not judged yet. `passed`: It holds. `failed`: It does not hold, and the agent looks. `rejected`: It does not hold, and a person looks. `waived`: A person let it go. `not_needed`: The card does not need it.
 */
export type CheckState = string;

/**
 * A card's brief.
 */
export interface BriefView {
  /**
   * The comment that holds it.
   */
  comment: CommentId;
  /**
   * Its revision.
   */
  revision: number;
  /**
   * When it was handed in.
   */
  at: Time;
}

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
 * A card's id.
 */
export type TargetCard = string;

export type TargetAddress = string;

export interface HolderProgram {}

export interface HolderPerson {
  /**
   * The person.
   */
  actor: ActorId;
}

export interface HolderNoOne {}
