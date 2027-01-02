// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/commands.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

/**
 * What a caller asks of a card, with its arguments.
 */
export interface Command {
  [k: string]: unknown;
}

/**
 * A card's id.
 */
export type CardId = string;

/**
 * The name of a type of card, which a board's policy declares.
 */
export type CardType = string;

/**
 * How urgent a card is, from 0 to 4: `0` says that no one has said, and is never the most urgent; `1` is the most urgent, then `2` and `3`, and `4` is the least.
 */
export type Priority = number;

/**
 * A tag's id, by which the policy declares the tag and a card carries it: a slug, in the form of every object's id, that names one tag in the whole organisation. A tag that the policy does not declare has an id of the same form, since the policy may declare it later, and it is then the same tag.
 */
export type TagId = string;

/**
 * A board's id, which its policy gives it.
 */
export type BoardId = string;

/**
 * The id of a channel, by which a card names the one that it came through: a slug that the channel's maker chooses and that never changes, in the form of every object's id. Each board has the channel `direct`, for its own people and their agents.
 */
export type ChannelId = string;

/**
 * What a column means to the program, from a set that may grow. Every rule is written against the role, and a board has one column for each. A command that holds a value that the program does not know is refused as invalid. Known values: `intake`: Where a card comes in, before anyone sorts it. `waiting_for_yes`: Where a card's brief waits for a person to accept the card or decline it. `waiting_to_start`: Where an accepted card waits for its work to begin. `working`: Where a card's work is done. `needs_person`: Where a card waits on a person. `awaiting_signoff`: Where a card's work waits for a person's sign-off. `landing`: Where a card's work is merged. `done`: Where a card ends once its work is done. `dropped`: Where a card ends that no one will work on.
 */
export type Role = string;

/**
 * Each value of `Role` that its contract knows.
 */
export const ROLE_VALUES = [
  "intake",
  "waiting_for_yes",
  "waiting_to_start",
  "working",
  "needs_person",
  "awaiting_signoff",
  "landing",
  "done",
  "dropped",
] as const;

/**
 * A value of `Role` that its contract knows.
 */
export type KnownRole = (typeof ROLE_VALUES)[number];

/**
 * How a card was closed, from a set that may grow. A command that holds a value that the program does not know is refused as invalid. Known values: `merged`: Its work merged. `data`: Its work was done to data, outside any repository. `answer`: It was answered, in words. `duplicate`: It asks what another card asks, and that one goes on. `not_planned`: It ended with nothing done, since no one plans its work.
 */
export type Closing = string;

/**
 * Each value of `Closing` that its contract knows.
 */
export const CLOSING_VALUES = [
  "merged",
  "data",
  "answer",
  "duplicate",
  "not_planned",
] as const;

/**
 * A value of `Closing` that its contract knows.
 */
export type KnownClosing = (typeof CLOSING_VALUES)[number];

/**
 * One new card that a split makes.
 */
export interface Piece {
  /**
   * The new card's id.
   */
  card: CardId;
  /**
   * The new card's title.
   */
  title: string;
}

/**
 * An actor's id: a person's, an agent's, an automation's or the platform's.
 */
export type ActorId = string;

/**
 * A comment's id.
 */
export type CommentId = string;

/**
 * Whom words or an ask are for: who, never where, from a set that may grow. A command that holds a value that the program does not know is refused as invalid. Known values: `everyone`: Everyone on the card. `reporter`: The card's reporter. `engineer`: The card's engineer. `duplicate_reporters`: The reporters of the cards closed as duplicates of this one.
 */
export type Addressee = string;

/**
 * Each value of `Addressee` that its contract knows.
 */
export const ADDRESSEE_VALUES = [
  "everyone",
  "reporter",
  "engineer",
  "duplicate_reporters",
] as const;

/**
 * A value of `Addressee` that its contract knows.
 */
export type KnownAddressee = (typeof ADDRESSEE_VALUES)[number];

/**
 * A link's id.
 */
export type LinkId = string;

