// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/dev-guards.json`, and never by hand, by:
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
  result: Guards;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

/**
 * What guards each repository that was asked of: the result where one of them was read at least, and the `details` of the refusal where none was.
 */
export interface Guards {
  /**
   * When it looked, by the clock of the machine that ran it.
   */
  at: Time;
  /**
   * Each repository, in the order asked. One that was not read keeps no other from being told.
   */
  repositories: RepositoryGuards[];
}

/**
 * An instant, written in RFC 3339 and in UTC.
 */
export type Time = string;

/**
 * What guards one repository.
 */
export interface RepositoryGuards {
  /**
   * The repository, as it was asked of.
   */
  repository: RepositoryName;
  /**
   * What was found, a line for each thing, one at least: those of its default branch, and then those of its workflows.
   */
  lines: GuardLine[];
}

/**
 * A repository, as `owner/name`: two parts, neither empty, with no space and no other `/`.
 */
export type RepositoryName = string;

/**
 * One thing that was found of a repository's guards.
 */
export interface GuardLine {
  /**
   * How it stands.
   */
  level: LineLevel;
  /**
   * What was found, in words.
   */
  says: string;
  /**
   * What to change where something is to be changed, or what to look at by hand where it is not known, in words. Absent where there is neither.
   */
  mend?: string;
}

/**
 * How a thing that was looked at stands, as `doctor` and `dev guards` each say it, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `ok`: It is as it should be. `warn`: It works, and somebody should look at it. `fail`: It is at fault. `not_known`: What decides it could not be read, or was not judged, which is no sign that all is well.
 */
export type LineLevel = string;

/**
 * Each value of `LineLevel` that its contract knows.
 */
export const LINE_LEVEL_VALUES = [
  "ok",
  "warn",
  "fail",
  "not_known",
] as const;

/**
 * A value of `LineLevel` that its contract knows.
 */
export type KnownLineLevel = (typeof LINE_LEVEL_VALUES)[number];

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
