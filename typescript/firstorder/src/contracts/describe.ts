// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/describe.json`, and never by hand, by:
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
  result: Description;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

/**
 * What the program says of itself.
 */
export interface Description {
  /**
   * The program's name.
   */
  name: string;
  /**
   * The program's version.
   */
  version: string;
  /**
   * The rows that the program's code is laid out in, from the top down. One is listed before it has code.
   */
  rows: Row[];
  /**
   * The contexts that the program is designed in, from the top down. One is listed before it has code.
   */
  contexts: Context[];
  /**
   * The layers that each context's code is laid out in, from the top down. One is listed before it has code. Absent from the answer of an older program.
   */
  layers?: Layer[];
}

/**
 * A folder of crates that import only from the rows below it. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `hosts`: The program: it puts the parts together, and decides nothing. `desks`: The providers, a crate each, and the code that they share. A provider is an outside system where a board's people are met, which the program hears and tells. `connectors`: No crate stands in this row any longer: it is kept because it was published. `pages`: No crate stands in this row any longer: it is kept because it was published. `cli`: The commands, the typed client, and the programs of a pool: its runner, a turn's host and its egress. `contexts`: The five contexts: the parts that decide, each with its own words. `mechanisms`: Closed languages and their readers, which know no word of the program. `wire`: The published language: every shape that leaves the program. `utils`: Helpers that decide nothing and know no part of the program. Each crate does one thing.
 */
export type Row = string;

/**
 * A part of the program that decides, with its own words and its own code. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `lake`: The analytical store of the work: its files, and the tables published from them. `flow`: What happens next to a piece of work. `landing`: Whether a change may merge, and merging it. `board`: What the work is, and what people decided about it. `access`: Who is asking, and what they may do.
 */
export type Context = string;

/**
 * A level inside a context, whose code imports only from the layers below it. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `api`: What callers come in by. It adapts a transport, and never decides. `processes`: Long coordination that keeps state. `application`: The use cases: they apply what the domain decides, and talk to ports. `infrastructure`: The adapters: they implement the ports, and speak to outside systems. `ports`: The traits that the layers above call and infrastructure implements. `domain`: The pure core: no clock, no network, no file and no randomness.
 */
export type Layer = string;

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
