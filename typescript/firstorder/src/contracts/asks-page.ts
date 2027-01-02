// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/asks-page.json`, and never by hand, by:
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
  result: AsksPage;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

/**
 * A page of what waits for a person, the one put first first, and beside it what is so of the whole list, whichever page is read.
 */
export interface AsksPage {
  /**
   * What it lists, in the list's own order: the list's first things, or those after the one that its caller named.
   */
  items: Waiting[];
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
   * Every board that holds one of the list, by its id, in the order of the ids.
   */
  boards: BoardId[];
  /**
   * The number of the log's last line as the list was read: a page of the feed that begins after it holds what came since. Absent where the caller reads no card, for whom nothing was read.
   */
  place?: Seq;
}

/**
 * What waits for a person, from a set that may grow, written as one field named for the case. A reader that meets a field that it does not know keeps the object as it came, and decides nothing on it until a newer release knows it.
 */
export interface Waiting {
  /**
   * An ask that is not settled, on an open card.
   */
  ask?: ListedAsk;
  /**
   * An ask that is not settled, on an open card, whose line this program does not read: it says where the ask stands, and nothing of what it asks.
   */
  unreadable?: UnreadableAsk;
}

/**
 * An ask as a list tells it: what a person reads to decide, as the line that put it says it now, and the card that it stands on.
 */
export interface ListedAsk {
  /**
   * The number of the line that put it, by which asks of one instant are ordered, and after which a page begins.
   */
  line: Seq;
  /**
   * Its id.
   */
  ask: AskId;
  /**
   * Whom it is for, said of a private ask too.
   */
  to: Addressee;
  /**
   * What sort of question it is. Absent where its words are left out.
   */
  kind?: AskKind;
  /**
   * When it was put.
   */
  asked: Time;
  /**
   * Whether it is private: its words are shown to whom it is for, to whoever asked it and to whoever holds `private.read` on the card's board, and to nobody else.
   */
  private: boolean;
  /**
   * The question, in words. Absent where it is private, and the reader neither asked it, nor is whom it is for, nor holds `private.read` on the card's board; and where it is private and this program does not read some line of its card, when nobody is shown its words, whom it is for among them. Its kind is then absent too, its options are none, and it recommends none.
   */
  question?: string;
  /**
   * Whether its question, or the key or the text of an option of it, holds hidden text. Absent where none does, and where its words are left out.
   */
  put_hides?: boolean;
  /**
   * The answers that it offers. Empty where words answer it, and where its words are left out.
   */
  options: AskOption[];
  /**
   * The option that the asker recommends. Absent where it recommends none, and where its words are left out.
   */
  recommend?: OptionKey;
  /**
   * The card that it stands on.
   */
  card: AskedCard;
}

/**
 * A line's number in the whole log, from 1 to 2^53 − 1, the greatest whole number that every reader of JSON holds exactly. A line with a greater number was written later.
 */
export type Seq = number;

/**
 * An ask's id.
 */
export type AskId = string;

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
 * An instant, written in RFC 3339 and in UTC.
 */
export type Time = string;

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
 * The card that an ask stands on, as a list of asks tells it: what a person finds it by, and the revision that an answer sent from the list may expect.
 */
export interface AskedCard {
  /**
   * Its id.
   */
  id: CardId;
  /**
   * Its key: its board's prefix, `-`, and its number.
   */
  key: CardKey;
  /**
   * Its title.
   */
  title: string;
  /**
   * Whether its title holds hidden text. Absent where it holds none.
   */
  title_hides?: boolean;
  /**
   * Its board.
   */
  board: BoardId;
  /**
   * Its type. Absent until someone gives it one.
   */
  type?: CardType;
  /**
   * How many lines of the log are about it.
   */
  revision: number;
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
 * An ask that waits and that this program does not read, as a list tells it: where it stands in the list, why nothing is said of what it asks, and the card that it stands on, by which a person finds it.
 */
export interface UnreadableAsk {
  /**
   * The number of the line that put it, by which asks of one instant are ordered, and after which a page begins.
   */
  line: Seq;
  /**
   * Why its line does not read.
   */
  why: UnreadableWhy;
  /**
   * The card that it stands on.
   */
  card: AskedCard;
}

/**
 * Why the line that put an ask does not read, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `newer`: A newer program wrote it: that program, or a later one, reads it. `spoilt`: Its text is spoilt, so that no program reads an ask from it.
 */
export type UnreadableWhy = string;

/**
 * Each value of `UnreadableWhy` that its contract knows.
 */
export const UNREADABLE_WHY_VALUES = [
  "newer",
  "spoilt",
] as const;

/**
 * A value of `UnreadableWhy` that its contract knows.
 */
export type KnownUnreadableWhy = (typeof UNREADABLE_WHY_VALUES)[number];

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
