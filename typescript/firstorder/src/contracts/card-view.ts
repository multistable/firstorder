// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/card-view.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type { Class, Code, Refusal } from "./refusal.ts";

export type { Class, Code, Refusal };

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
 * A card as an endpoint answers it: its fields, and the comments, tags, links, files, asks, consults and checks on it, each in the order of its id.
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
   * Whether its title holds hidden text. Absent where it holds none, and from the answer of an earlier program, which did not say.
   */
  title_hides?: boolean;
  /**
   * Its body.
   */
  body: string;
  /**
   * Whether its body holds hidden text. Absent where it holds none, and from the answer of an earlier program, which did not say.
   */
  body_hides?: boolean;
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
   * Its tags, in the order of their ids.
   */
  tags: TagAdded[];
  /**
   * Who paused it, and when, for as long as it stands paused. Absent where it does not, and from the answer of an earlier program, which did not say.
   */
  paused?: PausedView;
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
   * Its consults, in the order of their ids, as every reader of the card is shown them. Absent where it has none, and from the answer of an earlier program, which said none.
   */
  consults?: ConsultView[];
  /**
   * Its checks, each with its setter.
   */
  checks: CheckView[];
  /**
   * Its latest proof, whole. Absent until one is given, and from the answer of an earlier program, which said none.
   */
  proof?: ProofGiven;
  /**
   * Its latest brief. Absent until one is handed in.
   */
  brief?: BriefView;
  /**
   * The channel that it came through. Absent from the answer of an earlier program, which said none.
   */
  channel?: ChannelId;
  /**
   * Who answers for what it asks, and for whether the outcome is right. Absent from the answer of an earlier program, which said none.
   */
  owner?: ActorId;
  /**
   * What whoever reads it may do on it. Absent from the card that a turn is told, whose kind says what it may do, and from the answer of an earlier program, which did not say.
   */
  may?: MayView;
  /**
   * Everyone whom this view names by their actor, each once, in the order of their actors' ids. Absent from the card that a turn is told, which has them beside it, and from the answer of an earlier program, which did not say.
   */
  people?: OnCard[];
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
 * An actor's id: a person's, an agent's, an automation's or the platform's.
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
 * Whether a card's work waits for a person's yes, as its board judges it, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `gated`: It waits. `ungated`: It does not. `untyped`: The card has no type that its board knows.
 */
export type Gate = string;

/**
 * Each value of `Gate` that its contract knows.
 */
export const GATE_VALUES = [
  "gated",
  "ungated",
  "untyped",
] as const;

/**
 * A value of `Gate` that its contract knows.
 */
export type KnownGate = (typeof GATE_VALUES)[number];

/**
 * When and how a card was closed, by whom, and through which door.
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
  /**
   * Who closed it: the person, where an agent on their laptop did. An agent on an engineer's laptop opens the card again where this is that engineer, and is refused otherwise; an engineer opens it, whoever closed it. Absent from the answer of an earlier program, which did not say.
   */
  by?: ActorId;
  /**
   * The door that they came through: `engine` where the program closed the card by itself. Absent from the answer of an earlier program, which did not say.
   */
  via?: Via;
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
 * The door through which an act came, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `page`: The web page. `cli`: A person's command line. `laptop`: An agent on a person's own machine. `turn`: An agent that the program started, in a pod of its own. `linear`: The connector to Linear, for the person it heard. `slack`: The connector to Slack, for the person it heard. `extension`: An extension. `automation`: An automation: a program of the organisation's own, such as its CI. `engine`: The program itself, on its own account.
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
 * The payload of `tag.added`.
 */
export interface TagAdded {
  /**
   * The tag.
   */
  tag: TagId;
  /**
   * Whether the policy declared no tag of that id when it was added, so that it had no effect then, and keeps none.
   */
  plain: boolean;
  /**
   * Why, in words, as the `pause` that added it gave. Absent from the line of any other command, and of a pause that gave none.
   */
  reason?: string;
}

/**
 * A tag's id, by which the policy declares the tag and a card carries it: a slug, in the form of every object's id, that names one tag in the whole organisation. A tag that the policy does not declare has an id of the same form, since the policy may declare it later, and it is then the same tag.
 */