/**
 * What sort of thing a link ties a card to: any name. A kind that the program does not know is taken and kept, and no rule judges it. Known values: `duplicate`: The card asks what the card that the link points at asks, and that card is the one that goes on. `pull`: The link's address names a pull request of the card, written `owner/name#number`, whose state the card's log follows.
 */
export type LinkKind = string;

/**
 * Each value of `LinkKind` that its contract knows.
 */
export const LINK_KIND_VALUES = [
  "duplicate",
  "pull",
] as const;

/**
 * A value of `LinkKind` that its contract knows.
 */
export type KnownLinkKind = (typeof LINK_KIND_VALUES)[number];

/**
 * What a link points at, in one of a set of forms that may grow.
 */
export interface Target {
  /**
   * Which case this is, from a set that may grow. The definition named `Target.` and the case is what `locator` holds. A command that holds a value that the program does not know is refused as invalid. Known values: `card`: Another card, by its id. `address`: A thing outside the board, by its address.
   */
  form: string;
  /**
   * The case's own value, as the definition named for the sum and its `form` says.
   */
  locator: unknown;
}

/**
 * A file's id.
 */
export type FileId = string;

/**
 * An ask's id.
 */
export type AskId = string;

/**
 * What sort of question an ask is, from a set that may grow. A command that holds a value that the program does not know is refused as invalid. Known values: `question`: A plain question, which words answer. `acceptance`: Whether to accept a card's brief. `signoff`: Whether to sign a card's work off. `trial`: Whether what a person tried out does what they asked. `held`: Whether to pass on an agent's words, a comment that is held for the card's engineer: its question is that comment's words, and its id the comment's id. The board alone puts one, with the comment, and no answer settles it: the first comment that passes the words on does, and so does its withdrawal, with the reason that they are not passed on.
 */
export type AskKind = string;

/**
 * Each value of `AskKind` that its contract knows.
 */
export const ASK_KIND_VALUES = [
  "question",
  "acceptance",
  "signoff",
  "trial",
  "held",
] as const;

/**
 * A value of `AskKind` that its contract knows.
 */
export type KnownAskKind = (typeof ASK_KIND_VALUES)[number];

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
 * What an agent needs of a person, which makes it ask, from a set that may grow. A command that holds a value that the program does not know is refused as invalid. Known values: `product_decision`: Business, scope or behaviour that only a person may decide. `missing_context`: A fact that only a person knows or can reach. `missing_access`: The agent cannot act or check: it lacks a place, an account or a right. `friction`: The program's own tools got in the agent's way. `governance`: A rule asks for a person: a sign-off, an approval or a decision that someone must own. `findable`: The agent could have found the answer itself, and chose to confirm it.
 */
export type Need = string;

/**
 * Each value of `Need` that its contract knows.
 */
export const NEED_VALUES = [
  "product_decision",
  "missing_context",
  "missing_access",
  "friction",
  "governance",
  "findable",
] as const;

/**
 * A value of `Need` that its contract knows.
 */
export type KnownNeed = (typeof NEED_VALUES)[number];

/**
 * The door through which an act came, from a set that may grow. A command that holds a value that the program does not know is refused as invalid. Known values: `page`: The web page. `cli`: A person's command line. `laptop`: An agent on a person's own machine. `turn`: An agent that the program started, in a pod of its own. `linear`: The connector to Linear, for the person it heard. `slack`: The connector to Slack, for the person it heard. `extension`: An extension. `automation`: An automation: a program of the organisation's own, such as its CI. `engine`: The program itself, on its own account.
 */
export type Via = string;

/**
 * Each value of `Via` that its contract knows.
 */
export const VIA_VALUES = [
  "page",
  "cli",
  "laptop",
  "turn",
  "linear",
  "slack",
  "extension",
  "automation",
  "engine",
] as const;

/**
 * A value of `Via` that its contract knows.
 */
export type KnownVia = (typeof VIA_VALUES)[number];

/**
 * A check's name, which is its id among the checks of one subject.
 */
export type CheckName = string;

/**
 * What a check is said of, from a set that may grow. A command that holds a value that the program does not know is refused as invalid. Known values: `card`: The card itself.
 */
