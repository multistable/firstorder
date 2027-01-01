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
   * Each open card that `policy check` is given, two of whose tags disagree under the policy, a pair of tags to an entry, in the order of the cards' ids and then of the tags' ids; empty where none do. A caller sees it empty today, since `policy check` is given no card.
   */
  disagreeing: Disagreeing[];
}

/**
 * A file of the policy, by its name, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `board.toml`: The boards. `people.toml`: The people. `tags.toml`: The declared tags. `repositories.toml`: The repositories that a change may touch, in their order. It may be absent, and then names none. `limits.toml`: The policy's limits, which no program obeys yet. It may be absent, and then each limit is its default. `settings.toml`: The organisation's settings, which no program obeys yet. It may be absent, and so may each setting, and then the program's own value holds. `kinds.toml`: What each kind of session may read. It may be absent, and so may each kind, and then the program's own value holds.
 */
export type PolicyFile = string;

/**
 * Each value of `PolicyFile` that its contract knows.
 */
export const POLICY_FILE_VALUES = [
  "board.toml",
  "people.toml",
  "tags.toml",
  "repositories.toml",
  "limits.toml",
  "settings.toml",
  "kinds.toml",
] as const;

/**
 * A value of `PolicyFile` that its contract knows.
 */
export type KnownPolicyFile = (typeof POLICY_FILE_VALUES)[number];

/**
 * An open card two of whose tags disagree under the policy, and every key that they disagree over.
 */
export interface Disagreeing {
  /**
   * The card.
   */
  card: CardId;
  /**
   * The two tags, in the order of their ids.
   *
   * @minItems 2
   * @maxItems 2
   */
  tags: [TagId, TagId];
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
 * A tag's id, by which the policy declares the tag and a card carries it: a slug, in the form of every object's id, that names one tag in the whole organisation. A tag that the policy does not declare has an id of the same form, since the policy may declare it later, and it is then the same tag.
 */
export type TagId = string;

/**
 * A key of `tags.toml` that two tags of one card may disagree over, from a set that may grow: their group, or an effect that takes one value on a card. The cases stand in the order of the keys in the file. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `group`: Both are of one group, and a card carries one tag of a group at most. `route`: Each gives a route, and the two differ: in the lead, or in the cap. `type`: Each gives a type of card, and the two differ: in the type, or in its gate. `accept`: Each says who may accept the card, and the two differ. `runner`: Each says how the card's turns run, and the two differ.
 */
export type Over = string;

/**
 * Each value of `Over` that its contract knows.
 */
export const OVER_VALUES = [
  "group",
  "route",
  "type",
  "accept",
  "runner",
] as const;

/**
 * A value of `Over` that its contract knows.
 */
export type KnownOver = (typeof OVER_VALUES)[number];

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
 * One thing wrong with what a judge refused: the file that it is in, where there is one, where in it it is, what is wrong, and the code of the refusal that it is, where its judge has a code for each problem.
 */
export interface Problem {
  /**
   * The file that the problem is in, by its name: a policy file, or a name beside them that is none. Absent where what was judged is no file.
   */
  file?: string;
  /**
   * Which case this is, from a set that may grow. The definition named `Problem.` and the case states the case's other fields. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `whole`: What was judged, as a whole: a file that is missing, that is none of the policy's, or that cannot be read as a file of text; or a write's body that is no JSON object. `text`: A line and a column of the text that was judged, where its reading stopped. `value`: A value that a check refuses.
   */
  location: string;
  /**
   * What is wrong, in a sentence.
   */
  message: string;
  /**
   * The code of the refusal that the problem is, where its judge has a code for each problem, as a plan's has: the refusal that says them all takes the code of its first. Absent where its judge has one code for every problem, as a policy's and a write's have.
   */
  code?: Code;
}

/**
 * The `details` of a refusal that says every problem at once, as `bad_policy`, `invalid` and a plan's refusals do.
 */
export interface Problems {
  /**
   * The problems, at least one, in the order that the refusal's judge gives them.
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
   * The value's JSON pointer from the top of what was judged, as RFC 6901 writes one: `/board/1/prefix` is the prefix of a policy file's second board, and `/spec/prefix` that of a write's spec.
   */
  pointer: string;
}