export type TagId = string;

/**
 * Who paused a card first, and when, and who paused it as well. Why the first did, where they said it, is the `reason` of the card's tag `paused`.
 */
export interface PausedView {
  /**
   * Who paused it first: the person, where an agent on their laptop did. An agent on a laptop resumes the card where this is its own person and nobody paused it as well, and is refused otherwise; a person resumes it, whoever paused it.
   */
  by: ActorId;
  /**
   * The door that they came through: `engine` where the program paused the card by itself.
   */
  via: Via;
  /**
   * When.
   */
  at: Time;
  /**
   * Who paused it as well, while it stood paused, each once and in their order. One resume ends every pause of the card. Absent where nobody did.
   */
  also?: AlsoPausedView[];
}

/**
 * Who paused a card that stood paused already, when and why.
 */
export interface AlsoPausedView {
  /**
   * Who paused it: the person, where an agent on their laptop did.
   */
  by: ActorId;
  /**
   * The door that they came through: `engine` where the program paused the card by itself.
   */
  via: Via;
  /**
   * When.
   */
  at: Time;
  /**
   * Why, in words, as their pause gave. Absent where it gave none.
   */
  reason?: string;
}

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
   * Which case this is, from a set that may grow. The definition named `Target.` and the case is what `locator` holds. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `card`: Another card, by its id. `address`: A thing outside the board, by its address.
   */
  form: string;
  /**
   * The case's own value, as the definition named for the sum and its `form` says.
   */
  locator: unknown;
}

/**
 * A comment on a card, as last written: with its words, unless they are private and the reader neither wrote them, nor is whom they are for, nor holds `private.read` on the card's board.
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
   * Whether it is private: its words are shown to whom it is for, to whoever wrote them and to whoever holds `private.read` on the card's board, and to nobody else.
   */
  private: boolean;
  /**
   * Whom its words were meant for, where they are held for the card's engineer. Absent where they are not held, and where its words are left out.
   */
  held_for?: HeldFor;
  /**
   * The held comment whose words it passes on, as whoever reads the card is told; not whether they were changed, nor how they were held. Absent where it passes none on, and from the answer of an earlier program, which passed none on.
   */
  passes?: CommentId;
  /**
   * Its words, as last written. Absent where they are private, and the reader neither wrote them, nor is whom they are for, nor holds `private.read` on the card's board.
   */
  body?: string;
  /**
   * Whether its words hold hidden text. Absent where they hold none, where they are left out, and from the answer of an earlier program, which did not say.
   */
  body_hides?: boolean;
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
 * Whom words or an ask are for: who, never where, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `everyone`: Everyone on the card. `reporter`: The card's reporter. `engineer`: The card's engineer. `duplicate_reporters`: The reporters of the cards closed as duplicates of this one.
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
 * Whom an agent meant held words for. They are kept private, for the card's engineer, because the agent may have read private data as it wrote them; this is what the agent asked for.
 */
export interface HeldFor {
  /**
   * Whom the agent meant the words for.
   */
  to: Addressee;
  /**
   * Whether the agent sent them as private.
   */
  private: boolean;
}

/**
 * Whether a comment or an ask still stands, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `stands`: It stands. `withdrawn`: Its author withdrew it.
 */
export type Standing = string;

/**
 * Each value of `Standing` that its contract knows.
 */
export const STANDING_VALUES = [
  "stands",
  "withdrawn",
] as const;

/**
 * A value of `Standing` that its contract knows.
 */
