// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/smoke.json`, and never by hand, by:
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
  result: Smoke;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

/**
 * What `smoke` answers once its card's walk is whole.
 */
export interface Smoke {
  /**
   * The card that the command created, and closed.
   */
  card: CardId;
  /**
   * The card's turn that was walked: its first.
   */
  turn: TurnNumber;
  /**
   * The turn's attempt that was walked: its first.
   */
  attempt: AttemptNumber;
  /**
   * The pool that claimed the attempt, which is the one that the command named.
   */
  pool: Id;
  /**
   * Each step, in the walk's order.
   */
  steps: Walked[];
}

/**
 * A card's id.
 */
export type CardId = string;

/**
 * The number of a turn on its card, from 1. A turn with a greater number began later.
 */
export type TurnNumber = number;

/**
 * The number of an attempt at its turn, from 1. Each attempt after the first has the number after the one before it.
 */
export type AttemptNumber = number;

/**
 * An object's id: a slug that its maker chooses and that never changes, of lower-case letters, digits and hyphens, beginning with a letter and ending with a letter or a digit, 63 characters at most.
 */
export type Id = string;

/**
 * A step that a card's walk took: the line of the log that says it, and when that line was written.
 */
export interface Walked {
  /**
   * The step.
   */
  step: Step;
  /**
   * The number of the line that says it.
   */
  seq: Seq;
  /**
   * How many milliseconds after the card's creation the line was written, by the database's clock.
   */
  after_ms: number;
}

/**
 * A step of a card's walk, from the card's creation to the end of its turn and its close, in the order that `smoke` waits for them, from a set that may grow. A line of the log says each, and nothing else passes it. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `created`: The card was created. `begun`: The engine began the card's first turn. `claimed`: The pool that the command named claimed the turn's first attempt. `started`: That attempt was heard to run. `ended`: The turn ended completed, by that attempt, with nothing spent. `closed`: The command closed the card.
 */
export type Step = string;

/**
 * Each value of `Step` that its contract knows.
 */
export const STEP_VALUES = [
  "created",
  "begun",
  "claimed",
  "started",
  "ended",
  "closed",
] as const;

/**
 * A value of `Step` that its contract knows.
 */
export type KnownStep = (typeof STEP_VALUES)[number];

/**
 * A line's number in the whole log, from 1 to 2^53 − 1, the greatest whole number that every reader of JSON holds exactly. A line with a greater number was written later.
 */
export type Seq = number;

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
 * How far a walk came that failed: the `details` of the refusal `smoke_failed`.
 */
export interface Unfinished {
  /**
   * The card that the command created.
   */
  card: CardId;
  /**
   * Each step that was seen, in the walk's order.
   */
  steps: Walked[];
  /**
   * The number of the line by which the command closed the card, as the server answered it. Absent where the server did not answer that it closed the card, which may be open still.
   */
  closed?: Seq;
}
