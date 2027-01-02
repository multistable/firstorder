// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/organisation-state.json`, and never by hand, by:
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
  result: OrganisationState;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

/**
 * How an organisation stands, as whoever may read its boards is told it.
 */
export interface OrganisationState {
  /**
   * Its pause, while it is paused. Absent while it is not.
   */
  paused?: StandingPause;
  /**
   * Whether the policy in force names a repository; not whether the forge's app reaches it.
   */
  has_repository: boolean;
  /**
   * Whether a turn of any card was ever begun.
   */
  had_turn: boolean;
}

/**
 * The pause of an organisation, while it stands.
 */
export interface StandingPause {
  /**
   * Since when.
   */
  since: Time;
  /**
   * Who paused it.
   */
  by: ActorId;
  /**
   * Their name, as the policy in force writes it. Absent where it lists nobody of that actor.
   */
  name?: string;
  /**
   * Why, in their own words. Absent where they gave no reason.
   */
  reason?: string;
  /**
   * That the reason holds hidden text. Absent where it holds none.
   */
  reason_hides?: boolean;
  /**
   * How many turns have an attempt that a pool claimed and that is not known to be gone yet.
   */
  stopping: number;
}

/**
 * An instant, written in RFC 3339 and in UTC.
 */
export type Time = string;

/**
 * An actor's id: a person's, an agent's, an automation's or the platform's.
 */
export type ActorId = string;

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
