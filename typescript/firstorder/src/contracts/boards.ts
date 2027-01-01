// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/boards.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type { Class, Code, Refusal } from "./refusal.ts";

export type { Class, Code, Refusal };

/**
 * What the reads of the collection answer: `ListAnswered`, a page of its objects; `ReadAnswered`, one of them; and `Refused`, where either was refused.
 */
export interface Boards {
  [k: string]: unknown;
}

/**
 * One page of a list, 100 of its things at the most: what it lists, how many that is, how many there are in all, whether it was cut, where the next one begins and, where it was cut or lists nothing, what to know of the rest.
 */
export interface Page {
  /**
   * What it lists, in the list's own order: the list's first things, or those after the one that its caller named.
   */
  items: Board[];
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
export interface Board {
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
  spec: BoardSpec;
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
 * What a client writes of a board: each field that it gives, and none that it leaves out.
 */
export interface BoardSpec {
  /**
   * The letters that open the keys of the board's cards, one or more capitals from A to Z; set when the board is made, and never changed. Absent where it is the id's letters, in capitals.
   */
  prefix?: string;
  /**
   * The board's name, which people read, and which may be changed at any time. Absent where nobody gave the board one, and its id then stands in the name's place, as it is.
   */
  name?: BoardName;
  /**
   * Whether the board is left out of the pages that show the cards of every board. The list of the boards holds it all the same, since it is the configuration. Absent where the default board's word holds.
   */
  hidden?: boolean;
  /**
   * Whether the board is open to the whole organisation. A person's or an extension's command on a closed one, or read of it or of a card there, is answered as on a board that is not there, but to an admin, to whoever the policy lists as an owner, an engineer or a reporter, and to whoever is granted a role of a board there or, but a guest's, at the organisation; and the feed leaves its lines out for anyone else. Absent where the default board's word holds.
   */
  open?: boolean;
  /**
   * The board's columns, each with its name and its role (of a column). Absent where the default board's hold.
   */
  columns?: Column[];
  /**
   * The types of card that the board takes, each with what the board says of it. Absent where the default board's hold.
   */
  types?: {
    [k: string]: Type;
  };
  /**
   * How many whole days after its close a card may be taken back into work; a day is 24 hours. Absent where the default board's holds.
   */
  reopen_within_days?: number;
}

/**
 * A board's name, which people read: 1 to 60 characters on one line, with no white space at either end. Nothing finds a board by its name, and two boards may have one name. One that holds hidden text, which a reader does not see, is refused with the policy that would hold it.
 */
export type BoardName = string;

/**
 * A column of a board: the name that the organisation gives it, and what it means to the program.
 */
export interface Column {
  /**
   * The column's name, which only people read.
   */
  name: string;
  /**
   * What the column means to the program.
   */
  role: Role;
}

/**
 * What a column means to the program, from a set that may grow. Every rule is written against the role, and a board has one column for each. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `intake`: Where a card comes in, before anyone sorts it. `waiting_for_yes`: Where a card's brief waits for a person to accept the card or decline it. `waiting_to_start`: Where an accepted card waits for its work to begin. `working`: Where a card's work is done. `needs_person`: Where a card waits on a person. `awaiting_signoff`: Where a card's work waits for a person's sign-off. `landing`: Where a card's work is merged. `done`: Where a card ends once its work is done. `dropped`: Where a card ends that no one will work on.
 */
export type Role = string;

/**
 * Each value of `Role` that its contract knows.
 */
export const ROLE_VALUES = [
  "intake",
  "waiting_for_yes",
  "waiting_to_start",
  "working",
  "needs_person",
  "awaiting_signoff",
  "landing",
  "done",
  "dropped",
] as const;

/**
 * A value of `Role` that its contract knows.
 */
export type KnownRole = (typeof ROLE_VALUES)[number];

/**
 * What a board says of a type of card.
 */
export interface Type {
  /**
   * Whether a card of the type waits for a person's yes before its work begins.
   */
  gated: boolean;
}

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
  result: Board;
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
