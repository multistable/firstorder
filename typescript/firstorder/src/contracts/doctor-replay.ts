// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/doctor-replay.json`, and never by hand, by:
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
 * What `doctor --replay` answers of a log whose every card folds as kept: how many cards it folded, how many lines it read, and how many cards it left unfolded, since each holds a line of a newer program. Each count is at most 2^53 − 1, as a line's number is.
 */
export interface Replayed {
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
 * A card's id.
 */
export type CardId = string;

/**
 * The `details` of the refusal `drifted`: the replay's counts, under the answer's names, and each card as kept that differs from the fold of its lines, by id.
 */
export interface Drifted {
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
   * Each card as kept that differs from the fold of its lines, by id, in the order of their ids. Never empty.
   *
   * @minItems 1
   */
  drifted: [CardId, ...CardId[]];
}