export type KnownStanding = (typeof STANDING_VALUES)[number];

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
 * An ask on a card: whom it is for, as it was put, and where it stands: open, or settled, with how, by whom, when and in what words, where any were said. Where it is private, and the reader neither asked it, nor is whom it is for, nor holds `private.read` on the card's board, it stands without what it asks and without what was said to it: the ask as it was put, the option and the words that answered it, and the reason that it was withdrawn for.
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
   * Whether it is private: it is shown as it was put to whom it is for, to whoever asked it and to whoever holds `private.read` on the card's board, and to nobody else.
   */
  private: boolean;
  /**
   * The ask, as it was put. Absent where it is private, and the reader neither asked it, nor is whom it is for, nor holds `private.read` on the card's board.
   */
  put?: AskPut;
  /**
   * Whether its question, or the key or the text of an option of it, holds hidden text. Absent where none does, where the ask as it was put is left out, and from the answer of an earlier program, which did not say.
   */
  put_hides?: boolean;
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
   * Who settled it: who answered it, who did what it asked for, or who withdrew it. Absent while it is open, and from the answer of an earlier program, which did not say.
   */
  settled_by?: ActorId;
  /**
   * When it was settled. Absent while it is open, and from the answer of an earlier program, which did not say.
   */
  settled_at?: Time;
  /**
   * The option that answered it. Absent where words alone, or the act that it asked for, answered it, it is not answered, or the ask as it was put is absent.
   */
  option?: OptionKey;
  /**
   * The words that answered it. Absent where an option alone, or the act that it asked for, answered it, it is not answered, or the ask as it was put is absent, and from the answer of an earlier program, which did not say.
   */
  words?: string;
  /**
   * Why it was withdrawn, in words. Absent where it is not withdrawn, or the ask as it was put is absent, and from the answer of an earlier program, which did not say.
   */
  reason?: string;
  /**
   * Whether what was said as it was settled, the words that answered it or the reason that it was withdrawn for, holds hidden text. Absent where it holds none, where neither is there, and from the answer of an earlier program, which did not say.
   */
  settled_hides?: boolean;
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
   * Whether it is private: it is shown as it was put to whom it is for, to whoever asked it and to whoever holds `private.read` on the card's board, and to nobody else.
   */
  private: boolean;
  /**
   * Whom its words were meant for, where they are held: the words of an agent that may have read private data, kept private for the card's engineer. Absent where they are not held.
   */
  held_for?: HeldFor;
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
 * What sort of question an ask is, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `question`: A plain question, which words answer. `acceptance`: Whether to accept a card's brief. `signoff`: Whether to sign a card's work off. `trial`: Whether what a person tried out does what they asked. `held`: Whether to pass on an agent's words, a comment that is held for the card's engineer: its question is that comment's words, and its id the comment's id. The board alone puts one, with the comment, and no answer settles it: the first comment that passes the words on does, and so does its withdrawal, with the reason that they are not passed on.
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
 * What an agent needs of a person, which makes it ask, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `product_decision`: Business, scope or behaviour that only a person may decide. `missing_context`: A fact that only a person knows or can reach. `missing_access`: The agent cannot act or check: it lacks a place, an account or a right. `friction`: The program's own tools got in the agent's way. `governance`: A rule asks for a person: a sign-off, an approval or a decision that someone must own. `findable`: The agent could have found the answer itself, and chose to confirm it.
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
 * How an ask was settled, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `answered`: Answered, by an option, words or both, or, of an ask of an acceptance or of a sign-off, by the act that it asked for, which gives neither. `withdrawn`: Withdrawn, by who asked or by an engineer.
 */
export type Settling = string;

/**
 * Each value of `Settling` that its contract knows.
 */
export const SETTLING_VALUES = [
  "answered",
  "withdrawn",
] as const;

/**
 * A value of `Settling` that its contract knows.
 */
export type KnownSettling = (typeof SETTLING_VALUES)[number];

/**
 * A consult on a card: what was asked, who asked it and when, and, once it stands no more, how it was settled and when.
 */
export interface ConsultView {
  /**
   * Its id.
   */
  consult: ConsultId;
  /**
   * Who asked it: the actor of the organisation's builds. So its question is an agent's words, and never the program's.
   */
  asker: ActorId;
  /**
   * When it was asked.
   */
  at: Time;
  /**
   * Its question, in the words of the build that asked it.
   */
  question: string;
  /**
   * Whether its question holds hidden text. Absent where it holds none.
   */
  question_hides?: boolean;
  /**
   * How it was settled. Absent while it stands.
   */
  settled?: ConsultSettling;
  /**
   * When it was settled. Absent while it stands.
   */
  settled_at?: Time;
  /**
   * Why nothing answers it. Absent where it did not go unanswered.
   */
  why?: UnansweredWhy;
  /**
   * The comment that answers it, which shows its words to whoever may read them. Absent where nothing answered it, and from the answer of an earlier program, which did not say.
   */
  comment?: CommentId;
}