export type Subject = string;

/**
 * Each value of `Subject` that its contract knows.
 */
export const SUBJECT_VALUES = [
  "card",
] as const;

/**
 * A value of `Subject` that its contract knows.
 */
export type KnownSubject = (typeof SUBJECT_VALUES)[number];

/**
 * Where a check stands, from a set that may grow. A command that holds a value that the program does not know is refused as invalid. Known values: `pending`: It is not judged yet. `passed`: It holds. `failed`: It does not hold, and the agent looks. `rejected`: It does not hold, and a person looks. `waived`: A person let it go. `not_needed`: The card does not need it.
 */
export type CheckState = string;

/**
 * Each value of `CheckState` that its contract knows.
 */
export const CHECK_STATE_VALUES = [
  "pending",
  "passed",
  "failed",
  "rejected",
  "waived",
  "not_needed",
] as const;

/**
 * A value of `CheckState` that its contract knows.
 */
export type KnownCheckState = (typeof CHECK_STATE_VALUES)[number];

/**
 * What a proof says of one repository, as `proof` takes it.
 */
export interface ProofEntry {
  /**
   * The repository.
   */
  repository: RepositoryName;
  /**
   * What is said of it: that something ran, or that nothing did.
   */
  said: ProofSaid;
}

/**
 * A repository, as `owner/name`: two parts, neither empty, with no space and no other `/`.
 */
export type RepositoryName = string;

/**
 * What a proof says of a repository, from a set that may grow, written as one field named for the case. A command that holds a value that the program does not know is refused as invalid.
 */
export interface ProofSaid {
  /**
   * Something ran, on one commit.
   */
  ran?: Ran;
  /**
   * Nothing ran, for a reason.
   */
  not_run?: NotRun;
}

/**
 * A run, in one repository.
 */
export interface Ran {
  /**
   * The commit that it ran on.
   */
  commit: Commit;
  /**
   * The command that ran, as it was given.
   */
  command: string;
  /**
   * How it ended.
   */
  ended: Ended;
}

/**
 * A commit, by its id: forty lowercase hexadecimal digits.
 */
export type Commit = string;

/**
 * How a run ended, from a set that may grow. A command that holds a value that the program does not know is refused as invalid. Known values: `passed`: It passed. `failed`: It failed.
 */
export type Ended = string;

/**
 * Each value of `Ended` that its contract knows.
 */
export const ENDED_VALUES = [
  "passed",
  "failed",
] as const;

/**
 * A value of `Ended` that its contract knows.
 */
export type KnownEnded = (typeof ENDED_VALUES)[number];

/**
 * Why nothing ran, in one repository.
 */
export interface NotRun {
  /**
   * Why nothing ran, in words.
   */
  reason: string;
  /**
   * The commit on which nothing ran. Absent where there is none.
   */
  commit?: Commit;
}

/**
 * A consult's id.
 */
export type ConsultId = string;

/**
 * What `create` takes: a new card, to put on a board.
 */
export interface Create {
  /**
   * The new card's id, which the caller makes, or which a connector takes from the outside thing that the card stands for.
   */
  id: CardId;
  /**
   * Its title.
   */
  title: string;
  /**
   * What it asks, in words. Absent where it says no more than its title.
   */
  body?: string;
  /**
   * Its type. Absent where its tags give it one, or nothing does.
   */
  type?: CardType;
  /**
   * Its priority. Absent where no one says.
   */
  priority?: Priority;
  /**
   * Its tags.
   */
  tags: TagId[];
  /**
   * The board to create it on. Absent where its caller sees one board alone, to which it then goes: where they see none, or several, a create that names none is refused.
   */
  board?: BoardId;
  /**
   * The card that it grows out of, which passes its reporter and its place to it where its caller may read that card, and else nothing, as a card that is not there. Absent where it grows out of none. A card that a turn creates takes its reporter and its owner from the turn's own card, whatever this names.
   */
  from?: CardId;
  /**
   * Whether the caller takes it at once, so that no agent starts on it. Absent where they do not.
   */
  take?: boolean;
  /**
   * The channel of its board that it comes through, by its id. Absent where it comes through `direct`, the board's own.
   */
  channel?: ChannelId;
}

