// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/deliveries.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type { Class, Code, Refusal } from "./refusal.ts";

export type { Class, Code, Refusal };

/**
 * What the endpoint that the forge sends its deliveries to answers, each a definition: `ReceiveAnswered`, the whole answer of a delivery that the program took, which says what became of it, beside `Refused`, that of one that it refused.
 */
export interface Deliveries {
  [k: string]: unknown;
}

/**
 * What the forge is answered of a delivery that it signed and that the program took: what became of it, and nothing of what it holds.
 */
export interface DeliveryAnswer {
  /**
   * What became of the delivery.
   */
  outcome: DeliveryOutcome;
}

/**
 * What became of a delivery (of the forge) that the program took. Sent again as it is, none would come out better, so the forge is told of each that it was taken. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `kept`: It names a pull, and its organisation's inbox holds it: it was put there now, or when it was sent before. `no_pull`: Nothing of it is kept, since nothing would act on it: it says nothing of a pull, or it is for no installation of the program's app. `unreadable`: Nothing of it is kept, since its body does not read: it is no JSON object, or lacks a field that what it says needs, or holds one in another form.
 */
export type DeliveryOutcome = string;

/**
 * Each value of `DeliveryOutcome` that its contract knows.
 */
export const DELIVERY_OUTCOME_VALUES = [
  "kept",
  "no_pull",
  "unreadable",
] as const;

/**
 * A value of `DeliveryOutcome` that its contract knows.
 */
export type KnownDeliveryOutcome = (typeof DELIVERY_OUTCOME_VALUES)[number];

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
 * The answer of a command that did what was asked.
 */
export interface ReceiveAnswered {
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
  result: DeliveryAnswer;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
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
