// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/repositories.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type { Class, Code, Refusal } from "./refusal.ts";

export type { Class, Code, Refusal };

/**
 * What the reads of the collection answer: `ListAnswered`, a page of its objects; `ReadAnswered`, one of them; and `Refused`, where either was refused.
 */
export interface Repositories {
  [k: string]: unknown;
}

/**
 * One page of a list, 100 of its things at the most: what it lists, how many that is, how many there are in all, whether it was cut, where the next one begins and, where it was cut or lists nothing, what to know of the rest.
 */
export interface Page {
  /**
   * What it lists, in the list's own order: the list's first things, or those after the one that its caller named.
   */
  items: Repository[];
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
 * An object of a collection: its id, which state of it this is, who manages it, what a client wrote of it, the values in force beside that, and what the server observed of it.
 */
export interface Repository {
  /**
   * Its id, which its maker chose.
   */
  id: Id;
  /**
   * Which state of it this is, for a write to send back.
   */
  etag: Etag;
  /**
   * How many writes to its spec it has had.
   */
  generation: Generation;
  /**
   * Who manages it. Absent while it is managed by hand.
   */
  managed_by?: ManagedBy;
  /**
   * What a client wrote of it, and only that.
   */
  spec: RepositorySpec;
  /**
   * Each value in force that its spec leaves out, by the field's name, with where it comes from.
   */
  defaults: {
    [k: string]: InForce;
  };
  /**
   * What the server observed of it.
   */
  status: Status;
}

/**
 * An object's id: a slug that its maker chooses and that never changes, of lower-case letters, digits and hyphens, beginning with a letter and ending with a letter or a digit, 63 characters at most.
 */
export type Id = string;

/**
 * What a client sends back to say which state of an object it read. It is opaque: a client compares it and never reads into it.
 */
export type Etag = string;

/**
 * How many writes to its spec an object has had, from 1, at most 2^53 − 1. It rises on a write to the spec alone.
 */
export type Generation = number;

/**
 * The manager of an object that one manages, and that manager's own id.
 */
export interface ManagedBy {
  /**
   * Which manager it is.
   */
  manager: Manager;
  /**
   * The manager's own id.
   */
  id: ManagerId;
}

/**
 * Who manages an object, from a set that may grow: a manager that writes it with no person at hand. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `files`: A folder's applier, which writes the objects of a folder of files. `terraform`: A Terraform workspace.
 */
export type Manager = string;

/**
 * Each value of `Manager` that its contract knows.
 */
export const MANAGER_VALUES = [
  "files",
  "terraform",
] as const;

/**
 * A value of `Manager` that its contract knows.
 */
export type KnownManager = (typeof MANAGER_VALUES)[number];

/**
 * A manager's own id: which folder's applier, or which Terraform workspace.
 */
export type ManagerId = string;

/**
 * What a client writes of a repository: each field that it gives, and none that it leaves out.
 */
export interface RepositorySpec {
  /**
   * Its number at the forge, by which it is still the same repository under another name or another owner; set when the repository is connected, and never changed. No two repositories have one. Absent where nobody gave it, and it is then the forge's to say.
   */
  forge_id?: RepositoryNumber;
  /**
   * Its name at the forge, as `owner/name`, in the forge's own letters: a pull is found to be of the repository by this name, compared character by character. It is written anew where the forge renames the repository.
   */
  name: RepositoryName;
  /**
   * The named statuses that each of its pulls must pass before it merges, by name; none of them where it is an empty list. Absent where nobody said, and it is then not known, since the forge may require some: nothing of a change with an open pull there is merged until it is said.
   */
  required?: StatusName[];
  /**
   * How it merges a pull. Absent where the forge merges it as it stands.
   */
  merge?: Merge;
  /**
   * Where it lands once an apply of each merge has passed: the beginning of the names of the named statuses that report the apply on the commit that the merge made. Absent where it lands once merged.
   */
  applied_by?: StatusBeginning;
}

/**
 * A repository's number at the forge, which the forge gives it and by which it is still the same one under another name or another owner: from 1, at most 2^53 − 1.
 */
export type RepositoryNumber = number;

/**
 * A repository, as `owner/name`: two parts, neither empty, with no space and no other `/`.
 */
export type RepositoryName = string;

/**
 * A named status, by its name: what the forge calls a check, or a commit's status.
 */
export type StatusName = string;

/**
 * How a repository merges a pull, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `direct`: The forge merges the pull as it stands. `queue`: A queue takes the pull, tests it on the latest base, and merges it.
 */
export type Merge = string;

/**
 * Each value of `Merge` that its contract knows.
 */
export const MERGE_VALUES = [
  "direct",
  "queue",
] as const;

/**
 * A value of `Merge` that its contract knows.
 */
export type KnownMerge = (typeof MERGE_VALUES)[number];

/**
 * The beginning of a named status's name, by which the policy names every named status that begins so: those that report a repository's apply.
 */
export type StatusBeginning = string;

/**
 * A value in force that a spec leaves out, and where it comes from.
 */
export interface InForce {
  /**
   * The value, as the field of the spec would write it. Absent where the source alone knows it and the program has not read it there.
   */
  value?: unknown;
  /**
   * Where it comes from.
   */
  from: Source;
}

/**
 * Where a value in force comes from, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `binary`: The program, which gives it. `forge`: The forge that holds the repository, which alone says the value: it is absent until the program has read it there.
 */
export type Source = string;

/**
 * Each value of `Source` that its contract knows.
 */
export const SOURCE_VALUES = [
  "binary",
  "forge",
] as const;

/**
 * A value of `Source` that its contract knows.
 */
export type KnownSource = (typeof SOURCE_VALUES)[number];

/**
 * An object's status: the server's alone, which no write sets.
 */
export interface Status {
  /**
   * The generation that the server last acted on.
   */
  observed: Generation;
  /**
   * What the object is waiting on or failing at; none where it waits on nothing.
   */
  conditions: Condition[];
}

/**
 * What an object is waiting on or failing at, said where one word of state would say too little.
 */
export interface Condition {
  /**
   * What the condition is about, as one word: `Removing` is an object whose removal has begun.
   */
  type: string;
  /**
   * Whether it holds.
   */
  holds: Holds;
  /**
   * Why it holds as it does, as one word.
   */
  reason: string;
  /**
   * Why it holds as it does, in a sentence.
   */
  message: string;
  /**
   * Since when it has held as it does.
   */
  since: Time;
}

/**
 * Whether a condition holds: one of three, a closed set.
 */
export type Holds = "true" | "false" | "unknown";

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
export interface ReadAnswered {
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
  result: Repository;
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
