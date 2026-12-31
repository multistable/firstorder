// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/dev-replay.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type * as refusal from "./refusal.ts";
import type { Class, Code } from "./refusal.ts";

export type { Class, Code };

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
  result: Replayed;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

/**
 * What `dev replay` answers of a database whose every card folds as kept and whose every log's chain holds: how many organisations it read, and, over all of them, how many cards it folded, how many lines it read, and how many cards it left unfolded, since each holds a line of a newer program. Each count is at most 2^53 − 1, as a line's number is.
 */
export interface Replayed {
  /**
   * How many organisations it read: each that access lists, those removed among them, and each other whose head says that its log holds a line.
   */
  organisations: number;
  /**
   * How many cards it folded.
   */
  cards: number;
  /**
   * How many lines it read.
   */
  lines: number;
  /**
   * How many cards it left unfolded, since each holds a line of a kind or a shape that this program does not know.
   */
  newer: number;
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

export type Refusal = refusal.Refusal;

/**
 * A card as kept that differs from the fold of its lines, as a replay names it.
 */
export interface DriftedCard {
  /**
   * Its organisation.
   */
  organisation: OrganisationId;
  /**
   * Its id.
   */
  card: CardId;
}

/**
 * An organisation, by its id: a lower-case letter, then 1 to 38 lower-case letters, digits or hyphens. It holds no underscore, so that a text whose parts an underscore sets off can hold it.
 */
export type OrganisationId = string;

/**
 * A card's id.
 */
export type CardId = string;

/**
 * A log whose chain is broken, as a replay names it: the first line where it is, and how, and nothing else that the log holds. No line after that one is judged.
 */
export interface BrokenChain {
  /**
   * The organisation whose log it is.
   */
  organisation: OrganisationId;
  /**
   * The number of the first line where the chain is broken.
   */
  seq: Seq;
  /**
   * How it is broken there.
   */
  how: HowBroken;
}

/**
 * A line's number in the whole log, from 1 to 2^53 − 1, the greatest whole number that every reader of JSON holds exactly. A line with a greater number was written later.
 */
export type Seq = number;

/**
 * How a log's chain is broken at a line, from a set that may grow. What a reader does with one that it does not know: takes the chain for broken at that line, and reports it as it came. Known values: `number`: The line's number is not the one after that of the line before it, or 1 where it starts the log: a line is missing before it. `prev`: The digest that the line carries of the line before it is not that line's. `digest`: The digest that the line carries of itself is not that of what it says. `unreadable`: The line's row holds a value that no line has. `head`: Every line that the log holds fits the one before it, and the last of them is not the one that the log's head names: a line was taken from the log's end, or its head was moved. The line named is the first that only one of the two reaches.
 */
export type HowBroken = string;

/**
 * Each value of `HowBroken` that its contract knows.
 */
export const HOW_BROKEN_VALUES = [
  "number",
  "prev",
  "digest",
  "unreadable",
  "head",
] as const;

/**
 * A value of `HowBroken` that its contract knows.
 */
export type KnownHowBroken = (typeof HOW_BROKEN_VALUES)[number];

/**
 * A line that does not read, as a replay names it: which it is, and nothing else that its row holds.
 */
export interface UnreadLine {
  /**
   * The organisation whose log holds it.
   */
  organisation: OrganisationId;
  /**
   * Its number in that log. Absent where its row holds none that a line has.
   */
  seq?: Seq;
  /**
   * The card that it is about. Absent from a line about the organisation.
   */
  card?: CardId;
  /**
   * Its kind, as `events.json` lists the kinds, which may grow.
   */
  kind: string;
}

/**
 * What a replay found: its counts, each card as kept that differs from the fold of its lines, each log whose chain is broken, and each line that does not read. Where it found a card, a log or a line, it is the `details` of the refusal: `drifted` where every line reads, and `bug` where one does not.
 */
export interface ReplayFound {
  /**
   * How many organisations it read: each that access lists, those removed among them, and each other whose head says that its log holds a line.
   */
  organisations: number;
  /**
   * How many cards it folded.
   */
  cards: number;
  /**
   * How many lines it read.
   */
  lines: number;
  /**
   * How many cards it left unfolded, since each holds a line of a kind or a shape that this program does not know.
   */
  newer: number;
  /**
   * Each card as kept that differs from the fold of its lines, in the order of their organisations' ids and then of their own. Absent where none does.
   *
   * @minItems 1
   */
  drifted?: [DriftedCard, ...DriftedCard[]];
  /**
   * Each log whose chain is broken, by the first line where it is, in the order of their organisations' ids. A log with a row whose number is none that a line has is not among them, since its chain is not judged: that row is among the lines that do not read. Absent where no chain that was judged is broken.
   *
   * @minItems 1
   */
  broken?: [BrokenChain, ...BrokenChain[]];
  /**
   * Each line that does not read, in the order of their organisations' ids and then of their numbers, as the rows hold them. The card of one is left unfolded, and is not among the cards folded. Absent where every line reads.
   *
   * @minItems 1
   */
  unread?: [UnreadLine, ...UnreadLine[]];
}
