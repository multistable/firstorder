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
 * What the program says of itself, and of the command that it is asked about.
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
  /**
   * The command asked about, whole. Absent where none was.
   */
  command?: CommandWhole;
}

/**
 * A folder of crates that import only from the rows below it. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `hosts`: The program: it puts the parts together, and decides nothing. `desks`: The providers, a crate each, and the code that they share. A provider is an outside system where a board's people are met, which the program hears and tells. `connectors`: No crate stands in this row any longer: it is kept because it was published. `pages`: No crate stands in this row any longer: it is kept because it was published. `cli`: The commands, the typed client, and the programs of a pool: its runner, a turn's host and its egress. `contexts`: The five contexts: the parts that decide, each with its own words. `mechanisms`: Closed languages and their readers, which know no word of the program. `http`: How a request over HTTP is read and its answer written, the same for every endpoint. It holds the form alone: it names no context, asks no store and judges no permission. `wire`: The published language: every shape that leaves the program. `utils`: Helpers that decide nothing and know no part of the program. Each crate does one thing.
 */
export type Row = string;

/**
 * Each value of `Row` that its contract knows.
 */
export const ROW_VALUES = [
  "hosts",
  "desks",
  "connectors",
  "pages",
  "cli",
  "contexts",
  "mechanisms",
  "http",
  "wire",
  "utils",
] as const;

/**
 * A value of `Row` that its contract knows.
 */
export type KnownRow = (typeof ROW_VALUES)[number];

/**
 * A part of the program that decides, with its own words and its own code. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `lake`: The analytical store of the work: its files, and the tables published from them. `flow`: What happens next to a piece of work. `landing`: Whether a change may merge, and merging it. `board`: What the work is, and what people decided about it. `access`: Who is asking, and what they may do.
 */
export type Context = string;

/**
 * Each value of `Context` that its contract knows.
 */
export const CONTEXT_VALUES = [
  "lake",
  "flow",
  "landing",
  "board",
  "access",
] as const;

/**
 * A value of `Context` that its contract knows.
 */
export type KnownContext = (typeof CONTEXT_VALUES)[number];

/**
 * A level inside a context, whose code imports only from the layers below it. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `api`: What callers come in by. It adapts a transport, and never decides. `processes`: Long coordination that keeps state. `application`: The use cases: they apply what the domain decides, and talk to ports. `infrastructure`: The adapters: they implement the ports, and speak to outside systems. `ports`: The traits that the layers above call and infrastructure implements. `domain`: The pure core: no clock, no network, no file and no randomness.
 */
export type Layer = string;

/**
 * Each value of `Layer` that its contract knows.
 */
export const LAYER_VALUES = [
  "api",
  "processes",
  "application",
  "infrastructure",
  "ports",
  "domain",
] as const;

/**
 * A value of `Layer` that its contract knows.
 */
export type KnownLayer = (typeof LAYER_VALUES)[number];

/**
 * One command, whole: all that a caller reads of it before running it.
 */
export interface CommandWhole {
  /**
   * The words that a caller types after the program's name to run it.
   */
  words: string;
  /**
   * What running it does, in one sentence.
   */
  says: string;
  /**
   * What it takes after its words, in a phrase that goes on from them, as `and one folder`.
   */
  given: string;
  /**
   * Each word that it takes by place, in their order. Empty where it takes none.
   */
  places: CommandPlace[];
  /**
   * Each flag that it takes, anywhere after its words: once, or, where it is `repeated`, once for each value. `--help`, which every command takes, is not among them. Empty where it takes no other.
   */
  flags: CommandFlag[];
  /**
   * The two of its flags of which a line gives one, and never both. Absent where it has no such flags.
   */
  either?: CommandEither;
  /**
   * What it does to what it reaches.
   */
  effect: Effect;
  /**
   * Whether what it does can be undone.
   */
  reversible: boolean;
  /**
   * Whether it reaches outside the program's own: a system that another runs, or a person.
   */
  external: boolean;
  /**
   * Who meets it first.
   */
  level: Level;
  /**
   * Lines that run it, each whole, the program's name first.
   */
  examples: string[];
}

/**
 * One word that a command takes by place.
 */
export interface CommandPlace {
  /**
   * The name under which an answer gives the word among its arguments, as `card`; words that it gives as a list stand under that name in the plural, as `pulls` for `pull`. A refusal names the place by what the word names, which may be another word, as `role` for `to`.
   */
  name: string;
  /**
   * What the word names, by which a refusal names the place, as `role` for `to`. Absent where it is the `name`.
   */
  what?: string;
  /**
   * Whether a line must give it.
   */
  required: boolean;
  /**
   * Whether a line may give more than one word for it.
   */
  repeated: boolean;
  /**
   * The only values that it takes, in their order. Absent where it takes others.
   */
  valid?: string[];
  /**
   * How it must be written, as `owner/name#number`. Absent where the command's form declares none: the command may still refuse a value that does not read.
   */
  written?: string;
}

/**
 * One flag that a command takes.
 */
export interface CommandFlag {
  /**
   * The flag, as a caller types it, with its two dashes.
   */
  name: string;
  /**
   * Whether the word after it is its value; else it stands alone.
   */
  takes_value: boolean;
  /**
   * Whether a line must give it.
   */
  required: boolean;
  /**
   * Whether a line may give it again, each time with one more value. Absent where a line gives it once.
   */
  repeated?: boolean;
  /**
   * The only values that it takes, in their order. Absent where it takes others, or none.
   */
  valid?: string[];
  /**
   * How its value must be written, as `owner/name#number`. Absent where the command's form declares none: the command may still refuse a value that does not read.
   */
  written?: string;
}

/**
 * Two flags of a command, of which a line gives one, and never both.
 */
export interface CommandEither {
  /**
   * What the two say between them, as an answer prints the one given under `args`.
   */
  name: string;
  /**
   * The first of the two, by its name.
   */
  one: string;
  /**
   * The other, by its name.
   */
  other: string;
}

/**
 * What a command does to what it reaches, said of the worst that it can do. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `reads`: It changes nothing. `writes`: It makes or changes something, and destroys nothing: what it takes away, a later command can add again. `destroys`: It takes away something that no later command can add again.
 */
export type Effect = string;

/**
 * Each value of `Effect` that its contract knows.
 */
export const EFFECT_VALUES = [
  "reads",
  "writes",
  "destroys",
] as const;

/**
 * A value of `Effect` that its contract knows.
 */
export type KnownEffect = (typeof EFFECT_VALUES)[number];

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