/**
 * What `edit` takes: each field to change, at its new value.
 */
export interface Edit {
  /**
   * The new title. Absent where it does not change.
   */
  title?: string;
  /**
   * The new body. Absent where it does not change.
   */
  body?: string;
  /**
   * The new type. Absent where it does not change.
   */
  type?: CardType;
  /**
   * The new priority. Absent where it does not change.
   */
  priority?: Priority;
}

/**
 * What `move` takes. A field that it does not hold is refused.
 */
export interface Move {
  /**
   * The role to move the card to.
   */
  to: Role;
}

/**
 * What `accept` takes. A field that it does not hold is refused.
 */
export interface Accept {
  /**
   * The revision of the brief that is accepted.
   */
  brief_revision: number;
}

/**
 * What `decline` takes. A field that it does not hold is refused.
 */
export interface Decline {
  /**
   * The revision of the brief that is declined.
   */
  brief_revision: number;
  /**
   * Why it is declined.
   */
  reason: string;
}

/**
 * What `close` takes.
 */
export interface Close {
  /**
   * How it is closed.
   */
  how: Closing;
  /**
   * What the closer says of it. Absent where they say nothing.
   */
  words?: string;
}

/**
 * What `reopen` takes.
 */
export interface Reopen {
  /**
   * Why the card opens again.
   */
  reason: string;
}

/**
 * What `split` takes: the new cards that take the card's work over.
 */
export interface Split {
  /**
   * The new cards, each with the id that the caller makes for it.
   */
  pieces: Piece[];
}

/**
 * What `take` takes, which is nothing: the caller holds the card, and the program stops acting on it.
 */
export interface Take {}

/**
 * What `hand-back` takes, which is nothing: the program may work on the card again.
 */
export interface HandBack {}

/**
 * What `assign` takes.
 */
export interface Assign {
  /**
   * The engineer to answer for the card.
   */
  engineer: ActorId;
}

/**
 * What `set-owner` takes.
 */
export interface SetOwner {
  /**
   * The person to own the card, who may own one on its board.
   */
  owner: ActorId;
}

/**
 * What `comment` takes.
 */
export interface Comment {
  /**
   * The new comment's id, which the caller makes.
   */
  comment: CommentId;
  /**
   * Its words.
   */
  body: string;
  /**
   * Whom it is for. Absent where it is for everyone on the card.
   */
  to?: Addressee;
  /**
   * Whether it is private: its words are shown to whom it is for, to whoever wrote them and to whoever holds `private.read` on the card's board, and to nobody else. Absent where it is not.
   */
  private?: boolean;
  /**
   * The comment that it answers. Absent where it answers none.
   */
  reply_to?: CommentId;
}

/**
 * What `edit-comment` takes: a comment of the caller's, written again.
 */
export interface EditComment {
  /**
   * The comment.
   */
  comment: CommentId;
  /**
   * Its new words.
   */
  body: string;
}

/**
 * What `withdraw-comment` takes.
 */
export interface WithdrawComment {
  /**
   * The comment.
   */
  comment: CommentId;
}

/**
 * What `pass` takes: an agent's held words, sent on by a comment of the caller's own.
 */
export interface Pass {
  /**
   * The new comment's id, which the caller makes.
   */
  comment: CommentId;
  /**
   * The held comment whose words it passes on.
   */
  passes: CommentId;
  /**
   * The words that are sent on: those of the held comment, or those that the caller puts in their place.
   */
  body: string;
  /**
   * Whom the new comment is for. Absent where it is for whom the agent meant the words.
   */
  to?: Addressee;
  /**
   * Whether the new comment is private. Absent where it is as the agent sent the words: private where they were, but for everyone, for whom no words are.
   */
  private?: boolean;
}

/**
 * What `note` takes.
 */
export interface Note {
  /**
   * What the agent did, in words.
   */
  text: string;
}

/**
 * What `tag` takes.
 */
export interface Tag {
  /**
   * The tag to add.
   */
  tag: TagId;
}