/**
 * A consult's id.
 */
export type ConsultId = string;

/**
 * How a consult was settled, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `unanswered`: It went unanswered, as the program says, and why. `card_closed`: Its card was closed while it stood. Nothing asks it again, though the card is opened again. `answered`: An investigation's turn answered it, by the comment that `comment` names. It stays answered, though that comment is withdrawn.
 */
export type ConsultSettling = string;

/**
 * Each value of `ConsultSettling` that its contract knows.
 */
export const CONSULT_SETTLING_VALUES = [
  "unanswered",
  "card_closed",
  "answered",
] as const;

/**
 * A value of `ConsultSettling` that its contract knows.
 */
export type KnownConsultSettling = (typeof CONSULT_SETTLING_VALUES)[number];

/**
 * Why no investigation answers a consult, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `turn_ended`: The investigation that was begun for it ended, and settled it by nothing that it wrote. `no_slot`: The pool that the card's turns go to has no slot for an investigation, so none was begun.
 */
export type UnansweredWhy = string;

/**
 * Each value of `UnansweredWhy` that its contract knows.
 */
export const UNANSWERED_WHY_VALUES = [
  "turn_ended",
  "no_slot",
] as const;

/**
 * A value of `UnansweredWhy` that its contract knows.
 */
export type KnownUnansweredWhy = (typeof UNANSWERED_WHY_VALUES)[number];

/**
 * A check on a card: its latest state, and its setter.
 */
