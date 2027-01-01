// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/caller.json`, and never by hand, by:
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
  result: CallerView;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

/**
 * What the program answers a caller who asks who they are, by the one credential that they showed. It says nothing of anybody else, and nothing of what the caller may do.
 */
export interface CallerView {
  /**
   * The organisation that the credential is of, the only one that it opens.
   */
  organisation: CallersOrganisation;
  /**
   * The caller's sort.
   */
  sort: CallerSort;
  /**
   * The caller's actor, by its id: the person's own, where their laptop calls for them.
   */
  actor: ActorId;
  /**
   * The person's name, as the policy in force gives it to their address. Absent for a person whom that policy does not list, and for an automation, whose actor's id is all that is told of it.
   */
  name?: string;
  /**
   * The person's own email address, as the program keeps it. Absent for an automation, which has none.
   */
  address?: Email;
  /**
   * When the credential ends, as it stands once this is answered: from this instant on it opens nothing. A browser's sign-in ends later where it is used again before, and never later than 30 days after it was made.
   */
  ends: Time;
}

/**
 * The organisation that a caller's credential is of, as a page names it.
 */
export interface CallersOrganisation {
  /**
   * Its id.
   */
  id: OrganisationId;
  /**
   * Its name, as its own settings write it. Absent where they write none, and it goes by its id.
   */
  name?: string;
  /**
   * The time zone in which its working day begins and ends, by its name in the time zone database: the program's own, `UTC`, where its settings write none.
   */
  zone: string;
}

/**
 * An organisation, by its id: a lower-case letter, then 1 to 38 lower-case letters, digits or hyphens. It holds no underscore, so that a text whose parts an underscore sets off can hold it.
 */
export type OrganisationId = string;

/**
 * Which sort of caller a credential makes, from a set that may grow. The words are those by which a line of the log says the door of such a caller. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `page`: A person, signed in from a browser. `laptop`: An agent on a person's own machine, which acts as that person, by their laptop's token. `automation`: An automation: a program of the organisation's own, such as its CI, by its own token.
 */
export type CallerSort = string;

/**
 * Each value of `CallerSort` that its contract knows.
 */
export const CALLER_SORT_VALUES = [
  "page",
  "laptop",
  "automation",
] as const;

/**
 * A value of `CallerSort` that its contract knows.
 */
export type KnownCallerSort = (typeof CALLER_SORT_VALUES)[number];

/**
 * An actor's id: a person's, an agent's, an automation's or the platform's.
 */
export type ActorId = string;

/**
 * A person's email address: a name, one `@` and a place, with no white space and no control character. The case of its letters is kept as it is written. The place needs no dot, so that `ada@localhost` is one.
 */
export type Email = string;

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
