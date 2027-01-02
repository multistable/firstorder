// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/tokens.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type { Class, Code, Refusal } from "./refusal.ts";

export type { Class, Code, Refusal };

/**
 * What the endpoints of an organisation's tokens answer, each a definition: `ListAnswered`, the whole answer of a page of them, and `EndAnswered`, that of the end of one, beside `Refused`, that of a request that was refused. Neither holds a token's text.
 */
export interface Tokens {
  [k: string]: unknown;
}

/**
 * One page of a list, 100 of its things at the most: what it lists, how many that is, how many there are in all, whether it was cut, where the next one begins and, where it was cut or lists nothing, what to know of the rest.
 */
export interface Page {
  /**
   * What it lists, in the list's own order: the list's first things, or those after the one that its caller named.
   */
  items: TokenView[];
  /**
   * How many it lists.
   */
  count: number;
  /**
   * How many there are in all, with those that it leaves out.
   */
  total: number;
  /**
   * Whether it was cut: whether more stand after the last that it lists.
   */
  truncated: boolean;
  /**
   * After which thing the next page begins, where more stand after the last that it lists: what its reader gives as `after`, as it stands here, to read on. Absent from the last page, and from each page of a list that takes no `after`.
   */
  after?: string;
  /**
   * Where the page was cut, what to know of the rest, and where it is empty, what was read, in one sentence. Absent from every other page.
   */
  guidance?: string;
}

/**
 * A token as the list of the tokens tells of it, and as the end of one answers it. Nothing in it opens anything: its text was shown once, as it was made.
 */
export interface TokenView {
  /**
   * Its id, by which it is ended.
   */
  id: TokenId;
  /**
   * Its type.
   */
  type: TokenType;
  /**
   * Whose it is, by their actor's id. Absent for a pool's, which is no actor's.
   */
  actor?: ActorId;
  /**
   * The pool whose it is, by the pool's id. Absent for any other.
   */
  pool?: Id;
  /**
   * When it was made.
   */
  made: Time;
  /**
   * When it ends, from when on it opens nothing. For one that was ended before its time, when it was.
   */
  ends: Time;
}

/**
 * A token's id, which the store draws at random as it keeps the token, and by which whoever lists the tokens or ends one names it. It opens nothing, and nothing of the token is read from it.
 */
export type TokenId = string;

/**
 * The type (of a token): whom a token is given to, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `laptop`: A person's own machine, which acts as that person. `pool`: A pool, whose runner (of a pool) shows it. `automation`: An automation: a program of the organisation's own, such as its CI, which acts as itself.
 */
export type TokenType = string;

/**
 * Each value of `TokenType` that its contract knows.
 */
export const TOKEN_TYPE_VALUES = [
  "laptop",
  "pool",
  "automation",
] as const;

/**
 * A value of `TokenType` that its contract knows.
 */
export type KnownTokenType = (typeof TOKEN_TYPE_VALUES)[number];

/**
 * An actor's id: a person's, an agent's, an automation's or the platform's.
 */
export type ActorId = string;

/**
 * An object's id: a slug that its maker chooses and that never changes, of lower-case letters, digits and hyphens, beginning with a letter and ending with a letter or a digit, 63 characters at most.
 */
export type Id = string;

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
 * The answer of a command that did what was asked.
 */
export interface ListAnswered {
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
  result: Page;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

/**
 * The answer of a command that did what was asked.
 */
export interface EndAnswered {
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
  result: TokenView;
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