export interface CheckView {
  /**
   * The actor that first set it on the card, who alone sets its state after, but for the check `signoff`, which the card's engineer or an owner sets, whoever set it first.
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
 * What a check holds up until it passes, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `brief`: Handing in the brief. `build`: The first build. `landing`: The move into landing. `merge`: Every merge. `done`: Closing the card.
 */
export type Stage = string;

/**
 * Each value of `Stage` that its contract knows.
 */
export const STAGE_VALUES = [
  "brief",
  "build",
  "landing",
  "merge",
  "done",
] as const;

/**
 * A value of `Stage` that its contract knows.
 */
export type KnownStage = (typeof STAGE_VALUES)[number];

/**
 * Where a check stands, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `pending`: It is not judged yet. `passed`: It holds. `failed`: It does not hold, and the agent looks. `rejected`: It does not hold, and a person looks. `waived`: A person let it go. `not_needed`: The card does not need it.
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
 * The payload of `proof.given`: what whoever gave it says ran on the card's change, one entry for each repository that it names. It takes the place of the proof before it, whole.
 */
export interface ProofGiven {
  /**
   * One entry for each repository that it names, in the order given.
   */
  entries: EntryGiven[];
}

/**
 * What a proof says of one repository.
 */
export interface EntryGiven {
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
 * What a proof says of a repository, from a set that may grow, written as one field named for the case. A reader that meets a field that it does not know keeps the object as it came, and decides nothing on it until a newer release knows it.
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
 * How a run ended, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `passed`: It passed. `failed`: It failed.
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
 * The id of a channel, by which a card names the one that it came through: a slug that the channel's maker chooses and that never changes, in the form of every object's id. Each board has the channel `direct`, for its own people and their agents.
 */
export type ChannelId = string;

/**
 * What whoever reads a card may do on it, as the program would judge a command of theirs now: for a page, which offers its reader no act that they would be refused for want of a permission. It gives nothing, since each command is judged again as it comes; and it says nothing of what the card itself refuses, as a closed card is not closed again, which its other fields tell.
 */
export interface MayView {
  /**
   * The widest role that their grants give them on the card's board, by its id. Absent where none gives them anything there.
   */
  role?: RoleId;
  /**
   * Each permission that they hold on the card, of those that the commands to a card and its reads ask, in the order of `permissions.json`. One that no command asks is not among them, whatever their role holds; nor is one that they hold only as whom an ask is put to, of which `answers` tells.
   */
  holds: Permission[];
  /**
   * The open asks on the card that they may answer, by their ids, in that order.
   */
  answers: AskId[];
}

/**
 * A role, by its id: the default roles' today, and an organisation's own later. A role is an object of the policy, so its id is an object's id: a slug of lower-case letters, digits and hyphens, beginning with a letter and ending with a letter or a digit, 63 characters at most. It is a type of its own, so that a role's id is never taken for a board's.
 */
export type RoleId = string;

/**
 * One thing that may be done, named once as a noun and a verb, as `card.accept`. The program's list is closed, and every check of it is matched in full; it is published as a set that may grow. A reader that meets a permission that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `card.read`: Read a card, its log and its open words. `card.create`: Create a card on a board. A create that takes the card asks `card.take` too, and one that names tags asks for each what adding that tag asks. `card.comment`: Comment on a card. `card.edit`: Edit a card's title, type or priority. `card.move`: Move a card from one column to another. A move that means another act, by anyone but a turn, asks that act's permission in place of this one: the move of a card into dropped by its reporter or its owner, from any role, withdraws it and asks `card.withdraw`; any other move into dropped out of a role that waits for a yes declines it and asks `card.decline`; any other move into done or dropped closes it and asks `card.close`; a move into waiting to start out of a role that waits for a yes accepts it and asks `card.accept`. A turn's move asks this one whatever its target, also into done, where it closes the card. `card.take`: Take a card from the program, and hand it back. Whoever holds it from a laptop hands back what that laptop's own person took, and nothing else. `card.assign`: Name a card's engineer or its owner. `card.tag`: Add or remove a tag that the policy does not declare, or remove one that the card carries and that is not in effect; and, from anywhere but a laptop, add or remove any other whose `set_by` names whoever does it; but for `paused`, which `card.pause` alone moves. `card.close`: Close a card, done or dropped with its reason. `card.reopen`: Reopen a closed card. Whoever holds it from a laptop reopens what that laptop's own person closed, and nothing else. `card.own`: Be named a card's owner. `card.answer`: Answer a question put on a card. An answer that settles another sort of ask asks that act's permission in place of this one. `card.split`: Split a card into pieces, each a card of its own. `card.note`: Write a note on a card. `card.link`: Link a card to something outside it, or remove a link. `card.attach`: Attach a file to a card. `card.ask`: Put an ask on a card, or withdraw one. `card.check`: Set a check on a card. The check `signoff` asks `card.signoff` in place of this one. `card.proof`: Give a card's proof, one's word on what ran on its change. `card.accept`: Accept a card's brief, so that its work may begin. `card.decline`: Decline a card, so that it is not done. `card.waive`: Waive a check, with a reason. `card.raise`: Raise the spending limit of a card or a project. `card.pause`: Pause a card or a project, and resume it. Whoever holds it from a laptop resumes what that laptop's own person alone paused, and nothing else. `card.redact`: Blank a text everywhere it was copied. `card.tag_guarded`: Add or remove a tag that the policy declares, but for `paused`, which `card.pause` alone moves, where its `set_by` does not name whoever does it, or from a laptop; but to remove one that the card carries and that is not in effect asks `card.tag`. `card.verdict`: Give a trial's verdict. `card.pass`: Send on an agent's words that were held for a member. `card.signoff`: Sign off a card's change. `card.withdraw`: Withdraw a card. `plan.brief`: Write a new revision of a card's brief or of a project's plan. `plan.accept`: Accept a revision of a project's plan. `plan.sign`: Sign a project's milestone. `private.read`: Read a card's private words. `transcript.read`: Read a session's transcript. `lake.read`: Read the lake's tables. `lake.read_fenced`: Read the lake's tables that are fenced. `lake.manage`: Configure the organisation's lake. `board.read`: Read a board and the cards on it. `board.manage`: Configure a board's own object. `channel.manage`: Configure a board's channels. `channel.pause`: Pause a channel, and resume it. `webhook.manage`: Configure a board's webhooks. `grant.give`: Give a grant. `grant.revoke`: Revoke a grant. `policy.read`: Read the organisation's policy. `policy.write`: Write the organisation's policy. `repository.read`: Read the organisation's repositories. `repository.manage`: Configure the organisation's repositories. `pool.read`: Read the organisation's pools. `pool.manage`: Configure the organisation's pools. `installation.read`: Read the organisation's installations. `installation.manage`: Configure the organisation's installations. `extension.read`: Read the organisation's extensions. `extension.manage`: Configure the organisation's extensions. `automation.read`: Read the organisation's automations. `automation.manage`: Configure the organisation's automations. `credential.read`: Read the organisation's model credentials. `credential.manage`: Configure the organisation's model credentials. `secret.read`: Read the organisation's secrets, never their values. `secret.manage`: Configure the organisation's secrets. `member.read`: Read the organisation's members. `member.manage`: Configure the organisation's members. `token.read`: Read the organisation's tokens, never their texts. `token.manage`: Make and end the organisation's tokens. `settings.read`: Read the organisation's settings. `settings.manage`: Configure the organisation's settings. `org.pause`: Pause the whole organisation, and resume it. `org.merges`: Say whether the organisation's changes need a person's sign-off to merge. `audit.read`: Read the organisation's audit.
 */
export type Permission = string;

/**
 * Each value of `Permission` that its contract knows.
 */
export const PERMISSION_VALUES = [
  "card.read",
  "card.create",
  "card.comment",
  "card.edit",
  "card.move",
  "card.take",
  "card.assign",
  "card.tag",
  "card.close",
  "card.reopen",
  "card.own",
  "card.answer",
  "card.split",
  "card.note",
  "card.link",
  "card.attach",
  "card.ask",
  "card.check",
  "card.proof",
  "card.accept",
  "card.decline",
  "card.waive",
  "card.raise",
  "card.pause",
  "card.redact",
  "card.tag_guarded",
  "card.verdict",
  "card.pass",
  "card.signoff",
  "card.withdraw",
  "plan.brief",
  "plan.accept",
  "plan.sign",
  "private.read",
  "transcript.read",
  "lake.read",
  "lake.read_fenced",
  "lake.manage",
  "board.read",
  "board.manage",
  "channel.manage",
  "channel.pause",
  "webhook.manage",
  "grant.give",
  "grant.revoke",
  "policy.read",
  "policy.write",
  "repository.read",
  "repository.manage",
  "pool.read",
  "pool.manage",
  "installation.read",
  "installation.manage",
  "extension.read",
  "extension.manage",
  "automation.read",
  "automation.manage",
  "credential.read",
  "credential.manage",
  "secret.read",
  "secret.manage",
  "member.read",
  "member.manage",
  "token.read",
  "token.manage",
  "settings.read",
  "settings.manage",
  "org.pause",
  "org.merges",
  "audit.read",
] as const;

/**
 * A value of `Permission` that its contract knows.
 */
export type KnownPermission = (typeof PERMISSION_VALUES)[number];

/**
 * Whoever a card names, with their name and their parts on it.
 */
export interface OnCard {
  /**
   * Their actor, as the card names them.
   */
  actor: ActorId;
  /**
   * Their name. Absent where the policy in force lists no person of that actor.
   */
  name?: string;
  /**
   * Their parts on the card, in one order: reporter, engineer, owner, creator, holder. Empty for whoever only wrote on it, or settled or set something there.
   */
  parts: Part[];
}

/**
 * What a person is to a card, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `reporter`: Asked for it. `engineer`: Answers for its work. `owner`: Answers for what it asks, and for whether the outcome is right. `creator`: Created it. `holder`: Holds it, so that no agent acts on it.
 */
export type Part = string;

/**
 * Each value of `Part` that its contract knows.
 */
export const PART_VALUES = [
  "reporter",
  "engineer",
  "owner",
  "creator",
  "holder",
] as const;

/**
 * A value of `Part` that its contract knows.
 */
export type KnownPart = (typeof PART_VALUES)[number];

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
