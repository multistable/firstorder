// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/cards-page.json`, and never by hand, by:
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
  result: CardsPage;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

/**
 * A page of a list of cards, the newest first, and beside it the count of each column, over every card that its reader reads and that its filters leave, whichever page is read, and whatever role the page is narrowed to.
 */
export interface CardsPage {
  /**
   * What it lists, in the list's own order: the list's first things, or those after the one that its caller named.
   */
  items: ListedCard[];
  /**
   * How many it lists.
   */
  count: number;
  /**
   * How many there are in all, with those that it leaves out.
   */
  total: number;
  /**
   * Whether it was cut: whether more stand after the last that it lists.
   */
  truncated: boolean;
  /**
   * After which thing the next page begins, where more stand after the last that it lists: what its reader gives as `after`, as it stands here, to read on. Absent from the last page, and from each page of a list that takes no `after`.
   */
  after?: string;
  /**
   * Where the page was cut, what to know of the rest, and where it is empty, what was read, in one sentence. Absent from every other page.
   */
  guidance?: string;
  /**
   * The count of each role that a card stands in, by the role's name. A role that none stands in is not said.
   */
  columns: ColumnCount[];
}

/**
 * A card as a list tells it, folded from its lines: what a reader finds it by and sees of it before they read it whole.
 */
export interface ListedCard {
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
   * The number of the line that created it, by which a list is ordered: a card with a higher one is newer.
   */
  created: Seq;
  /**
   * How many lines of the log are about it.
   */
  revision: number;
  /**
   * Its title.
   */
  title: string;
  /**
   * Whether its title holds hidden text. Absent where it holds none.
   */
  title_hides?: boolean;
  /**
   * Its type. Absent until someone gives it one.
   */
  type?: CardType;
  /**
   * The role of its column.
   */
  role: Role;
  /**
   * Since when it stands in a column of that role.
   */
  since: Time;
  /**
   * Who may act on it.
   */
  holder: Holder;
  /**
   * Who answers for what it asks, and for whether the outcome is right.
   */
  owner: ActorId;
  /**
   * Who asked for it.
   */
  reporter: ActorId;
  /**
   * Who answers for its work. Absent until someone is given it.
   */
  engineer?: ActorId;
  /**
   * The ids of its tags, in their order.
   */
  tags: TagId[];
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
 * A line's number in the whole log, from 1 to 2^53 − 1, the greatest whole number that every reader of JSON holds exactly. A line with a greater number was written later.
 */
export type Seq = number;

/**
 * The name of a type of card, which a board's policy declares.
 */
export type CardType = string;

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
 * An instant, written in RFC 3339 and in UTC.
 */
export type Time = string;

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
 * An actor's id: a person's, an agent's, an automation's or the platform's.
 */
export type ActorId = string;

/**
 * A tag's id, by which the policy declares the tag and a card carries it: a slug, in the form of every object's id, that names one tag in the whole organisation. A tag that the policy does not declare has an id of the same form, since the policy may declare it later, and it is then the same tag.
 */
export type TagId = string;

/**
 * How many cards of a list stand in the columns of one role, and since when the oldest does.
 */
export interface ColumnCount {
  /**
   * The role of the columns.
   */
  role: Role;
  /**
   * How many cards stand there, one at the least.
   */
  cards: number;
  /**
   * Since when the one that has stood there longest does.
   */
  oldest: Time;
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

export interface HolderProgram {}

export interface HolderPerson {
  /**
   * The person.
   */
  actor: ActorId;
}

export interface HolderNoOne {}