/**
 * What `untag` takes.
 */
export interface Untag {
  /**
   * The tag to take away.
   */
  tag: TagId;
}

/**
 * What `pause` takes.
 */
export interface Pause {
  /**
   * Why the card is paused. Absent where the person says nothing of it.
   */
  reason?: string;
}

/**
 * What `resume` takes.
 */
export interface Resume {
  /**
   * Why the card is resumed. Absent where the person says nothing of it.
   */
  reason?: string;
}

/**
 * What `link` takes.
 */
export interface Link {
  /**
   * The new link's id, which the caller makes.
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
 * What `unlink` takes.
 */
export interface Unlink {
  /**
   * The link.
   */
  link: LinkId;
  /**
   * Why it is taken away, in words.
   */
  reason: string;
}

/**
 * What `attach` takes: a file that the caller sent before.
 */
export interface Attach {
  /**
   * The file.
   */
  file: FileId;
}

/**
 * What `ask` takes.
 */
export interface Ask {
  /**
   * The new ask's id, which the caller makes.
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
   * Whether it is private: it is shown as it was put to whom it is for, to whoever asked it and to whoever holds `private.read` on the card's board, and to nobody else. Absent where it is not.
   */
  private?: boolean;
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
   * Whether what its answer decides can be undone. Absent where the policy says.
   */
  reversible?: boolean;
  /**
   * Whether the card waits on it. Absent where the policy says.
   */
  blocking?: boolean;
  /**
   * What the agent needs, which makes it ask.
   */
  need: Need;
}

/**
 * What `answer` takes: an option, words, or both.
 */
export interface Answer {
  /**
   * The ask.
   */
  ask: AskId;
  /**
   * The option chosen. Absent where words alone answer it.
   */
  option?: OptionKey;
  /**
   * The words of the answer. Absent where an option alone answers it.
   */
  words?: string;
}

/**
 * What `withdraw-ask` takes.
 */
export interface WithdrawAsk {
  /**
   * The ask.
   */
  ask: AskId;
  /**
   * Why it is withdrawn, in words.
   */
  reason: string;
}

/**
 * What `confirm-shown` takes: an ask reached its addressee.
 */
export interface ConfirmShown {
  /**
   * The ask.
   */
  ask: AskId;
  /**
   * Through which door it reached them.
   */
  where: Via;
}

/**
 * What `check` takes: the state of a check that the caller owns.
 */
export interface Check {
  /**
   * The check's name.
   */
  check: CheckName;
  /**
   * What it is said of.
   */
  subject: Subject;
  /**
   * Where it stands.
   */
  state: CheckState;
  /**
   * What its owner says of its state. Absent where they say nothing.
   */
  detail?: string;
  /**
   * Where to read more of it. Absent where there is no such place.
   */
  url?: string;
}

/**
 * What `waive` takes: the check, named by its subject and its name, as `check` names it. A field that it does not hold is refused.
 */
export interface Waive {
  /**
   * The check's name.
   */
  check: CheckName;
  /**
   * What it is said of.
   */
  subject: Subject;
  /**
   * Why it is waived.
   */
  reason: string;
}

/**
 * What `proof` takes: what whoever gives it says ran on the card's change, one entry for each repository that it names.
 */
export interface Proof {
  /**
   * One entry for each repository, and one at the least.
   */
  entries: ProofEntry[];
}

/**
 * What `consult` takes: the consult's id, which the caller makes, and the question.
 */
export interface Consult {
  /**
   * The consult's id, which the caller makes.
   */
  consult: ConsultId;
  /**
   * What the turn asks, in words. It is refused empty.
   */
  question: string;
}

/**
 * What `handover` takes: the answer, and the id of the comment that holds it. It names no consult, since it answers the one that stands on the card.
 */
export interface Handover {
  /**
   * The new comment's id, which the caller makes.
   */
  comment: CommentId;
  /**
   * The answer, which is the comment's words. It is refused empty.
   */
  text: string;
}

/**
 * A card's id.
 */
export type TargetCard = string;

export type TargetAddress = string;
