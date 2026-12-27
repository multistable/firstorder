// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/listing.json`, and never by hand, by:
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
  result: Listing;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

/**
 * What the program answers when it is run with no command's words, and what a group (of commands) answers alone: each group and each command that it holds, listed once, the lowest level first. A level is listed whole or not at all: the lowest always, and each above it while the listing holds twelve at most; `--detail full` lists every one. A search answers it too, with each command that fits what it was asked, the best first whatever its level, twelve at most.
 */
export interface Listing {
  /**
   * Each group and each command listed, the lowest level first; of a search, each command that fits, the best first.
   */
  listed: Listed[];
  /**
   * How many more there are: 0 where none is left out. `--detail full` lists them, but for a search's, which a search in other words may find.
   */
  more: number;
}

/**
 * One group (of commands) or one command of a listing: a group, which `commands` counts, or a command, which `says` tells.
 */
export interface Listed {
  /**
   * The words that a caller types after the program's name to list the group, or to run the command.
   */
  words: string;
  /**
   * Who meets it first; a group's is the lowest of its commands'.
   */
  level: Level;
  /**
   * What the command does, in one sentence. Absent for a group.
   */
  says?: string;
  /**
   * How many commands the group holds. Absent for a command.
   */
  commands?: number;
}

/**
 * Who meets a command first, from 0 to 3: 0, one person on one machine; 1, one person on a real repository; 2, a team; 3, those who run the program and study it. The listing of the program or of a group shows the lowest level first, and no level before a lower one, so that a reader meets nothing of a higher level before a lower one.
 */
export type Level = number;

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
