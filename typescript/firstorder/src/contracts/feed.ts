// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/feed.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type { Class, Code, Refusal } from "./refusal.ts";

export type { Class, Code, Refusal };

/**
 * What a request for the feed is answered: the lines of a page, each on a line of its own, or one refusal alone.
 */
export type FeedAnswer = FeedLine | Refused;

/**
 * One line of a page of the feed, from a set that may grow, written as one field named for the case. A reader that meets a field that it does not know keeps the object as it came, and decides nothing on it until a newer release knows it.
 */
export interface FeedLine {
  /**
   * A line of the log, as its reader may see it.
   */
  item?: FeedItem;
  /**
   * The page's last line, which says why it ended. An answer that breaks off before it is not whole.
   */
  end?: FeedEnd;
}

/**
 * A line of the log, as its reader may see it: whole, as an entry is written; without its payload, where it holds private words that the reader may not see; or by its number, its card and its kind alone, where it is a line that the program does not read, since it does not know it or its text is spoilt.
 */
export interface FeedItem {
  /**
   * The line's number in the whole log, which orders every line.
   */
  seq: Seq;
  /**
   * The card that the line is about. Absent from a line about the organisation.
   */
  card?: CardId;
  /**
   * The card's revision after the line. Absent from a line about the organisation, and from one that the program does not read, since it does not know it or its text is spoilt.
   */
  revision?: number;
  /**
   * When the line was written, by the database's clock. Absent from a line that the program does not read, since it does not know it or its text is spoilt.
   */
  at?: Time;
  /**
   * Who did what the line says. Absent from a line that the program does not read, since it does not know it or its text is spoilt.
   */
  actor?: ActorId;
  /**
   * Through which door the act came. Absent from a line that the program does not read, since it does not know it or its text is spoilt.
   */
  via?: Via;
  /**
   * What happened, as `events.json` lists the kinds, which may grow.
   */
  kind: string;
  /**
   * The kind's own fields, as the definition of `events.json` named for the kind says. Absent where the line holds private words that this reader may not see, or may hold some and the program cannot read its card, and from a line that the program does not read, since it does not know it or its text is spoilt.
   */
  payload?: {
    [k: string]: unknown;
  };
  /**
   * Whom the private words that this reader may not see are for. Absent from every other line, and where the program cannot read the line's card.
   */
  to?: Addressee;
  /**
   * The number of the policy that judged the act. Absent from a line that the program does not read, since it does not know it or its text is spoilt.
   */
  policy?: PolicyNumber;
  /**
   * The `seq` of the line that led to this one. Absent from a line that no other line led to, and from one that the program does not read, since it does not know it or its text is spoilt.
   */
  cause?: Seq;
}

/**
 * A line's number in the whole log, from 1 to 2^53 − 1, the greatest whole number that every reader of JSON holds exactly. A line with a greater number was written later.
 */
export type Seq = number;

/**
 * A card's id.
 */
export type CardId = string;

/**
 * An instant, written in RFC 3339 and in UTC.
 */
export type Time = string;

/**
 * An actor's id: a person's, an agent's, an automation's or the platform's.
 */
export type ActorId = string;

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
 * The number of a policy that the install took, from 1. A policy with a greater number was taken later.
 */
export type PolicyNumber = number;

/**
 * The end of a page of the feed.
 */
export interface FeedEnd {
  /**
   * Why the page ended.
   */
  why: FeedWhy;
  /**
   * How far the log was read for this page, as a line's number, after which the next page is asked for: the last line read, whether it was shown or passed over; where no line was read, the `after` that the request named; and, of a page of one card that ended for `closed`, how far the whole log had come, where that is further. It says nothing of what the log holds. Absent where the request named no line and the log holds none.
   */
  after?: Seq;
  /**
   * Whoever did what an item of the page says and has a name, each once, in the order of their actors' ids. Absent where none of them has one, and from the answer of an earlier program, which did not say.
   */
  people?: NamedActor[];
}

/**
 * Why a page of the feed ended, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `limit`: The page holds as many items as a page may, or as many lines were read for it as may be for one, and lines may stand past them. `closed`: The log held no more for this reader when it was read. It says nothing of a card that is closed, nor of a board that is.
 */
export type FeedWhy = string;

/**
 * Each value of `FeedWhy` that its contract knows.
 */
export const FEED_WHY_VALUES = [
  "limit",
  "closed",
] as const;

/**
 * A value of `FeedWhy` that its contract knows.
 */
export type KnownFeedWhy = (typeof FEED_WHY_VALUES)[number];

/**
 * Whoever acted in a line of the feed, with their name.
 */
export interface NamedActor {
  /**
   * Their actor, as the line names them.
   */
  actor: ActorId;
  /**
   * Their name, as the policy in force gives it.
   */
  name: string;
}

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
