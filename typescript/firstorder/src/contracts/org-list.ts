// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/org-list.json`, and never by hand, by:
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
  result: Organisations;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

/**
 * What `org list` answers: the organisations that the database keeps, by ascending id, at most [`Organisations::MOST`] of them.
 */
export interface Organisations {
  /**
   * The organisations, by ascending id.
   */
  organisations: KeptOrganisation[];
  /**
   * The last id listed, where the database keeps organisations after it: `--after` it lists the next. Absent where none is left.
   */
  after?: OrganisationId;
}

/**
 * One organisation that the database keeps.
 */
export interface KeptOrganisation {
  /**
   * Its id.
   */
  id: OrganisationId;
  /**
   * When it was made.
   */
  made: Time;
  /**
   * When it was removed, after which its id is never given again. Absent where it was not.
   */
  removed?: Time;
}

/**
 * An organisation, by its id: a lower-case letter, then 1 to 38 lower-case letters, digits or hyphens. It holds no underscore, so that a text whose parts an underscore sets off can hold it.
 */
export type OrganisationId = string;

/**
 * An instant, written in RFC 3339 and in UTC.
 */
export type Time = string;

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
