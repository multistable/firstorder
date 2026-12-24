// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/policy-check.json`, and never by hand, by:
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
  result: Checked;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

/**
 * What `policy check` answers of a policy that holds.
 *
 * Two tags *disagree* when a card may not carry both, as one group's or as two values of one key, which is the word's one sense in this language; `tag_conflict`, of the class `conflict`, is the code of the refusal that reports a disagreement at `create` and at `tag`.
 */
export interface Checked {
  /**
   * The policy's files that were read, in the order in which they are read.
   */
  read: PolicyFile[];
  /**
   * Each open card that `policy check` is given, two of whose tags disagree under the policy, a pair of tags to an entry, in the order of the cards' ids and then of the tags' names; empty where none do. A caller sees it empty today, since `policy check` is given no card.
   */
  disagreeing: Disagreeing[];
}

/**
 * A file of the policy, by its name, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `board.toml`: The boards. `people.toml`: The people, the working week and the reminders. `tags.toml`: The declared tags. `repositories.toml`: The repositories that a change may touch, in their order. It may be absent, and then names none.
 */
export type PolicyFile = string;

/**
 * An open card two of whose tags disagree under the policy, and every key that they disagree over.
 */
export interface Disagreeing {
  /**
   * The card.
   */
  card: CardId;
  /**
   * The two tags, in the order of their names.
   *
   * @minItems 2
   * @maxItems 2
   */
  tags: [TagName, TagName];
  /**
   * Every key that they disagree over, each once, in the order of the keys in `tags.toml`: `group`, `route`, `type`, `accept`, `runner`. Never empty.
   *
   * @minItems 1
   */
  over: [Over, ...Over[]];
}

/**
 * A card's id.
 */
export type CardId = string;

/**
 * A tag's name.
 */
export type TagName = string;

/**
 * A key of `tags.toml` that two tags of one card may disagree over, from a set that may grow: their group, or an effect that takes one value on a card. The cases stand in the order of the keys in the file. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `group`: Both are of one group, and a card carries one tag of a group at most. `route`: Each gives a route, and the two differ: in the lead, or in the cap. `type`: Each gives a type of card, and the two differ: in the type, or in its gate. `accept`: Each says who may accept the card, and the two differ. `runner`: Each says how the card's turns run, and the two differ.
 */
export type Over = string;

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

/**
 * A problem of a policy: one thing wrong with it, as the file, what of the file it is said of, and what is wrong.
 */
export interface Problem {
  /**
   * The file, by its name: a policy file, or a name beside them that is none.
   */
  file: string;
  /**
   * Which case this is, from a set that may grow. The definition named `Problem.` and the case states the case's other fields. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `whole`: The file as a whole: it is missing, it is none of the policy's, or it cannot be read as a file of text. `text`: A line and a column of the file's text, where its reading as TOML of its shape stopped. `value`: A value that a check refuses.
   */
  location: string;
  /**
   * What is wrong, in a sentence.
   */
  message: string;
}

/**
 * The `details` of a refusal whose code is `bad_policy`.
 */
export interface Problems {
  /**
   * The policy's problems, at least one, in the order in which they were found: the reading's in the order of the policy files, `board.toml`, `people.toml`, `tags.toml`, `repositories.toml`, and then each name that is no policy file, in the byte order of the names; a context's check's in the order that it gives them.
   *
   * @minItems 1
   */
  problems: [Problem, ...Problem[]];
}

export interface ProblemWhole {}

export interface ProblemText {
  /**
   * The line, from 1.
   */
  line: number;
  /**
   * The column, from 1, in characters.
   */
  column: number;
}

export interface ProblemValue {
  /**
   * The value's JSON pointer from the top of the file, as RFC 6901 writes one: `/board/1/prefix` is the prefix of the file's second board.
   */
  pointer: string;
}
