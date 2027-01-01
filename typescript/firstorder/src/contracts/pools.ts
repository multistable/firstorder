// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/pools.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type { Class, Code, Refusal } from "./refusal.ts";

export type { Class, Code, Refusal };

/**
 * What a write of an object of the collection takes and answers: the write, the one definition whose name ends in `Write`; `WriteAnswered`, the object as it leaves it, with its token where it gave one; and `Refused`, where it was refused.
 */
export interface Pools {
  [k: string]: unknown;
}

/**
 * What a pool's maker writes of it: each field that they give, and none that they leave out.
 */
export interface PoolSpec {
  /**
   * How many turns of each kind of session the pool runs at once. Absent where it is one of each.
   */
  slots?: PoolSlots;
}

/**
 * How many turns of each kind of session a pool runs at once: its slots, every kind stated.
 */
export interface PoolSlots {
  /**
   * How many builds.
   */
  build: number;
  /**
   * How many investigations.
   */
  investigate: number;
}

/**
 * A client's write of an object: its spec. It may hold also what a read of the object answered, whose `id` is then the address's, and whose fields that are the server's own are dropped; but no `managed_by`, since no request says yet which manager it comes from.
 */
export interface PoolWrite {
  /**
   * What the client wrote of the object: its spec, whole. Absent where it leaves every field of it out.
   */
  spec?: PoolSpec;
}

/**
 * What a write of an object answers: the object as it now stands and, where the write gave it one, the token by which it proves itself.
 */
export interface PoolWritten {
  /**
   * The object, which never holds its token.
   */
  object: Pool;
  /**
   * The object's token, shown here once: the program keeps its hash alone, and cannot show it again. Absent where the write gave it none.
   */
  token?: PoolToken;
}

/**
 * An object of a collection: its id, which state of it this is, who manages it, what a client wrote of it, the values in force beside that, and what the server observed of it.
 */
export interface Pool {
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
  spec: PoolSpec;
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
 * The token of a pool, as it is written, which its runner (of a pool) shows with each call.
 */
export type PoolToken = string;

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
export interface WriteAnswered {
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
  result: PoolWritten;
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
