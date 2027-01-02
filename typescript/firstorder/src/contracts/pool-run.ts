// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/pool-run.json`, and never by hand, by:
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
  result: PoolRan;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

/**
 * What `pool run` answers once a signal has had its runner (of a pool) retire.
 */
export interface PoolRan {
  /**
   * How the runner ended.
   */
  ended: RunnerEnd;
}

/**
 * How a runner (of a pool) ended that was asked to, from a set that may grow. What its pool holds runs on either way, for the runner that takes its place to find. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `retired`: The server took its `retire`: the pool has no active runner until another registers. `retired_unheard`: Nothing answered its `retire`, or the server failed at it, and it was made once: the pool may have this one for its active runner still, until another registers.
 */
export type RunnerEnd = string;

/**
 * Each value of `RunnerEnd` that its contract knows.
 */
export const RUNNER_END_VALUES = [
  "retired",
  "retired_unheard",
] as const;

/**
 * A value of `RunnerEnd` that its contract knows.
 */
export type KnownRunnerEnd = (typeof RUNNER_END_VALUES)[number];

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
