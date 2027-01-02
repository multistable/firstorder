// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/committed.json`, and never by hand, by:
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
  result: Committed;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

/**
 * What a committed command wrote: the card that it acted on, the card's revision after it, and the `seq` of each line that it wrote, in their order.
 */
export interface Committed {
  /**
   * The card that the command acted on.
   */
  card: CardId;
  /**
   * The card's revision after the command: how many lines the card has.
   */
  revision: number;
  /**
   * The `seq` of each line that the command wrote, in their order.
   */
  seqs: Seq[];
  /**
   * That the words of the command are held, in a sentence for the agent that sent them: they are kept private, for the card's engineer, and the command is done. Absent where they are kept as they were sent, and of a note, which is held too and waits for nobody.
   */
  held?: string;
  /**
   * What stands of the card's asks once the command passed held words on, in a sentence for whoever sent it: that the ask to pass them on is settled, and whether another ask on the card still waits, or that the card is closed. Absent of any other command.
   */
  passed?: string;
}

/**
 * A card's id.
 */
export type CardId = string;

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
